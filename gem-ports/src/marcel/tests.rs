use super::*;
use std::path::{Path, PathBuf};

mod xml_cases;
mod zip_cases;

fn fixtures_root() -> PathBuf {
    if let Ok(path) = std::env::var("MARCEL_FIXTURES_DIR") {
        return PathBuf::from(path);
    }
    std::env::temp_dir()
        .join("gem-refs")
        .join("marcel")
        .join("test")
        .join("fixtures")
}

fn fixture_expected(relative: &Path) -> String {
    let parts: Vec<String> = relative
        .components()
        .filter_map(|component| component.as_os_str().to_str().map(ToString::to_string))
        .collect();
    if parts.len() == 2 {
        let subtype = parts[1].split('.').next().unwrap_or(&parts[1]);
        format!("{}/{}", parts[0], subtype)
    } else {
        format!("{}/{}", parts[0], parts[1])
    }
}

fn collect_files(root: &Path, current: &Path, out: &mut Vec<(PathBuf, String, String)>) {
    let Ok(entries) = std::fs::read_dir(current) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, out);
        } else if path.is_file() {
            let relative = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
            let name = relative
                .components()
                .map(|component| component.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            let expected = fixture_expected(&relative);
            out.push((path, name, expected));
        }
    }
}

fn load_fixture_list(folder: &str) -> Vec<(PathBuf, String, String)> {
    let root = fixtures_root().join(folder);
    if !root.is_dir() {
        return Vec::new();
    }
    let mut out = Vec::new();
    collect_files(&root, &root, &mut out);
    out
}

#[test]
fn magic_wins_over_filename_and_declared_type() {
    let png = b"\x89PNG\r\n\x1a\nrest";
    assert_eq!(
        mime_type("photo.txt", Some(png), Some("text/plain")),
        "image/png"
    );
    let jpeg = b"\xff\xd8\xff\xe0rest";
    assert_eq!(mime_type("file.bin", Some(jpeg), None), "image/jpeg");
}

#[test]
fn detects_common_magic_types() {
    assert_eq!(
        mime_type_from_magic(b"RIFF\x10\x00\x00\x00WEBPVP8"),
        Some("image/webp")
    );
    assert_eq!(
        mime_type_from_magic(b"\x00\x00\x00\x18ftypavif"),
        Some("image/avif")
    );
    assert_eq!(
        mime_type_from_magic(b"<?xml version=\"1.0\"?><svg></svg>"),
        Some("image/svg+xml")
    );
    assert_eq!(
        mime_type_from_magic(b"PK\x03\x04rest"),
        Some("application/zip")
    );
    assert_eq!(
        mime_type_from_magic(b"\x1f\x8brest"),
        Some("application/gzip")
    );
    assert_eq!(mime_type_from_magic(b"plain text"), None);
}

#[test]
fn filename_extensions_are_case_insensitive() {
    assert_eq!(
        mime_type_from_filename("/tmp/PHOTO.JPG"),
        Some("image/jpeg")
    );
    assert_eq!(
        mime_type_from_filename("C:\\docs\\report.PDF"),
        Some("application/pdf")
    );
    assert_eq!(mime_type_from_filename("notes.md"), Some("text/markdown"));
    assert_eq!(mime_type_from_filename(".gitignore"), None);
    assert_eq!(mime_type_from_filename("README"), None);
    assert_eq!(mime_type_from_filename("file.html\0.pdf"), None);
    assert_eq!(mime_type_from_extension(".PDF"), Some("application/pdf"));
    assert_eq!(mime_type_from_extension("pdf"), Some("application/pdf"));
}

#[test]
fn windows_paths_and_non_ascii_canonical_types_match_marcel() {
    for name in [
        "a.pdf:stream",
        "a.PDF:stream",
        "a.pdf.",
        "a.pdf ",
        "dir/file.pdf/",
        "dir/FILE.PDF\\",
        "dir\\file.pdf",
        ".hidden.pdf",
        "a.pdf::$DATA",
        "a..pdf",
    ] {
        assert_eq!(
            mime_type_from_filename(name),
            Some("application/pdf"),
            "{name}"
        );
    }
    assert_eq!(canonical_type("text/\u{3a3}"), "text/\u{3a3}");
    assert_eq!(canonical_type("text/\u{3c2}"), "text/\u{3c2}");
    assert_eq!(canonical_type("TEXT/HTML"), "text/html");
}

