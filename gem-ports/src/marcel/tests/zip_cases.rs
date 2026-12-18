use super::super::{mime_type_for, zip, DEFAULT_MIME};

const DOCX: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
const PPTX: &str = "application/vnd.openxmlformats-officedocument.presentationml.presentation";
const MACRO_DOCX: &str = "application/vnd.ms-word.document.macroenabled.12";
const MACRO_XLSX: &str = "application/vnd.ms-excel.sheet.macroenabled.12";
const MACRO_XLSX_TEMPLATE: &str = "application/vnd.ms-excel.template.macroenabled.12";
const MACRO_PPTX: &str = "application/vnd.ms-powerpoint.presentation.macroenabled.12";

fn zip_archive(parts: &[(&str, &[u8])], zip64: bool) -> Vec<u8> {
    let mut data = b"PK\x03\x04".to_vec();
    // Include an early recognizable content-types marker in local data.
    data.extend_from_slice(b"local data padding");
    let mut central = Vec::new();
    for (name, _content) in parts {
        let name_bytes = name.as_bytes();
        let mut header = vec![0u8; 46];
        header[0..4].copy_from_slice(b"PK\x01\x02");
        header[28..30].copy_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&header);
        central.extend_from_slice(name_bytes);
    }
    let directory_offset = data.len() as u64;
    let directory_size = central.len() as u64;
    let entries = parts.len() as u64;
    data.extend_from_slice(&central);
    if zip64 {
        let zip64_offset = data.len() as u64;
        let mut record = vec![0u8; 56];
        record[0..4].copy_from_slice(b"PK\x06\x06");
        record[4..12].copy_from_slice(&44u64.to_le_bytes());
        record[32..40].copy_from_slice(&entries.to_le_bytes());
        record[40..48].copy_from_slice(&directory_size.to_le_bytes());
        record[48..56].copy_from_slice(&directory_offset.to_le_bytes());
        data.extend_from_slice(&record);
        let mut locator = vec![0u8; 20];
        locator[0..4].copy_from_slice(b"PK\x06\x07");
        locator[8..16].copy_from_slice(&zip64_offset.to_le_bytes());
        locator[16..20].copy_from_slice(&1u32.to_le_bytes());
        data.extend_from_slice(&locator);
        let mut eocd = vec![0u8; 22];
        eocd[0..4].copy_from_slice(b"PK\x05\x06");
        eocd[10..12].copy_from_slice(&0xFFFFu16.to_le_bytes());
        eocd[12..16].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        eocd[16..20].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        data.extend_from_slice(&eocd);
    } else {
        let mut eocd = vec![0u8; 22];
        eocd[0..4].copy_from_slice(b"PK\x05\x06");
        eocd[8..10].copy_from_slice(&(parts.len() as u16).to_le_bytes());
        eocd[10..12].copy_from_slice(&(parts.len() as u16).to_le_bytes());
        eocd[12..16].copy_from_slice(&(directory_size as u32).to_le_bytes());
        eocd[16..20].copy_from_slice(&(directory_offset as u32).to_le_bytes());
        data.extend_from_slice(&eocd);
    }
    data
}

#[test]
fn zip_central_directory_selects_ooxml_families() {
    let docx = zip_archive(&[("word/document.xml", b"<document/>")], false);
    assert_eq!(zip::refine_bytes(&docx, "application/zip"), DOCX);
    assert_eq!(mime_type_for(Some(&docx), None, None, None), DOCX);
    let xlsx = zip_archive(&[("xl/workbook.xml", b"<workbook/>")], false);
    assert_eq!(mime_type_for(Some(&xlsx), None, None, None), XLSX);
    let pptx = zip_archive(&[("ppt/presentation.xml", b"<presentation/>")], false);
    assert_eq!(mime_type_for(Some(&pptx), None, None, None), PPTX);
    let plain = zip_archive(
        &[("hello.txt", b"hello"), ("world/notes.txt", b"notes")],
        false,
    );
    assert_eq!(
        mime_type_for(Some(&plain), None, None, None),
        "application/zip"
    );
    assert_eq!(zip::refine_bytes(&plain, "text/plain"), "text/plain");
    assert_eq!(
        zip::refine_bytes(&plain, "application/x-tika-ooxml"),
        "application/x-tika-ooxml"
    );
}

