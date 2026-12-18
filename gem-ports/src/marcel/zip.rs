//! ZIP central-directory refinement for OOXML document families.

const EOCD_SIGNATURE: &[u8] = b"PK\x05\x06";
const ZIP64_EOCD_SIGNATURE: &[u8] = b"PK\x06\x06";
const ZIP64_EOCD_LOCATOR_SIGNATURE: &[u8] = b"PK\x06\x07";
const CENTRAL_DIRECTORY_SIGNATURE: &[u8] = b"PK\x01\x02";
const EOCD_SIZE: usize = 22;
const ZIP64_EOCD_SIZE: usize = 56;
const ZIP64_EOCD_LOCATOR_SIZE: usize = 20;
const MAX_COMMENT_SIZE: usize = 0xFFFF;
const MAX_EOCD_SEARCH: usize = EOCD_SIZE + MAX_COMMENT_SIZE + ZIP64_EOCD_LOCATOR_SIZE;
const MAX_EOCD_CANDIDATES: usize = 64;
const CENTRAL_DIRECTORY_HEADER_SIZE: usize = 46;
const MAX_CENTRAL_DIRECTORY_READ: usize = 1 << 20;
const MAX_ENTRIES: usize = 8192;

const REFINABLE_TYPES: &[&str] = &[
    "application/zip",
    "application/x-tika-ooxml",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    "application/vnd.openxmlformats-officedocument.presentationml.presentation",
];

const DOCUMENT_FAMILIES: &[(&str, &str, &str, &str)] = &[
    (
        "word/document.xml",
        "word/vbaProject.bin",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "application/vnd.ms-word.document.macroenabled.12",
    ),
    (
        "xl/workbook.xml",
        "xl/vbaProject.bin",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "application/vnd.ms-excel.sheet.macroenabled.12",
    ),
    (
        "ppt/presentation.xml",
        "ppt/vbaProject.bin",
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "application/vnd.ms-powerpoint.presentation.macroenabled.12",
    ),
];

const DISCRIMINATING_PARTS: &[&str] = &[
    "word/document.xml",
    "word/vbaProject.bin",
    "xl/workbook.xml",
    "xl/vbaProject.bin",
    "ppt/presentation.xml",
    "ppt/vbaProject.bin",
];

fn is_refinable(base_type: &str) -> bool {
    REFINABLE_TYPES.contains(&base_type)
}

/// Refine a ZIP or OOXML base type using the archive's central directory.
/// Malformed, truncated, or non-ZIP content leaves the base type unchanged.
pub(crate) fn refine_bytes(data: &[u8], base_type: &str) -> String {
    if !is_refinable(base_type) {
        return base_type.to_string();
    }
    let Some(parts) = discriminating_parts(data) else {
        return base_type.to_string();
    };
    classify(&parts, base_type).to_string()
}

fn read_u16(data: &[u8], offset: usize) -> Option<u16> {
    let bytes = data.get(offset..offset.checked_add(2)?)?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn read_u32(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..offset.checked_add(4)?)?;
    Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn read_u64(data: &[u8], offset: usize) -> Option<u64> {
    let bytes = data.get(offset..offset.checked_add(8)?)?;
    Some(u64::from_le_bytes([
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
    ]))
}

fn locate_eocd(tail: &[u8]) -> Option<usize> {
    if tail.len() < EOCD_SIZE {
        return None;
    }
    let mut position = Some(tail.len() - EOCD_SIZE);
    for _ in 0..MAX_EOCD_CANDIDATES {
        let limit = position?;
        let found = rfind_at_or_before(tail, EOCD_SIGNATURE, limit)?;
        let comment_size = read_u16(tail, found + 20)? as usize;
        if found.checked_add(EOCD_SIZE)?.checked_add(comment_size)? == tail.len() {
            return Some(found);
        }
        if found == 0 {
            return None;
        }
        position = Some(found - 1);
    }
    None
}

fn rfind_at_or_before(haystack: &[u8], needle: &[u8], limit: usize) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    let max_start = limit.min(haystack.len() - needle.len());
    let mut index = max_start;
    loop {
        if &haystack[index..index + needle.len()] == needle {
            return Some(index);
        }
        if index == 0 {
            return None;
        }
        index -= 1;
    }
}

struct DirectoryInfo {
    entries: u64,
    directory_size: u64,
    directory_offset: u64,
}

fn parse_eocd(data: &[u8], tail: &[u8], eocd_pos: usize) -> Option<DirectoryInfo> {
    let disk = read_u16(tail, eocd_pos + 4)?;
    let directory_disk = read_u16(tail, eocd_pos + 6)?;
    if disk != 0 || directory_disk != 0 {
        return None;
    }
    let entries = read_u16(tail, eocd_pos + 10)? as u64;
    let directory_size = read_u32(tail, eocd_pos + 12)? as u64;
    let directory_offset = read_u32(tail, eocd_pos + 16)? as u64;
    if entries == 0xFFFF || directory_size == 0xFFFF_FFFF || directory_offset == 0xFFFF_FFFF {
        parse_zip64_eocd(data, tail, eocd_pos)
    } else {
        Some(DirectoryInfo {
            entries,
            directory_size,
            directory_offset,
        })
    }
}

