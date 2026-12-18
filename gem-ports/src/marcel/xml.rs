//! XML root-element refinement, ported from `Marcel::Magic::Xml`.

use std::collections::{HashMap, HashSet};

use super::registry::Magic;

const REFINABLE_TYPE: &str = "application/xml";
const MAX_SCAN: usize = 64 * 1024;
const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";
const XMLNS_NAMESPACE: &str = "http://www.w3.org/2000/xmlns/";
const UTF8_BOM: &[u8] = b"\xEF\xBB\xBF";
const UTF16LE_BOM: &[u8] = b"\xFF\xFE";
const UTF16BE_BOM: &[u8] = b"\xFE\xFF";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Utf8,
    Replaced,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum XmlVersion {
    V10,
    V11,
}

struct Decoded {
    data: Vec<u8>,
    mode: Mode,
    version: XmlVersion,
}

#[derive(Clone, Copy)]
enum NameKind {
    NcName,
    XmlName,
}

enum DeclaredEncoding {
    Utf8,
    Ascii,
    Latin1,
    Windows1252,
    ShiftJis,
}

/// Refine generic XML content by scanning its root element namespace and name.
pub(crate) fn refine_bytes(data: &[u8], base_type: &str) -> String {
    if base_type != REFINABLE_TYPE {
        return base_type.to_string();
    }
    let prefix = &data[..data.len().min(MAX_SCAN)];
    let Some(decoded) = decode(prefix) else {
        return base_type.to_string();
    };
    let Some((namespace, local_name)) = root_element(&decoded) else {
        return base_type.to_string();
    };
    let type_name = Magic::root_xml(namespace.as_deref(), &local_name);
    match type_name {
        Some(type_name) => Magic::canonicalize_static(type_name),
        None => base_type.to_string(),
    }
}

fn decode(prefix: &[u8]) -> Option<Decoded> {
    if prefix.starts_with(UTF16LE_BOM) {
        let data = transcode_utf16(&prefix[2..], true)?;
        let (version, _) = xml_declaration(&data)?;
        return Some(Decoded {
            data,
            mode: Mode::Utf8,
            version,
        });
    }
    if prefix.starts_with(UTF16BE_BOM) {
        let data = transcode_utf16(&prefix[2..], false)?;
        let (version, _) = xml_declaration(&data)?;
        return Some(Decoded {
            data,
            mode: Mode::Utf8,
            version,
        });
    }
    let data = if prefix.starts_with(UTF8_BOM) {
        &prefix[3..]
    } else {
        prefix
    };
    let (version, encoding_name) = xml_declaration(data)?;
    let encoding = match encoding_name {
        Some(name) => find_encoding(&name)?,
        None => DeclaredEncoding::Utf8,
    };
    match encoding {
        DeclaredEncoding::Utf8 => Some(Decoded {
            data: data.to_vec(),
            mode: Mode::Utf8,
            version,
        }),
        other => Some(Decoded {
            data: reencode(data, &other),
            mode: Mode::Replaced,
            version,
        }),
    }
}

fn transcode_utf16(bytes: &[u8], little_endian: bool) -> Option<Vec<u8>> {
    let usable = bytes.len() & !1;
    let units: Vec<u16> = bytes[..usable]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            if little_endian {
                u16::from_le_bytes(*pair)
            } else {
                u16::from_be_bytes(*pair)
            }
        })
        .collect();
    let mut output = String::new();
    let mut index = 0;
    let total = units.len();
    while index < total {
        let unit = units[index];
        if (0xD800..=0xDBFF).contains(&unit) {
            if index + 1 < total {
                let low = units[index + 1];
                if (0xDC00..=0xDFFF).contains(&low) {
                    let value = 0x10000 + ((unit as u32 - 0xD800) << 10) + (low as u32 - 0xDC00);
                    output.push(char::from_u32(value)?);
                    index += 2;
                    continue;
                }
                // A lone high surrogate in the middle is invalid. A lone high
                // surrogate as the last complete unit may be a pair split by
                // the scan limit, which Ruby drops.
                return None;
            }
            index += 1;
            continue;
        }
        if (0xDC00..=0xDFFF).contains(&unit) {
            if index + 1 == total {
                break;
            }
            return None;
        }
        output.push(char::from_u32(unit as u32)?);
        index += 1;
    }
    Some(output.into_bytes())
}