#[test]
fn declared_type_is_normalized_and_validated() {
    assert_eq!(
        normalize_declared(" Text/HTML ; charset=utf-8"),
        Some("text/html".into())
    );
    assert_eq!(normalize_declared("not-a-type"), None);
    assert_eq!(normalize_declared("text / plain"), None);
    assert_eq!(
        normalize_declared("text/html; charset=\"utf-8; x=y\""),
        Some("text/html".into())
    );
    assert_eq!(
        normalize_declared("text/plain; charset=utf-8;"),
        Some("text/plain".into())
    );
    assert_eq!(normalize_declared("text/plain; charset="), None);
    assert_eq!(normalize_declared("text/plain;\n charset=utf-8"), None);
    assert_eq!(
        mime_type("download", None, Some("application/JSON; charset=utf-8")),
        "application/json"
    );
    assert_eq!(mime_type("download", None, Some("bogus")), DEFAULT_MIME);
    assert_eq!(
        mime_type("file.txt", None, Some("application/octet-stream")),
        "text/plain"
    );
}

#[test]
fn unknown_files_fall_back_to_octet_stream() {
    assert_eq!(
        mime_type("archive.unknown", Some(b"not known"), None),
        DEFAULT_MIME
    );
    assert_eq!(mime_type("no-extension", None, None), DEFAULT_MIME);
}

#[test]
fn extension_and_alias_tables_match_marcel() {
    assert_eq!(
        MimeType::from_extension("PDF").as_deref(),
        Some("application/pdf")
    );
    assert_eq!(
        MimeType::from_extension(".xhtml").as_deref(),
        Some("application/xhtml+xml")
    );
    assert_eq!(
        MimeType::from_extension("aac").as_deref(),
        Some("audio/aac")
    );
    assert_eq!(
        MimeType::from_extension("flac").as_deref(),
        Some("audio/flac")
    );
    assert_eq!(
        MimeType::from_extension("xls").as_deref(),
        Some("application/vnd.ms-excel")
    );
    assert_eq!(
        MimeType::from_name("dir/page.xhtml2").as_deref(),
        Some("application/xhtml+xml")
    );
    assert_eq!(
        MimeType::from_name("application/pdf/wmv.pdf").as_deref(),
        Some("application/pdf")
    );
    assert_eq!(MimeType::from_name("file\0.html"), None);
    assert_eq!(canonical_type("Application/X-AAC"), "application/x-aac");
    assert_eq!(canonical_type("Audio/X-AAC"), "audio/aac");
    assert_eq!(canonical_type("application/javascript"), "text/javascript");
    assert_eq!(
        Magic::by_type("audio/x-flac").unwrap().type_name,
        "audio/flac"
    );
    assert_eq!(
        Magic::by_extension(".PDF").unwrap().type_name,
        "application/pdf"
    );
    assert_eq!(
        Magic::by_extension("json").unwrap().extensions(),
        vec!["json".to_string()]
    );
}

#[test]
fn parent_relationships_handle_aliases_and_cycles() {
    assert!(Magic::child("text/csv", "text/plain"));
    assert!(!Magic::child("text/plain", "text/csv"));
    assert!(Magic::child("image/x-xbitmap", "text/x-csrc"));
    assert!(Magic::by_type("image/x-xbitmap").unwrap().is_text());
    assert!(Magic::child(
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "application/zip"
    ));

    Magic::add(
        "application/x-marcel-cycle-a",
        MagicSpec::new().parent("application/x-marcel-cycle-b"),
    )
    .unwrap();
    Magic::add(
        "application/x-marcel-cycle-b",
        MagicSpec::new().parent("application/x-marcel-cycle-a"),
    )
    .unwrap();
    assert!(!Magic::child(
        "application/x-marcel-cycle-a",
        "application/zip"
    ));
    Magic::remove("application/x-marcel-cycle-a");
    Magic::remove("application/x-marcel-cycle-b");
}

