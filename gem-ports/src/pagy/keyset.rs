//! Keyset pagination helpers: cursors, predicates and pure in-memory paging.

use std::cmp::Ordering;

use super::PagyError;

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Small dependency-free base64 helpers matching Pagy::B64.
pub mod b64 {
    use super::BASE64;

    pub fn encode(bytes: &[u8]) -> String {
        let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
        for chunk in bytes.chunks(3) {
            let first = u32::from(chunk[0]);
            let second = chunk.get(1).copied().map(u32::from).unwrap_or(0);
            let third = chunk.get(2).copied().map(u32::from).unwrap_or(0);
            let value = (first << 16) | (second << 8) | third;
            out.push(char::from(BASE64[((value >> 18) & 63) as usize]));
            out.push(char::from(BASE64[((value >> 12) & 63) as usize]));
            if chunk.len() > 1 {
                out.push(char::from(BASE64[((value >> 6) & 63) as usize]));
            } else {
                out.push('=');
            }
            if chunk.len() > 2 {
                out.push(char::from(BASE64[(value & 63) as usize]));
            } else {
                out.push('=');
            }
        }
        out
    }

    pub fn decode(encoded: &str) -> Option<Vec<u8>> {
        let cleaned: Vec<u8> = encoded
            .bytes()
            .filter(|byte| !byte.is_ascii_whitespace())
            .collect();
        let mut data = cleaned;
        while !data.len().is_multiple_of(4) {
            data.push(b'=');
        }
        if !data.len().is_multiple_of(4) {
            return None;
        }
        let mut out = Vec::with_capacity(data.len() / 4 * 3);
        for (index, chunk) in data.chunks(4).enumerate() {
            let last_chunk = (index + 1) * 4 == data.len();
            let mut values = [0u8; 4];
            let mut padding = 0usize;
            for (slot, &byte) in chunk.iter().enumerate() {
                if byte == b'=' {
                    if !last_chunk || slot < 2 {
                        return None;
                    }
                    padding += 1;
                    values[slot] = 0;
                } else {
                    if padding > 0 {
                        return None;
                    }
                    values[slot] = decode_base64_byte(byte)?;
                }
            }
            if padding > 2 {
                return None;
            }
            let value = (u32::from(values[0]) << 18)
                | (u32::from(values[1]) << 12)
                | (u32::from(values[2]) << 6)
                | u32::from(values[3]);
            out.push(((value >> 16) & 0xff) as u8);
            if padding < 2 {
                out.push(((value >> 8) & 0xff) as u8);
            }
            if padding == 0 {
                out.push((value & 0xff) as u8);
            }
        }
        Some(out)
    }

    fn decode_base64_byte(byte: u8) -> Option<u8> {
        match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }

    pub fn urlsafe_encode(bytes: &[u8]) -> String {
        encode(bytes)
            .trim_end_matches('=')
            .replace('+', "-")
            .replace('/', "_")
    }

    pub fn urlsafe_decode(encoded: &str) -> Option<Vec<u8>> {
        let translated = encoded.replace('-', "+").replace('_', "/");
        decode(&translated)
    }
}

pub fn b64_encode(bytes: &[u8]) -> String {
    b64::encode(bytes)
}

pub fn b64_decode(encoded: &str) -> Option<Vec<u8>> {
    b64::decode(encoded)
}

pub fn b64_urlsafe_encode(bytes: &[u8]) -> String {
    b64::urlsafe_encode(bytes)
}

pub fn b64_urlsafe_decode(encoded: &str) -> Option<Vec<u8>> {
    b64::urlsafe_decode(encoded)
}

/// A scalar value stored in a keyset cursor.
#[derive(Debug, Clone, PartialEq)]
pub enum KeysetValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
}

impl From<&str> for KeysetValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_string())
    }
}

impl From<String> for KeysetValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<i64> for KeysetValue {
    fn from(value: i64) -> Self {
        Self::Int(value)
    }
}