fn find_encoding(name: &str) -> Option<DeclaredEncoding> {
    let lowered = name.to_ascii_lowercase();
    if matches!(lowered.as_str(), "locale" | "external" | "filesystem") {
        return None;
    }
    match lowered.as_str() {
        "utf-8" | "utf8" | "unicode-1-1-utf-8" => Some(DeclaredEncoding::Utf8),
        "us-ascii" | "ascii" | "ansi_x3.4-1968" | "646" | "iso646-us" => {
            Some(DeclaredEncoding::Ascii)
        }
        "iso-8859-1" | "iso8859-1" | "iso_8859-1" | "iso_8859-1:1987" | "8859-1" | "latin1"
        | "latin-1" | "l1" => Some(DeclaredEncoding::Latin1),
        "windows-1252" | "cp1252" => Some(DeclaredEncoding::Windows1252),
        "shift_jis" | "shift-jis" | "sjis" | "x-sjis" | "ms_kanji" | "windows-31j" | "cp932" => {
            Some(DeclaredEncoding::ShiftJis)
        }
        _ => None,
    }
}

fn push_replacement(output: &mut Vec<u8>) {
    output.extend_from_slice("\u{FFFD}".as_bytes());
}

fn push_char(output: &mut Vec<u8>, ch: char) {
    let mut buffer = [0u8; 4];
    output.extend_from_slice(ch.encode_utf8(&mut buffer).as_bytes());
}

fn windows_1252_char(byte: u8) -> Option<char> {
    Some(match byte {
        0x80 => '\u{20AC}',
        0x82 => '\u{201A}',
        0x83 => '\u{0192}',
        0x84 => '\u{201E}',
        0x85 => '\u{2026}',
        0x86 => '\u{2020}',
        0x87 => '\u{2021}',
        0x88 => '\u{02C6}',
        0x89 => '\u{2030}',
        0x8A => '\u{0160}',
        0x8B => '\u{2039}',
        0x8C => '\u{0152}',
        0x8E => '\u{017D}',
        0x91 => '\u{2018}',
        0x92 => '\u{2019}',
        0x93 => '\u{201C}',
        0x94 => '\u{201D}',
        0x95 => '\u{2022}',
        0x96 => '\u{2013}',
        0x97 => '\u{2014}',
        0x98 => '\u{02DC}',
        0x99 => '\u{2122}',
        0x9A => '\u{0161}',
        0x9B => '\u{203A}',
        0x9C => '\u{0153}',
        0x9E => '\u{017E}',
        0x9F => '\u{0178}',
        0x81 | 0x8D | 0x8F | 0x90 | 0x9D => return None,
        _ => char::from_u32(byte as u32)?,
    })
}

fn reencode(data: &[u8], encoding: &DeclaredEncoding) -> Vec<u8> {
    match encoding {
        DeclaredEncoding::Utf8 => data.to_vec(),
        DeclaredEncoding::Ascii => {
            let mut out = Vec::with_capacity(data.len());
            for &byte in data {
                if byte < 0x80 {
                    out.push(byte);
                } else {
                    push_replacement(&mut out);
                }
            }
            out
        }
        DeclaredEncoding::Latin1 => {
            let mut out = String::with_capacity(data.len());
            for &byte in data {
                out.push(char::from(byte));
            }
            out.into_bytes()
        }
        DeclaredEncoding::Windows1252 => {
            let mut out = Vec::with_capacity(data.len());
            for &byte in data {
                match windows_1252_char(byte) {
                    Some(ch) => push_char(&mut out, ch),
                    None => push_replacement(&mut out),
                }
            }
            out
        }
        DeclaredEncoding::ShiftJis => decode_shift_jis(data),
    }
}