#[test]
fn add_extend_canonicalize_and_remove_follow_tables() {
    let canonical = "application/x-marcel-custom-parent";
    let child = "application/x-marcel-custom-child";
    let alias = "application/x-marcel-custom-alias";
    Magic::add(
        canonical,
        MagicSpec::new()
            .extension("mtestext")
            .alias(alias)
            .extensions(["mtestext2"]),
    )
    .unwrap();
    assert_eq!(
        MimeType::from_extension("MTESTEXT").as_deref(),
        Some(canonical)
    );
    assert_eq!(canonical_type(alias), canonical);
    assert_eq!(
        Magic::by_extension("mtestext2").unwrap().type_name,
        canonical
    );
    let spec = MagicSpec::new().extension("mtestext3").parent(canonical);
    Magic::extend(child, spec).unwrap();
    assert_eq!(
        MimeType::from_extension("mtestext3").as_deref(),
        Some(child)
    );
    assert!(Magic::child(child, canonical));
    assert!(Magic::child(alias, canonical));
    let extensions = Magic::by_type(canonical).unwrap().extensions();
    assert!(extensions.contains(&"mtestext".to_string()));
    assert!(extensions.contains(&"mtestext2".to_string()));

    // Extending a mixed-case alias redirects to its canonical type.
    let redirected = "application/x-marcel-redirect";
    let redirected_alias = "application/x-marcel-redirect-alias";
    Magic::add(redirected, MagicSpec::new().alias(redirected_alias)).unwrap();
    Magic::extend(redirected_alias, MagicSpec::new().extension("mredirectext")).unwrap();
    assert_eq!(
        MimeType::from_extension("MREDIRECTEXT").as_deref(),
        Some(redirected)
    );
    assert!(Magic::by_type(redirected)
        .unwrap()
        .extensions()
        .contains(&"mredirectext".to_string()));

    // Registered names cannot be used as aliases.
    let error = Magic::add(child, MagicSpec::new().alias(canonical)).unwrap_err();
    assert_eq!(
        error,
        MarcelError::AliasAlreadyRegistered(canonical.to_string())
    );

    // Canonicalizing moves aliases, extensions, parents and magic rules.
    let new_name = "application/x-marcel-renamed";
    Magic::add(
        "application/x-marcel-old",
        MagicSpec::new()
            .extension("mold")
            .alias("application/x-marcel-old-alias")
            .parent(canonical),
    )
    .unwrap();
    Magic::canonicalize(new_name, "application/x-marcel-old").unwrap();
    assert_eq!(canonical_type("application/x-marcel-old"), new_name);
    assert_eq!(canonical_type("application/x-marcel-old-alias"), new_name);
    assert_eq!(MimeType::from_extension("mold").as_deref(), Some(new_name));
    assert!(Magic::child(new_name, canonical));
    assert_eq!(
        Magic::canonicalize("application/x-nope", "application/x-marcel-old").unwrap_err(),
        MarcelError::NotCanonical("application/x-marcel-old".to_string())
    );

    Magic::remove(new_name);
    Magic::remove(child);
    Magic::remove(canonical);
    Magic::remove(redirected);
    assert_eq!(MimeType::from_extension("mtestext"), None);
    assert_eq!(MimeType::from_extension("mold"), None);
    assert_eq!(MimeType::from_extension("mredirectext"), None);
    assert_eq!(canonical_type(alias), alias);
}

#[test]
fn custom_magic_rules_use_and_or_windows_and_priority() {
    let custom_type = "application/x-marcel-custom-magic";
    Magic::remove(custom_type);
    let rule = MagicRule::bytes(0, b"ROOT".to_vec()).with_children(vec![
        MagicRule::range_bytes(4, 16, b"OPT1".to_vec()),
        MagicRule::bytes(4, b"OPT2".to_vec()),
    ]);
    Magic::add(
        custom_type,
        MagicSpec::new()
            .extension("mmagic")
            .magic(vec![rule, MagicRule::bytes(0, b"ALT!".to_vec())]),
    )
    .unwrap();
    assert_eq!(
        mime_type_for(Some(b"ROOTxxxxOPT1"), None, None, None),
        custom_type
    );
    assert_eq!(
        mime_type_for(Some(b"ROOTOPT2"), None, None, None),
        custom_type
    );
    assert_eq!(
        mime_type_for(Some(b"ROOTxxxxNOPE"), None, None, None),
        DEFAULT_MIME
    );
    assert_eq!(mime_type_for(Some(b"ALT!"), None, None, None), custom_type);
    assert!(Magic::all_by_magic(b"ALT!")
        .iter()
        .any(|kind| kind.type_name == custom_type));
    Magic::remove(custom_type);
    assert_eq!(mime_type_for(Some(b"ALT!"), None, None, None), DEFAULT_MIME);
}