impl From<usize> for KeysetValue {
    fn from(value: usize) -> Self {
        Self::Int(i64::try_from(value).unwrap_or(i64::MAX))
    }
}

/// Sort direction of one keyset column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    Asc,
    Desc,
}

impl SortDirection {
    fn operator(self) -> &'static str {
        match self {
            Self::Asc => ">",
            Self::Desc => "<",
        }
    }

    fn hint_operator(self) -> &'static str {
        match self {
            Self::Asc => ">=",
            Self::Desc => "<=",
        }
    }
}

/// SQL identifier quoting style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IdentifierStyle {
    #[default]
    DoubleQuote,
    Backtick,
}

/// Ordered keyset columns and SQL predicate configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeysetPlan {
    pub table: Option<String>,
    pub keyset: Vec<(String, SortDirection)>,
    pub tuple_comparison: bool,
    pub identifier_style: IdentifierStyle,
}

impl KeysetPlan {
    pub fn new(keyset: Vec<(String, SortDirection)>) -> Result<Self, PagyError> {
        if keyset.is_empty() {
            return Err(PagyError::Internal("the set must be ordered".into()));
        }
        Ok(Self {
            table: None,
            keyset,
            tuple_comparison: false,
            identifier_style: IdentifierStyle::DoubleQuote,
        })
    }

    pub fn from_pairs(pairs: &[(&str, SortDirection)]) -> Result<Self, PagyError> {
        Self::new(
            pairs
                .iter()
                .map(|(column, direction)| ((*column).to_string(), *direction))
                .collect(),
        )
    }

    pub fn with_table(mut self, table: &str) -> Self {
        self.table = Some(table.to_string());
        self
    }

    pub fn with_tuple_comparison(mut self, enabled: bool) -> Self {
        self.tuple_comparison = enabled;
        self
    }

    pub fn with_identifier_style(mut self, style: IdentifierStyle) -> Self {
        self.identifier_style = style;
        self
    }

    pub fn identifiers(&self) -> Vec<String> {
        self.keyset
            .iter()
            .map(|(column, _)| self.identifier(column))
            .collect()
    }

    fn identifier(&self, column: &str) -> String {
        match self.identifier_style {
            IdentifierStyle::DoubleQuote => match &self.table {
                Some(table) => format!("\"{table}\".\"{column}\""),
                None => format!("\"{column}\""),
            },
            IdentifierStyle::Backtick => match &self.table {
                Some(table) => format!("`{table}`.`{column}`"),
                None => format!("`{column}`"),
            },
        }
    }

    fn placeholder(column: &str, prefix: Option<&str>) -> String {
        format!(":{}{column}", prefix.unwrap_or(""))
    }

    /// Build the parameterized predicate selecting rows after a cutoff.
    pub fn compose_predicate(&self, prefix: Option<&str>) -> String {
        if self.keyset.is_empty() {
            return String::new();
        }
        let all_asc = self
            .keyset
            .iter()
            .all(|(_, direction)| *direction == SortDirection::Asc);
        let all_desc = self
            .keyset
            .iter()
            .all(|(_, direction)| *direction == SortDirection::Desc);
        if self.tuple_comparison && (all_asc || all_desc) {
            let columns: Vec<String> = self
                .keyset
                .iter()
                .map(|(column, _)| self.identifier(column))
                .collect();
            let placeholders: Vec<String> = self
                .keyset
                .iter()
                .map(|(column, _)| Self::placeholder(column, prefix))
                .collect();
            let operator = self.keyset[0].1.operator();
            return format!(
                "({}) {operator} ({})",
                columns.join(", "),
                placeholders.join(", ")
            );
        }
        let mut remaining = self.keyset.clone();
        let mut ors = Vec::new();
        while let Some((column, direction)) = remaining.pop() {
            let mut ands: Vec<String> = remaining
                .iter()
                .map(|(key, _)| {
                    format!(
                        "{} = {}",
                        self.identifier(key),
                        Self::placeholder(key, prefix)
                    )
                })
                .collect();
            ands.push(format!(
                "{} {} {}",
                self.identifier(&column),
                direction.operator(),
                Self::placeholder(&column, prefix)
            ));
            ors.push(format!("({})", ands.join(" AND ")));
        }
        let query = ors.join(" OR ");
        if self.keyset.len() > 1 {
            let (column, direction) = &self.keyset[0];
            let hint = format!(
                "{} {} {}",
                self.identifier(column),
                direction.hint_operator(),
                Self::placeholder(column, prefix)
            );
            format!("{hint} AND ({query})")
        } else {
            query
        }
    }