fn decode_shift_jis(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut index = 0;
    while index < data.len() {
        let byte = data[index];
        if byte < 0x80 {
            out.push(byte);
            index += 1;
        } else if (0xA1..=0xDF).contains(&byte) {
            push_char(&mut out, '\u{FF61}');
            index += 1;
        } else if (0x81..=0x9F).contains(&byte) || (0xE0..=0xFC).contains(&byte) {
            if let Some(&trail) = data.get(index + 1) {
                if (0x40..=0x7E).contains(&trail) || (0x80..=0xFC).contains(&trail) {
                    // The scanner only needs a stable, non-ASCII valid XML
                    // character here. Root and namespace table keys are ASCII,
                    // so the exact glyph cannot change a lookup verdict.
                    push_char(&mut out, '\u{3042}');
                    index += 2;
                    continue;
                }
            }
            push_replacement(&mut out);
            index += 1;
        } else {
            push_replacement(&mut out);
            index += 1;
        }
    }
    out
}

fn is_xml_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n')
}

fn skip_spaces(data: &[u8], mut pos: usize) -> usize {
    while pos < data.len() && is_xml_space(data[pos]) {
        pos += 1;
    }
    pos
}

fn xml_declaration(data: &[u8]) -> Option<(XmlVersion, Option<String>)> {
    if !data.starts_with(b"<?") {
        return Some((XmlVersion::V10, None));
    }
    let target = parse_raw_name(data, 2)?;
    if !target.eq_ignore_ascii_case(b"xml") {
        return Some((XmlVersion::V10, None));
    }
    parse_xml_declaration(data)
}

fn find_byte(data: &[u8], start: usize, byte: u8) -> Option<usize> {
    data.get(start..)?
        .iter()
        .position(|&candidate| candidate == byte)
        .map(|offset| start + offset)
}

fn parse_quoted_declaration_value(data: &[u8], pos: usize) -> Option<(&[u8], usize)> {
    let quote = *data.get(pos)?;
    if quote != b'"' && quote != b'\'' {
        return None;
    }
    let close = find_byte(data, pos + 1, quote)?;
    Some((&data[pos + 1..close], close + 1))
}

fn parse_declaration_attribute<'a>(
    data: &'a [u8],
    pos: usize,
    expected: &[u8],
) -> Option<(&'a [u8], usize)> {
    let mut cursor = pos;
    if cursor >= data.len() || !is_xml_space(data[cursor]) {
        return None;
    }
    cursor = skip_spaces(data, cursor);
    if !data[cursor..].starts_with(expected) {
        return None;
    }
    cursor += expected.len();
    cursor = skip_spaces(data, cursor);
    if data.get(cursor) != Some(&b'=') {
        return None;
    }
    cursor += 1;
    cursor = skip_spaces(data, cursor);
    let (value, end) = parse_quoted_declaration_value(data, cursor)?;
    Some((value, end))
}

fn parse_xml_declaration(data: &[u8]) -> Option<(XmlVersion, Option<String>)> {
    if !data.starts_with(b"<?xml") {
        return None;
    }
    let cursor = 5;
    if cursor >= data.len() || !is_xml_space(data[cursor]) {
        return None;
    }
    let (version, mut cursor) = parse_declaration_attribute(data, cursor, b"version")?;
    let version = match version {
        b"1.0" => XmlVersion::V10,
        b"1.1" => XmlVersion::V11,
        _ => return None,
    };
    let mut encoding = None;
    // Optional encoding attribute, then optional standalone attribute.
    if let Some((value, next)) = parse_declaration_attribute(data, cursor, b"encoding") {
        if value.is_empty()
            || !value[0].is_ascii_alphabetic()
            || !value[1..]
                .iter()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        {
            return None;
        }
        encoding = Some(String::from_utf8(value.to_vec()).ok()?);
        cursor = next;
    }
    if let Some((value, next)) = parse_declaration_attribute(data, cursor, b"standalone") {
        if value != b"yes" && value != b"no" {
            return None;
        }
        cursor = next;
    }
    let final_pos = skip_spaces(data, cursor);
    if !data[final_pos..].starts_with(b"?>") {
        return None;
    }
    Some((version, encoding))
}