fn midi_with_text_event(text: &[u8]) -> Vec<u8> {
    let mut track = vec![0x00, 0xFF, 0x01];
    let mut length = text.len();
    while length >= 0x80 {
        track.push((length & 0x7F) as u8 | 0x80);
        length >>= 7;
    }
    track.push(length as u8);
    track.extend_from_slice(text);
    track.extend_from_slice(&[0x00, 0xFF, 0x2F, 0x00]);
    let mut data = b"MThd".to_vec();
    data.extend_from_slice(&6u32.to_be_bytes());
    data.extend_from_slice(&[0, 1, 0, 96]);
    data.extend_from_slice(b"MTrk");
    data.extend_from_slice(&(track.len() as u32).to_be_bytes());
    data.extend_from_slice(&track);
    data
}

#[test]
fn html_and_xhtml_magic_match_strict_rules() {
    assert_eq!(
        mime_type_for(Some(b"<html><body>hello</body>"), None, None, None),
        "text/html"
    );
    let mut offset_html = vec![b'x'; 64];
    offset_html.extend_from_slice(b"<html>");
    assert_eq!(
        mime_type_for(Some(&offset_html), None, None, None),
        DEFAULT_MIME
    );
    assert_eq!(
        mime_type_for(
            Some(b"\xEF\xBB\xBF<html><body>hello</body>"),
            None,
            None,
            None
        ),
        "text/html"
    );
    assert_eq!(
        mime_type_for(
            Some(b"<?xml version=\"1.0\"?>\n<html><body></body>"),
            None,
            None,
            None
        ),
        "text/html"
    );
    let long_comment = format!(
        "<!-- {} -->\n<html><body>{}</body></html>",
        "x".repeat(512),
        "x".repeat(5_000)
    );
    assert_eq!(
        mime_type_for(Some(&long_comment.as_bytes()[..4096]), None, None, None),
        "text/html"
    );
    let many_comments = format!("{}<html><body></body>", "<!--x-->".repeat(400));
    assert_eq!(
        mime_type_for(Some(many_comments.as_bytes()), None, None, None),
        "text/html"
    );
    let html_with_svg = b"<!-- leading comment -->\n<html><body><svg><script></script></svg>";
    assert_eq!(
        mime_type_for(Some(html_with_svg), None, None, None),
        "text/html"
    );
    assert_eq!(
        mime_type_for(
            Some(b"<!-- leading comment -->\n<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>"),
            None,
            None,
            None
        ),
        "image/svg+xml"
    );
    assert_eq!(
        mime_type_for(
            Some(b"<?xml version=\"1.0\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>"),
            None,
            None,
            None
        ),
        "image/svg+xml"
    );

    let xhtml_documents = [
        "<html xmlns=\"http://www.w3.org/1999/xhtml\"><body></body></html>",
        "<?xml version=\"1.0\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><body></body></html>",
        "<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.0 Strict//EN\"><html xmlns=\"http://www.w3.org/1999/xhtml\"><body></body></html>",
        "<!DOCTYPE html><!-- comment --><html xmlns=\"http://www.w3.org/1999/xhtml\"><body></body></html>",
        "<!DOCTYPE html><!-- one --><!-- two --><html xmlns=\"http://www.w3.org/1999/xhtml\"><body></body></html>",
        "<?xml version=\"1.0\"?><!-- before --><!DOCTYPE html><!-- after --><html xmlns=\"http://www.w3.org/1999/xhtml\"><body></body></html>",
        "<html lang=\"en\" xml:lang=\"en\" xmlns=\"http://www.w3.org/1999/xhtml\"></html>",
    ];
    for document in xhtml_documents {
        assert_eq!(
            mime_type_for(Some(document.as_bytes()), None, None, None),
            "application/xhtml+xml",
            "{document}"
        );
    }

    for document in [
        "<!DOCTYPE html><!-- comment --><html xmlns=\"urn:not-xhtml\"></html>",
        "<HTML xmlns=\"http://www.w3.org/1999/xhtml\"></HTML>",
        "<html XMLNS=\"http://www.w3.org/1999/xhtml\"></html>",
        "<html xmlns=\"http://www.w3.org/1999/XHTML\"></html>",
        "<html title=' xmlns=\"http://www.w3.org/1999/xhtml\" '></html>",
        "<html title=\" xmlns='http://www.w3.org/1999/xhtml' \"></html>",
    ] {
        let types: Vec<String> = Magic::all_by_magic(document.as_bytes())
            .into_iter()
            .map(|kind| kind.type_name)
            .collect();
        assert!(
            !types.iter().any(|kind| kind == "application/xhtml+xml"),
            "unexpected XHTML for {document}"
        );
    }
    for prefix in [1usize, 4097, 8192] {
        let mut document = vec![b'x'; prefix];
        document.extend_from_slice(b"<html xmlns=\"urn:not-xhtml\"></html>");
        let types: Vec<String> = Magic::all_by_magic(&document)
            .into_iter()
            .map(|kind| kind.type_name)
            .collect();
        assert!(!types.iter().any(|kind| kind == "application/xhtml+xml"));
    }
    for namespace in ["urn:not-xhtml", "http://www.w3.org/1999/xhtml"] {
        let text = format!("<html xmlns=\"{namespace}\"></html>");
        let midi = midi_with_text_event(text.as_bytes());
        assert_eq!(mime_type_for(Some(&midi), None, None, None), "audio/midi");
        let types: Vec<String> = Magic::all_by_magic(&midi)
            .into_iter()
            .map(|kind| kind.type_name)
            .collect();
        assert!(!types.iter().any(|kind| kind == "application/xhtml+xml"));
        assert!(!types.iter().any(|kind| kind == "text/html"));
    }
    for extension in ["xht", "xhtml", "xhtml2"] {
        assert_eq!(
            MimeType::from_extension(extension).as_deref(),
            Some("application/xhtml+xml")
        );
    }

    for (magic, expected) in [
        (&b"\x89PNG\r\n\x1a\n"[..], "image/png"),
        (&b"\xff\xd8\xff\xe0"[..], "image/jpeg"),
        (&b"GIF89a"[..], "image/gif"),
        (&b"%PDF-1.4"[..], "application/pdf"),
    ] {
        let mut polyglot = magic.to_vec();
        polyglot.extend_from_slice(b"\n</html>\n");
        assert_eq!(mime_type_for(Some(&polyglot), None, None, None), expected);
    }
    assert_ne!(
        mime_type_for(
            Some(b"<!-- leading comment -->\n%PDF-1.4\n</html>\n"),
            None,
            None,
            None
        ),
        "text/html"
    );
    let mut pdf_polyglot = b"%PDF-1.4\n".to_vec();
    pdf_polyglot.extend_from_slice(b"</html>");
    assert_eq!(
        mime_type_for(Some(&pdf_polyglot), None, None, None),
        "application/pdf"
    );
    assert_eq!(
        mime_type_for(
            Some(b"<?xml version=\"1.0\"?><root></root>"),
            Some("page.html"),
            None,
            Some("text/html")
        ),
        "application/xml"
    );
    let distant = format!(
        "<!-- {} -->\n<html><body></body></html>",
        "x".repeat(70_000)
    );
    assert_eq!(
        mime_type_for(Some(distant.as_bytes()), None, None, None),
        "application/xml"
    );
    let chunk_source = format!("<!-- {} -->\n<html><body></body></html>", "x".repeat(5_000));
    let chunk = &chunk_source.as_bytes()[..4096];
    assert_eq!(
        mime_type_for(Some(chunk), None, None, Some("text/html")),
        "application/xml"
    );
}