    /// Named arguments matching [`Self::compose_predicate`].
    pub fn arguments_from(
        &self,
        cutoff: &[KeysetValue],
        prefix: Option<&str>,
    ) -> Vec<(String, KeysetValue)> {
        self.keyset
            .iter()
            .zip(cutoff.iter())
            .map(|((column, _), value)| {
                (format!("{}{column}", prefix.unwrap_or("")), value.clone())
            })
            .collect()
    }
}

/// Decode a base64url keyset page parameter into an array of cutoff values.
pub fn decode_page(page: Option<&str>) -> Option<Vec<KeysetValue>> {
    let page = page?;
    let raw = b64::urlsafe_decode(page)?;
    let text = std::str::from_utf8(&raw).ok()?;
    let mut parser = JsonParser::new(text);
    let values = parser.parse_array()?;
    parser.finish().then_some(values)
}

/// Encode cutoff values into a base64url page token.
pub fn encode_page(values: &[KeysetValue]) -> String {
    let mut json = String::from("[");
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            json.push(',');
        }
        match value {
            KeysetValue::Null => json.push_str("null"),
            KeysetValue::Bool(flag) => json.push_str(if *flag { "true" } else { "false" }),
            KeysetValue::Int(number) => json.push_str(&number.to_string()),
            KeysetValue::Float(number) => {
                if !number.is_finite() {
                    json.push_str("null");
                } else if number.fract() == 0.0 {
                    json.push_str(&format!("{number:.1}"));
                } else {
                    json.push_str(&number.to_string());
                }
            }
            KeysetValue::String(text) => push_json_string(text, &mut json),
        }
    }
    json.push(']');
    b64::urlsafe_encode(json.as_bytes())
}

fn push_json_string(text: &str, out: &mut String) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            ch if ch < ' ' => {
                out.push_str(&format!("\\u{:04x}", ch as u32));
            }
            ch => out.push(ch),
        }
    }
    out.push('"');
}

struct JsonParser<'a> {
    input: &'a str,
    bytes: &'a [u8],
    position: usize,
}