fn parse_raw_name(data: &[u8], pos: usize) -> Option<Vec<u8>> {
    let first = *data.get(pos)?;
    if !(first.is_ascii_alphabetic() || matches!(first, b'_' | b':' | 0x80..=0xFF)) {
        return None;
    }
    let mut end = pos + 1;
    while let Some(&byte) = data.get(end) {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-' | 0x80..=0xFF) {
            end += 1;
        } else {
            break;
        }
    }
    Some(data[pos..end].to_vec())
}

fn is_name_start_char(ch: char, allow_colon: bool) -> bool {
    if allow_colon && ch == ':' {
        return true;
    }
    let cp = ch as u32;
    ch.is_ascii_alphabetic()
        || ch == '_'
        || (0xC0..=0xD6).contains(&cp)
        || (0xD8..=0xF6).contains(&cp)
        || (0xF8..=0x2FF).contains(&cp)
        || (0x370..=0x37D).contains(&cp)
        || (0x37F..=0x1FFF).contains(&cp)
        || (0x200C..=0x200D).contains(&cp)
        || (0x2070..=0x218F).contains(&cp)
        || (0x2C00..=0x2FEF).contains(&cp)
        || (0x3001..=0xD7FF).contains(&cp)
        || (0xF900..=0xFDCF).contains(&cp)
        || (0xFDF0..=0xFFFD).contains(&cp)
        || (0x10000..=0xEFFFF).contains(&cp)
}

fn is_name_char(ch: char, allow_colon: bool) -> bool {
    if is_name_start_char(ch, allow_colon) {
        return true;
    }
    let cp = ch as u32;
    ch.is_ascii_digit()
        || ch == '-'
        || ch == '.'
        || cp == 0xB7
        || (0x300..=0x36F).contains(&cp)
        || (0x203F..=0x2040).contains(&cp)
}

fn valid_name(bytes: &[u8], kind: NameKind) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    let mut chars = text.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    let allow_colon = matches!(kind, NameKind::XmlName);
    if !is_name_start_char(first, allow_colon) {
        return false;
    }
    chars.all(|ch| is_name_char(ch, allow_colon))
}

fn split_qualified_name(name: &str) -> Option<(Option<String>, String)> {
    let mut parts = name.split(':');
    let first = parts.next()?;
    match parts.next() {
        None => Some((None, first.to_string())),
        Some(second) => {
            if parts.next().is_some() || first.is_empty() || second.is_empty() {
                return None;
            }
            Some((Some(first.to_string()), second.to_string()))
        }
    }
}

fn forbidden_char(version: XmlVersion, ch: char) -> bool {
    let cp = ch as u32;
    if matches!(cp, 0xFFFE | 0xFFFF) {
        return true;
    }
    match version {
        XmlVersion::V10 => {
            matches!(cp, 0x00..=0x08 | 0x0B | 0x0C | 0x0E..=0x1F)
        }
        XmlVersion::V11 => {
            matches!(cp, 0x00..=0x08 | 0x0B | 0x0C | 0x0E..=0x1F | 0x7F..=0x84 | 0x86..=0x9F)
        }
    }
}

fn valid_text(consumed: &[u8], mode: Mode, version: XmlVersion) -> bool {
    if mode == Mode::Replaced
        && consumed
            .windows(3)
            .any(|window| window == "\u{FFFD}".as_bytes())
    {
        return false;
    }
    let Ok(text) = std::str::from_utf8(consumed) else {
        return false;
    };
    !text.chars().any(|ch| forbidden_char(version, ch))
}