#[test]
fn zip_macro_parts_and_filename_precedence_work() {
    let mac_doc = zip_archive(
        &[
            ("word/document.xml", b"<document/>"),
            ("word/vbaProject.bin", b"\x01\x02"),
        ],
        false,
    );
    assert_eq!(mime_type_for(Some(&mac_doc), None, None, None), MACRO_DOCX);
    let mac_xls = zip_archive(
        &[
            ("xl/workbook.xml", b"<workbook/>"),
            ("xl/vbaProject.bin", b"\x01\x02"),
        ],
        false,
    );
    assert_eq!(mime_type_for(Some(&mac_xls), None, None, None), MACRO_XLSX);
    assert_eq!(
        mime_type_for(Some(&mac_xls), Some("innocent.xlsx"), None, None),
        MACRO_XLSX
    );
    assert_eq!(
        mime_type_for(Some(&mac_xls), Some("template.xltm"), None, None),
        MACRO_XLSX_TEMPLATE
    );
    let mac_ppt = zip_archive(
        &[
            ("ppt/presentation.xml", b"<presentation/>"),
            ("ppt/vbaProject.bin", b"\x01\x02"),
        ],
        false,
    );
    assert_eq!(mime_type_for(Some(&mac_ppt), None, None, None), MACRO_PPTX);
}

#[test]
fn zip64_and_malformed_or_truncated_archives_keep_base_type() {
    let xlsx = zip_archive(&[("xl/workbook.xml", b"<workbook/>")], true);
    assert_eq!(zip::refine_bytes(&xlsx, "application/zip"), XLSX);
    assert_eq!(mime_type_for(Some(&xlsx), None, None, None), XLSX);

    let truncated = &zip_archive(&[("xl/workbook.xml", b"<workbook/>")], false)[..30];
    assert_eq!(
        zip::refine_bytes(truncated, "application/zip"),
        "application/zip"
    );
    assert_eq!(zip::refine_bytes(b"", "application/zip"), "application/zip");

    let mut corrupted = zip_archive(&[("xl/workbook.xml", b"<workbook/>")], false);
    let cd = corrupted
        .windows(4)
        .position(|window| window == b"PK\x01\x02")
        .unwrap();
    corrupted[cd..cd + 4].copy_from_slice(b"XXXX");
    assert_eq!(zip::refine_bytes(&corrupted, XLSX), XLSX);
    assert_eq!(
        zip::refine_bytes(&corrupted, "application/zip"),
        "application/zip"
    );
    assert_eq!(
        mime_type_for(Some(&corrupted), None, None, None),
        "application/zip"
    );

    // A valid large comment is scanned within the EOCD search window.
    let mut with_comment = zip_archive(&[("xl/workbook.xml", b"<workbook/>")], false);
    let eocd = with_comment
        .windows(4)
        .rposition(|window| window == b"PK\x05\x06")
        .unwrap();
    let comment = vec![b'a'; 10_000];
    with_comment[eocd + 20..eocd + 22].copy_from_slice(&(comment.len() as u16).to_le_bytes());
    with_comment.extend_from_slice(&comment);
    assert_eq!(zip::refine_bytes(&with_comment, "application/zip"), XLSX);

    // An adversarial comment full of EOCD signatures must give up in bounded time.
    let mut adversarial = zip_archive(&[("xl/workbook.xml", b"<workbook/>")], false);
    let eocd = adversarial
        .windows(4)
        .rposition(|window| window == b"PK\x05\x06")
        .unwrap();
    let comment_len = 20_000usize;
    adversarial[eocd + 20..eocd + 22].copy_from_slice(&(comment_len as u16).to_le_bytes());
    for _ in 0..5_000 {
        adversarial.extend_from_slice(b"PK\x05\x06");
    }
    assert_eq!(
        zip::refine_bytes(&adversarial, "application/zip"),
        "application/zip"
    );
}

#[test]
fn existing_ooxml_fixtures_refine_when_available() {
    let root = super::super::tests::fixtures_root();
    for (type_name, extension) in [(XLSX, "xlsx"), (DOCX, "docx"), (PPTX, "pptx")] {
        let path = root.join(format!(
            "magic/application/{type_name}/{type_name}.{extension}"
        ));
        if path.is_file() {
            let content = std::fs::read(&path).unwrap();
            assert_eq!(
                mime_type_for(Some(&content), None, None, None),
                type_name,
                "{}",
                path.display()
            );
        }
    }
    assert_eq!(mime_type_for(None, None, None, None), DEFAULT_MIME);
}