impl<'a> JsonParser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            input,
            bytes: input.as_bytes(),
            position: 0,
        }
    }

    fn finish(&mut self) -> bool {
        self.skip_ws();
        self.position == self.bytes.len()
    }

    fn skip_ws(&mut self) {
        while self
            .bytes
            .get(self.position)
            .is_some_and(|byte| byte.is_ascii_whitespace())
        {
            self.position += 1;
        }
    }

    fn parse_array(&mut self) -> Option<Vec<KeysetValue>> {
        self.skip_ws();
        if self.bytes.get(self.position) != Some(&b'[') {
            return None;
        }
        self.position += 1;
        let mut values = Vec::new();
        self.skip_ws();
        if self.bytes.get(self.position) == Some(&b']') {
            self.position += 1;
            return Some(values);
        }
        loop {
            values.push(self.parse_value()?);
            self.skip_ws();
            match self.bytes.get(self.position) {
                Some(b',') => {
                    self.position += 1;
                }
                Some(b']') => {
                    self.position += 1;
                    return Some(values);
                }
                _ => return None,
            }
        }
    }

    fn parse_value(&mut self) -> Option<KeysetValue> {
        self.skip_ws();
        match self.bytes.get(self.position).copied()? {
            b'n' => {
                self.expect_literal("null")?;
                Some(KeysetValue::Null)
            }
            b't' => {
                self.expect_literal("true")?;
                Some(KeysetValue::Bool(true))
            }
            b'f' => {
                self.expect_literal("false")?;
                Some(KeysetValue::Bool(false))
            }
            b'"' => self.parse_string().map(KeysetValue::String),
            b'-' | b'0'..=b'9' => self.parse_number(),
            _ => None,
        }
    }

    fn expect_literal(&mut self, literal: &str) -> Option<()> {
        if self.input.get(self.position..)?.starts_with(literal) {
            self.position += literal.len();
            Some(())
        } else {
            None
        }
    }

    fn parse_number(&mut self) -> Option<KeysetValue> {
        let start = self.position;
        if self.bytes.get(self.position) == Some(&b'-') {
            self.position += 1;
        }
        let digits_start = self.position;
        while self
            .bytes
            .get(self.position)
            .is_some_and(u8::is_ascii_digit)
        {
            self.position += 1;
        }
        if self.position == digits_start {
            return None;
        }
        let mut floating = false;
        if self.bytes.get(self.position) == Some(&b'.') {
            floating = true;
            self.position += 1;
            let fraction_start = self.position;
            while self
                .bytes
                .get(self.position)
                .is_some_and(u8::is_ascii_digit)
            {
                self.position += 1;
            }
            if self.position == fraction_start {
                return None;
            }
        }
        if matches!(self.bytes.get(self.position), Some(b'e' | b'E')) {
            floating = true;
            self.position += 1;
            if matches!(self.bytes.get(self.position), Some(b'+' | b'-')) {
                self.position += 1;
            }
            let exponent_start = self.position;
            while self
                .bytes
                .get(self.position)
                .is_some_and(u8::is_ascii_digit)
            {
                self.position += 1;
            }
            if self.position == exponent_start {
                return None;
            }
        }
        let text = self.input.get(start..self.position)?;
        if floating {
            text.parse::<f64>().ok().map(KeysetValue::Float)
        } else {
            text.parse::<i64>()
                .ok()
                .map(KeysetValue::Int)
                .or_else(|| text.parse::<f64>().ok().map(KeysetValue::Float))
        }
    }

    fn parse_string(&mut self) -> Option<String> {
        if self.bytes.get(self.position) != Some(&b'"') {
            return None;
        }
        self.position += 1;
        let mut out = String::new();
        while let Some(&byte) = self.bytes.get(self.position) {
            match byte {
                b'"' => {
                    self.position += 1;
                    return Some(out);
                }
                b'\\' => {
                    self.position += 1;
                    let escaped = *self.bytes.get(self.position)?;
                    self.position += 1;
                    match escaped {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{08}'),
                        b'f' => out.push('\u{0c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let first = self.parse_hex4()?;
                            if (0xD800..=0xDBFF).contains(&first) {
                                if self.bytes.get(self.position..self.position + 2) != Some(b"\\u")
                                {
                                    return None;
                                }
                                self.position += 2;
                                let second = self.parse_hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&second) {
                                    return None;
                                }
                                let code = 0x10000
                                    + ((u32::from(first) - 0xD800) << 10)
                                    + (u32::from(second) - 0xDC00);
                                out.push(char::from_u32(code)?);
                            } else {
                                out.push(char::from_u32(u32::from(first))?);
                            }
                        }
                        _ => return None,
                    }
                }
                byte if byte < 0x20 => return None,
                _ => {
                    let ch = self.input.get(self.position..)?.chars().next()?;
                    out.push(ch);
                    self.position += ch.len_utf8();
                }
            }
        }
        None
    }

    fn parse_hex4(&mut self) -> Option<u16> {
        let end = self.position + 4;
        let text = self.input.get(self.position..end)?;
        let value = u16::from_str_radix(text, 16).ok()?;
        self.position = end;
        Some(value)
    }
}