fn skip_comment(data: &[u8], pos: usize) -> Option<usize> {
    if !data[pos..].starts_with(b"<!--") {
        return None;
    }
    let close = data[pos + 4..]
        .windows(2)
        .position(|window| window == b"--")
        .map(|offset| pos + 4 + offset)?;
    if data.get(close..close + 3) == Some(b"-->") {
        Some(close + 3)
    } else {
        None
    }
}

fn skip_processing_instruction(data: &[u8], pos: usize) -> Option<usize> {
    if !data[pos..].starts_with(b"<?") {
        return None;
    }
    let target = parse_raw_name(data, pos + 2)?;
    let reserved = target.eq_ignore_ascii_case(b"xml");
    if pos != 0 && reserved {
        return None;
    }
    if !(pos == 0 && reserved || valid_name(&target, NameKind::XmlName)) {
        return None;
    }
    let after = pos + 2 + target.len();
    let at_close = data.get(after..after + 2) == Some(b"?>");
    let at_space = after < data.len() && is_xml_space(data[after]);
    if !at_close && !at_space {
        return None;
    }
    let close = data[after..]
        .windows(2)
        .position(|window| window == b"?>")
        .map(|offset| after + offset)?;
    Some(close + 2)
}

fn skip_quoted_literal(data: &[u8], open: usize, quote: u8) -> Option<usize> {
    find_byte(data, open + 1, quote).map(|close| close + 1)
}

fn skip_doctype(data: &[u8], start: usize) -> Option<usize> {
    let mut pos = start;
    let mut depth = 0i32;
    while pos < data.len() {
        let byte = data[pos];
        match byte {
            b'"' | b'\'' => {
                pos = skip_quoted_literal(data, pos, byte)?;
            }
            b'[' => {
                depth += 1;
                pos += 1;
            }
            b']' => {
                depth -= 1;
                pos += 1;
            }
            b'<' => {
                if data[pos..].starts_with(b"<!--") {
                    pos = skip_comment(data, pos)?;
                } else if data[pos..].starts_with(b"<?") {
                    pos = skip_processing_instruction(data, pos)?;
                } else {
                    pos += 1;
                }
            }
            b'>' => {
                if depth <= 0 {
                    return Some(pos + 1);
                }
                pos += 1;
            }
            _ => pos += 1,
        }
    }
    None
}

fn root_element(decoded: &Decoded) -> Option<(Option<String>, String)> {
    let data = &decoded.data;
    let mut pos = 0usize;
    let mut doctype_seen = false;
    loop {
        pos = skip_spaces(data, pos);
        if data[pos..].starts_with(b"<?") {
            pos = skip_processing_instruction(data, pos)?;
        } else if data[pos..].starts_with(b"<!--") {
            pos = skip_comment(data, pos)?;
        } else if data[pos..].starts_with(b"<!DOCTYPE") {
            doctype_seen = true;
            pos = skip_doctype(data, pos + 9)?;
        } else {
            return parse_start_tag(data, pos, decoded, doctype_seen);
        }
    }
}

struct Attribute {
    name: Vec<u8>,
    value: Vec<u8>,
}