#[test]
fn bzip2_hprof_and_hprof_text_regex_magic_work() {
    assert_eq!(
        mime_type_for(Some(b"BZh9rest"), None, None, None),
        "application/x-bzip2"
    );
    assert_eq!(
        mime_type_for(Some(b"BZh0rest"), None, None, None),
        DEFAULT_MIME
    );
    assert_eq!(
        mime_type_for(Some(b"JAVA PROFILE 1.0.1\0rest"), None, None, None),
        "application/vnd.java.hprof"
    );
    assert_eq!(
        mime_type_for(Some(b"JAVA PROFILE 1.0.1,rest"), None, None, None),
        "application/vnd.java.hprof.text"
    );
}

#[test]
fn declared_type_parser_bounds_and_grammar() {
    let prefix = "application/";
    let maximum = format!(
        "{}{}",
        prefix,
        "a".repeat(MAX_DECLARED_TYPE_BYTES - prefix.len())
    );
    let oversized = format!("{maximum}a");
    assert_eq!(mime_type_for(None, None, None, Some(&maximum)), maximum);
    assert_eq!(
        mime_type_for(None, None, None, Some(&oversized)),
        DEFAULT_MIME
    );
    assert_eq!(
        mime_type_for(None, Some("file.txt"), None, Some(&oversized)),
        "text/plain"
    );
    for bad in [
        "image/png, text/html",
        "invalid, text/html",
        "text /plain",
        "text/",
        "/plain",
        "text/plain; bad",
        "text/plain; a=b c",
        "text/plain; a=\"unterminated",
        "text/plain; a=\"bad\x01\"",
    ] {
        assert_eq!(
            mime_type_for(None, None, None, Some(bad)),
            DEFAULT_MIME,
            "{bad:?}"
        );
    }
    assert_eq!(
        mime_type_for(None, Some("file.html"), None, Some("APPLICATION/X-EVIL")),
        "application/x-evil"
    );
    assert_eq!(
        mime_type_for(None, None, None, Some("audio/x-aac")),
        "audio/aac"
    );
    assert_eq!(
        mime_type_for(
            None,
            None,
            None,
            Some(" \tAPPLICATION/OCTET-STREAM ; example=value\r\n")
        ),
        DEFAULT_MIME
    );
    assert_eq!(
        mime_type_for(
            Some(b"<html xmlns=\"http://www.w3.org/1999/xhtml\"></html>"),
            Some("file.html"),
            None,
            Some("text/html")
        ),
        "application/xhtml+xml"
    );
}