fn parse_zip64_eocd(data: &[u8], tail: &[u8], eocd_pos: usize) -> Option<DirectoryInfo> {
    let locator_pos = eocd_pos.checked_sub(ZIP64_EOCD_LOCATOR_SIZE)?;
    if tail.get(locator_pos..locator_pos + 4)? != ZIP64_EOCD_LOCATOR_SIGNATURE {
        return None;
    }
    let locator_disk = read_u32(tail, locator_pos + 4)?;
    let zip64_eocd_offset = read_u64(tail, locator_pos + 8)?;
    let total_disks = read_u32(tail, locator_pos + 16)?;
    if locator_disk != 0 || total_disks != 1 {
        return None;
    }
    let offset = usize::try_from(zip64_eocd_offset).ok()?;
    let record = data.get(offset..offset.checked_add(ZIP64_EOCD_SIZE)?)?;
    if &record[0..4] != ZIP64_EOCD_SIGNATURE {
        return None;
    }
    let disk = read_u32(record, 16)?;
    let directory_disk = read_u32(record, 20)?;
    if disk != 0 || directory_disk != 0 {
        return None;
    }
    Some(DirectoryInfo {
        entries: read_u64(record, 32)?,
        directory_size: read_u64(record, 40)?,
        directory_offset: read_u64(record, 48)?,
    })
}

fn discriminating_parts(data: &[u8]) -> Option<Vec<String>> {
    let size = data.len() as u64;
    if size < EOCD_SIZE as u64 {
        return None;
    }
    let tail_size = data.len().min(MAX_EOCD_SEARCH);
    let tail = &data[data.len() - tail_size..];
    let eocd_pos = locate_eocd(tail)?;
    let info = parse_eocd(data, tail, eocd_pos)?;
    if info.directory_offset.checked_add(info.directory_size)? > size {
        return None;
    }
    read_parts(data, &info)
}

fn read_parts(data: &[u8], info: &DirectoryInfo) -> Option<Vec<String>> {
    let offset = usize::try_from(info.directory_offset).ok()?;
    let available = data.len().saturating_sub(offset);
    if available == 0 && info.directory_size > 0 {
        return None;
    }
    let read_size = usize::try_from(info.directory_size)
        .unwrap_or(MAX_CENTRAL_DIRECTORY_READ)
        .min(MAX_CENTRAL_DIRECTORY_READ);
    let directory = data.get(offset..offset.checked_add(read_size)?)?;
    let mut parts = Vec::new();
    let mut pos = 0usize;
    let entries = usize::try_from(info.entries)
        .unwrap_or(usize::MAX)
        .min(MAX_ENTRIES);
    for _ in 0..entries {
        let Some(header_end) = pos.checked_add(CENTRAL_DIRECTORY_HEADER_SIZE) else {
            break;
        };
        if header_end > directory.len() || &directory[pos..pos + 4] != CENTRAL_DIRECTORY_SIGNATURE {
            break;
        }
        let Some(name_size) = read_u16(directory, pos + 28) else {
            break;
        };
        let Some(extra_size) = read_u16(directory, pos + 30) else {
            break;
        };
        let Some(comment_size) = read_u16(directory, pos + 32) else {
            break;
        };
        let name_end = header_end.checked_add(name_size as usize);
        let Some(name_end) = name_end else {
            break;
        };
        let Some(name_bytes) = directory.get(header_end..name_end) else {
            break;
        };
        if let Ok(name) = std::str::from_utf8(name_bytes) {
            if DISCRIMINATING_PARTS.contains(&name) {
                parts.push(name.to_string());
            }
        }
        if complete(&parts) {
            break;
        }
        let step = CENTRAL_DIRECTORY_HEADER_SIZE
            + name_size as usize
            + extra_size as usize
            + comment_size as usize;
        let Some(next) = pos.checked_add(step) else {
            break;
        };
        pos = next;
    }
    Some(parts)
}

fn complete(parts: &[String]) -> bool {
    DOCUMENT_FAMILIES
        .iter()
        .any(|(main_part, macro_part, _, _)| {
            parts.iter().any(|part| part == main_part)
                && parts.iter().any(|part| part == macro_part)
        })
}

fn classify<'a>(parts: &[String], base_type: &'a str) -> &'a str {
    for (main_part, macro_part, type_name, macro_type) in DOCUMENT_FAMILIES {
        if parts.iter().any(|part| part == main_part) {
            return if parts.iter().any(|part| part == macro_part) {
                macro_type
            } else {
                type_name
            };
        }
    }
    base_type
}