fn parse_start_tag(
    data: &[u8],
    pos: usize,
    decoded: &Decoded,
    doctype_seen: bool,
) -> Option<(Option<String>, String)> {
    if data.get(pos) != Some(&b'<') {
        return None;
    }
    let qualified_name = parse_raw_name(data, pos + 1)?;
    let mut cursor = pos + 1 + qualified_name.len();
    let mut attributes: Vec<Attribute> = Vec::new();
    loop {
        let ws_start = cursor;
        let after_ws = skip_spaces(data, cursor);
        if after_ws == ws_start {
            break;
        }
        let Some(name) = parse_raw_name(data, after_ws) else {
            break;
        };
        let mut p = after_ws + name.len();
        p = skip_spaces(data, p);
        if data.get(p) != Some(&b'=') {
            break;
        }
        p += 1;
        p = skip_spaces(data, p);
        let quote = match data.get(p) {
            Some(&b'"') => b'"',
            Some(&b'\'') => b'\'',
            _ => break,
        };
        let value_start = p + 1;
        let mut value_end = value_start;
        while value_end < data.len() && data[value_end] != quote {
            if data[value_end] == b'<' {
                return None;
            }
            value_end += 1;
        }
        if value_end >= data.len() {
            break;
        }
        let value = data[value_start..value_end].to_vec();
        cursor = value_end + 1;
        if attributes.iter().any(|attribute| attribute.name == name) {
            return None;
        }
        attributes.push(Attribute { name, value });
    }
    cursor = skip_spaces(data, cursor);
    let tag_end = if data[cursor..].starts_with(b"/>") {
        cursor + 2
    } else if data.get(cursor) == Some(&b'>') {
        cursor + 1
    } else {
        return None;
    };
    if !valid_text(&data[..tag_end], decoded.mode, decoded.version) {
        return None;
    }
    let bindings = namespace_bindings(&attributes, decoded.version)?;
    if !valid_attributes(&attributes, &bindings, decoded.version, doctype_seen) {
        return None;
    }
    let qualified = std::str::from_utf8(&qualified_name).ok()?;
    resolve_name(qualified, &bindings)
}

fn attribute_string(value: &[u8]) -> Option<String> {
    std::str::from_utf8(value).ok().map(ToString::to_string)
}

fn namespace_bindings(
    attributes: &[Attribute],
    version: XmlVersion,
) -> Option<HashMap<Option<String>, Option<String>>> {
    let mut bindings: HashMap<Option<String>, Option<String>> = HashMap::new();
    bindings.insert(None, None);
    bindings.insert(Some("xml".to_string()), Some(XML_NAMESPACE.to_string()));
    for attribute in attributes {
        let Ok(name) = std::str::from_utf8(&attribute.name) else {
            return None;
        };
        let value = attribute_string(&attribute.value)?;
        if name == "xmlns" {
            if value == XML_NAMESPACE || value == XMLNS_NAMESPACE {
                return None;
            }
            bindings.insert(None, if value.is_empty() { None } else { Some(value) });
        } else if let Some(prefix) = name.strip_prefix("xmlns:") {
            if prefix.is_empty() || prefix.contains(':') || prefix == "xmlns" {
                return None;
            }
            if value.is_empty() {
                if version != XmlVersion::V11 || prefix == "xml" {
                    return None;
                }
                bindings.remove(&Some(prefix.to_string()));
            } else {
                if (prefix == "xml") != (value == XML_NAMESPACE) {
                    return None;
                }
                if value == XMLNS_NAMESPACE {
                    return None;
                }
                bindings.insert(Some(prefix.to_string()), Some(value));
            }
        }
    }
    Some(bindings)
}

fn parse_entity_name(value: &str, start: usize) -> Option<usize> {
    let mut chars = value[start..].char_indices();
    let (_, first) = chars.next()?;
    if !is_name_start_char(first, true) {
        return None;
    }
    let mut end = start + first.len_utf8();
    for (offset, ch) in chars {
        if is_name_char(ch, true) {
            end = start + offset + ch.len_utf8();
        } else {
            break;
        }
    }
    Some(end)
}

fn valid_character_scalar(value: u32, version: XmlVersion) -> bool {
    if value > 0x10FFFF || (0xD800..=0xDFFF).contains(&value) || value == 0xFFFE || value == 0xFFFF
    {
        return false;
    }
    match version {
        XmlVersion::V11 => value >= 1,
        XmlVersion::V10 => matches!(value, 0x9 | 0xA | 0xD) || value >= 0x20,
    }
}