#[test]
fn most_specific_type_prefers_children_only() {
    assert_eq!(
        most_specific_type(&[
            "application/zip",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        ]),
        Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document")
    );
    assert_eq!(
        most_specific_type(&["image/png", "text/plain"]),
        Some("image/png")
    );
    assert_eq!(most_specific_type(&[]), None);
}

#[test]
fn upstream_magic_fixtures_match_when_available() {
    for (path, name, expected) in load_fixture_list("magic") {
        let content = std::fs::read(&path).unwrap();
        let actual = mime_type_for(Some(&content), None, None, None);
        assert_eq!(actual, expected, "magic fixture {name}");
    }
}

#[test]
fn upstream_name_fixtures_match_when_available() {
    for (_path, name, expected) in load_fixture_list("name") {
        let actual = mime_type_for(None, Some(&name), None, None);
        assert_eq!(actual, expected, "name fixture {name}");
    }
}

#[test]
fn upstream_magic_and_name_fixtures_match_when_available() {
    for (path, name, expected) in load_fixture_list("name") {
        let content = std::fs::read(&path).unwrap();
        let actual = mime_type_for(Some(&content), Some(&name), None, None);
        assert_eq!(actual, expected, "magic+name fixture {name}");
    }
}

#[test]
fn upstream_magic_and_declared_fixtures_match_when_available() {
    for (path, name, expected) in load_fixture_list("name") {
        let content = std::fs::read(&path).unwrap();
        let actual = mime_type_for(Some(&content), None, None, Some(&expected));
        assert_eq!(actual, expected, "magic+declared fixture {name}");
    }
}

#[test]
fn upstream_image_gif_and_illustrator_fixtures_when_available() {
    let root = fixtures_root();
    let image = root.join("image.gif");
    if image.is_file() {
        let content = std::fs::read(&image).unwrap();
        assert_eq!(mime_type_for(Some(&content), None, None, None), "image/gif");
    }
    let illustrator = root.join("name/application/illustrator/illustrator.ai");
    if illustrator.is_file() {
        let content = std::fs::read(&illustrator).unwrap();
        for declared in ["application/postscript", "application/pdf", DEFAULT_MIME] {
            assert_eq!(
                mime_type_for(Some(&content), Some("illustrator.ai"), None, Some(declared)),
                "application/illustrator",
                "{declared}"
            );
        }
    }
}