fn compare_values(left: &KeysetValue, right: &KeysetValue) -> Ordering {
    match (left, right) {
        (KeysetValue::Null, KeysetValue::Null) => Ordering::Equal,
        (KeysetValue::Null, _) => Ordering::Less,
        (_, KeysetValue::Null) => Ordering::Greater,
        (KeysetValue::Bool(left), KeysetValue::Bool(right)) => left.cmp(right),
        (KeysetValue::Int(left), KeysetValue::Int(right)) => left.cmp(right),
        (KeysetValue::Float(left), KeysetValue::Float(right)) => {
            left.partial_cmp(right).unwrap_or(Ordering::Equal)
        }
        (KeysetValue::Int(left), KeysetValue::Float(right)) => {
            (*left as f64).partial_cmp(right).unwrap_or(Ordering::Equal)
        }
        (KeysetValue::Float(left), KeysetValue::Int(right)) => left
            .partial_cmp(&(*right as f64))
            .unwrap_or(Ordering::Equal),
        (KeysetValue::String(left), KeysetValue::String(right)) => left.cmp(right),
        _ => rank(left).cmp(&rank(right)),
    }
}

fn rank(value: &KeysetValue) -> u8 {
    match value {
        KeysetValue::Null => 0,
        KeysetValue::Bool(_) => 1,
        KeysetValue::Int(_) | KeysetValue::Float(_) => 2,
        KeysetValue::String(_) => 3,
    }
}

fn compare_tuples(
    left: &[KeysetValue],
    right: &[KeysetValue],
    keyset: &[(String, SortDirection)],
) -> Ordering {
    for (index, (_, direction)) in keyset.iter().enumerate() {
        let ordering = compare_values(
            left.get(index).unwrap_or(&KeysetValue::Null),
            right.get(index).unwrap_or(&KeysetValue::Null),
        );
        if ordering != Ordering::Equal {
            return match direction {
                SortDirection::Asc => ordering,
                SortDirection::Desc => ordering.reverse(),
            };
        }
    }
    Ordering::Equal
}

/// One pure in-memory keyset page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeysetPage {
    /// Original indexes of the rows on this page, in keyset order.
    pub indices: Vec<usize>,
    /// Cursor for the next page, or `None` when this is the last page.
    pub next: Option<String>,
}

/// Sort rows by a keyset plan, apply an optional cursor and take `limit` rows.
pub fn keyset_page<T, F>(
    rows: &[T],
    plan: &KeysetPlan,
    limit: usize,
    cursor: Option<&str>,
    mut key_values: F,
) -> Result<KeysetPage, PagyError>
where
    F: FnMut(&T) -> Vec<KeysetValue>,
{
    if plan.keyset.is_empty() {
        return Err(PagyError::Internal("the set must be ordered".into()));
    }
    if limit == 0 {
        return Err(PagyError::option("limit", ">= 1", 0));
    }
    let keys: Vec<Vec<KeysetValue>> = rows.iter().map(&mut key_values).collect();
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by(|&left, &right| compare_tuples(&keys[left], &keys[right], &plan.keyset));
    let cutoff = cursor
        .and_then(|page| decode_page(Some(page)))
        .filter(|values| values.len() == plan.keyset.len());
    let filtered: Vec<usize> = order
        .into_iter()
        .filter(|&index| match &cutoff {
            Some(cutoff) => compare_tuples(&keys[index], cutoff, &plan.keyset) == Ordering::Greater,
            None => true,
        })
        .collect();
    let more = filtered.len() > limit;
    let indices: Vec<usize> = filtered.into_iter().take(limit).collect();
    let next = if more {
        indices.last().map(|&index| encode_page(&keys[index]))
    } else {
        None
    };
    Ok(KeysetPage { indices, next })
}