fn valid_character_reference(digits: &str, base: u32, version: XmlVersion) -> bool {
    let significant = digits.trim_start_matches('0');
    if significant.len() > if base == 16 { 6 } else { 7 } {
        return false;
    }
    let Ok(value) = u32::from_str_radix(significant, base) else {
        return false;
    };
    valid_character_scalar(value, version)
}

fn valid_references(value: &str, version: XmlVersion, doctype_seen: bool) -> bool {
    let bytes = value.as_bytes();
    let mut pos = 0;
    while pos < bytes.len() {
        if bytes[pos] != b'&' {
            pos += 1;
            continue;
        }
        let start = pos + 1;
        if bytes.get(start) == Some(&b'#') {
            let (base, digits_start) = if bytes.get(start + 1) == Some(&b'x') {
                (16u32, start + 2)
            } else {
                (10u32, start + 1)
            };
            let mut end = digits_start;
            while end < bytes.len()
                && (if base == 16 {
                    bytes[end].is_ascii_hexdigit()
                } else {
                    bytes[end].is_ascii_digit()
                })
            {
                end += 1;
            }
            if end == digits_start || bytes.get(end) != Some(&b';') {
                return false;
            }
            let Ok(digits) = std::str::from_utf8(&bytes[digits_start..end]) else {
                return false;
            };
            if !valid_character_reference(digits, base, version) {
                return false;
            }
            pos = end + 1;
        } else {
            let Some(end) = parse_entity_name(value, start) else {
                return false;
            };
            if bytes.get(end) != Some(&b';') {
                return false;
            }
            let name = &value[start..end];
            if !doctype_seen && !matches!(name, "amp" | "lt" | "gt" | "apos" | "quot") {
                return false;
            }
            pos = end + 1;
        }
    }
    true
}

fn valid_attributes(
    attributes: &[Attribute],
    bindings: &HashMap<Option<String>, Option<String>>,
    version: XmlVersion,
    doctype_seen: bool,
) -> bool {
    let mut expanded: HashSet<(Option<String>, String)> = HashSet::new();
    for attribute in attributes {
        let Ok(value) = std::str::from_utf8(&attribute.value) else {
            return false;
        };
        if !valid_references(value, version, doctype_seen) {
            return false;
        }
        let Ok(name) = std::str::from_utf8(&attribute.name) else {
            return false;
        };
        if name == "xmlns" {
            continue;
        }
        if let Some(prefix) = name.strip_prefix("xmlns:") {
            if !valid_name(prefix.as_bytes(), NameKind::NcName) {
                return false;
            }
            continue;
        }
        let Some((prefix, local_name)) = split_qualified_name(name) else {
            return false;
        };
        if !valid_name(local_name.as_bytes(), NameKind::NcName) {
            return false;
        }
        if let Some(prefix) = &prefix {
            if !valid_name(prefix.as_bytes(), NameKind::NcName)
                || !bindings.contains_key(&Some(prefix.clone()))
            {
                return false;
            }
        }
        let namespace = prefix.and_then(|prefix| bindings.get(&Some(prefix)).cloned().flatten());
        if !expanded.insert((namespace, local_name)) {
            return false;
        }
    }
    true
}

fn resolve_name(
    qualified_name: &str,
    bindings: &HashMap<Option<String>, Option<String>>,
) -> Option<(Option<String>, String)> {
    let (prefix, local_name) = split_qualified_name(qualified_name)?;
    if !valid_name(local_name.as_bytes(), NameKind::NcName) {
        return None;
    }
    if prefix.as_deref() == Some("xmlns") {
        return None;
    }
    if let Some(prefix) = &prefix {
        if !valid_name(prefix.as_bytes(), NameKind::NcName)
            || !bindings.contains_key(&Some(prefix.clone()))
        {
            return None;
        }
        let namespace = bindings.get(&Some(prefix.clone())).cloned().flatten();
        return Some((namespace, local_name));
    }
    Some((bindings.get(&None).cloned().flatten(), local_name))
}
