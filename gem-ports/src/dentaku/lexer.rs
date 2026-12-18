//! Tokenizer for the Dentaku formula language.

use std::collections::HashMap;

use super::types::{lowercase_ruby, tokenizer_error, DateTimeValue, DentakuError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenCategory {
    Numeric,
    String,
    Logical,
    Identifier,
    DateTime,
    Function,
    Operator,
    Comparator,
    Combinator,
    Grouping,
    Array,
    Access,
    MemberAccess,
    Case,
    Null,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Number(f64),
    String(String),
    Bool(bool),
    Null,
    DateTime(DateTimeValue),
    Identifier(String),
    Function(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    BitOr,
    BitAnd,
    ShiftLeft,
    ShiftRight,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    Xor,
    Not,
    LParen,
    RParen,
    Comma,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Member(String),
    Case,
    When,
    Then,
    Else,
    End,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub raw: String,
    pub space_before: bool,
    pub space_after: bool,
}

impl Token {
    pub fn category(&self) -> TokenCategory {
        match self.kind {
            TokenKind::Number(_) => TokenCategory::Numeric,
            TokenKind::String(_) => TokenCategory::String,
            TokenKind::Bool(_) => TokenCategory::Logical,
            TokenKind::Null => TokenCategory::Null,
            TokenKind::DateTime(_) => TokenCategory::DateTime,
            TokenKind::Identifier(_) => TokenCategory::Identifier,
            TokenKind::Function(_) => TokenCategory::Function,
            TokenKind::Plus
            | TokenKind::Minus
            | TokenKind::Star
            | TokenKind::Slash
            | TokenKind::Percent
            | TokenKind::Caret
            | TokenKind::BitOr
            | TokenKind::BitAnd
            | TokenKind::ShiftLeft
            | TokenKind::ShiftRight => TokenCategory::Operator,
            TokenKind::Eq
            | TokenKind::Ne
            | TokenKind::Lt
            | TokenKind::Le
            | TokenKind::Gt
            | TokenKind::Ge => TokenCategory::Comparator,
            TokenKind::And | TokenKind::Or | TokenKind::Xor | TokenKind::Not => {
                TokenCategory::Combinator
            }
            TokenKind::LParen | TokenKind::RParen | TokenKind::Comma => TokenCategory::Grouping,
            TokenKind::LBrace | TokenKind::RBrace => TokenCategory::Array,
            TokenKind::LBracket | TokenKind::RBracket => TokenCategory::Access,
            TokenKind::Member(_) => TokenCategory::MemberAccess,
            TokenKind::Case
            | TokenKind::When
            | TokenKind::Then
            | TokenKind::Else
            | TokenKind::End => TokenCategory::Case,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TokenizeOptions {
    pub raw_date_literals: bool,
    /// Canonical function name -> aliases.
    pub aliases: HashMap<String, Vec<String>>,
}

impl Default for TokenizeOptions {
    fn default() -> Self {
        Self {
            raw_date_literals: true,
            aliases: HashMap::new(),
        }
    }
}

pub fn tokenize(input: &str, options: &TokenizeOptions) -> Result<Vec<Token>, DentakuError> {
    let stripped = strip_comments(input)?;
    let mut alias_lookup = HashMap::new();
    for (canonical, aliases) in &options.aliases {
        let canonical = lowercase_ruby(canonical);
        for alias in aliases {
            alias_lookup.insert(lowercase_ruby(alias), canonical.clone());
        }
    }
    tokenize_stripped(&stripped, options, &alias_lookup)
}

fn strip_comments(input: &str) -> Result<String, DentakuError> {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut pos = 0usize;
    while pos < bytes.len() {
        if bytes[pos..].starts_with(b"/*") {
            let mut end = pos + 2;
            let mut closed = None;
            while end + 1 < bytes.len() {
                if bytes[end] == b'*' && bytes[end + 1] == b'/' {
                    closed = Some(end + 2);
                    break;
                }
                end += 1;
            }
            let Some(next) = closed else {
                return Err(tokenizer_error(pos, "unterminated comment"));
            };
            pos = next;
        } else {
            let ch = input[pos..].chars().next().expect("char boundary");
            out.push(ch);
            pos += ch.len_utf8();
        }
    }
    Ok(out)
}

fn tokenize_stripped(
    input: &str,
    options: &TokenizeOptions,
    aliases: &HashMap<String, String>,
) -> Result<Vec<Token>, DentakuError> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut nesting = 0isize;
    let mut pos = 0usize;
    while pos < input.len() {
        let had_whitespace = consume_whitespace(input, &mut pos);
        if pos >= input.len() {
            break;
        }
        let rest = &input[pos..];
        let ch = rest.chars().next().expect("char boundary");
        let token_start = pos;

        // Strings.
        if ch == '"' || ch == '\'' {
            let quote = ch;
            pos += 1;
            let body_start = pos;
            let Some(offset) = input[pos..].find(quote) else {
                return Err(tokenizer_error(token_start, "unterminated string literal"));
            };
            pos += offset;
            let body = input[body_start..pos].to_string();
            pos += 1;
            push_token(
                &mut tokens,
                TokenKind::String(body),
                &input[token_start..pos],
                token_start,
                pos,
                had_whitespace,
                input,
            );
            continue;
        }

        // Backtick quoted identifiers.
        if ch == '`' {
            pos += 1;
            let body_start = pos;
            let Some(offset) = input[pos..].find('`') else {
                return Err(tokenizer_error(
                    token_start,
                    "unterminated quoted identifier",
                ));
            };
            pos += offset;
            let body = input[body_start..pos].to_string();
            pos += 1;
            push_token(
                &mut tokens,
                TokenKind::Identifier(body),
                &input[token_start..pos],
                token_start,
                pos,
                had_whitespace,
                input,
            );
            continue;
        }

        // Date/time literals before numbers.
        if options.raw_date_literals && ch.is_ascii_digit() {
            if let Some((datetime, end)) = scan_datetime(input, pos)? {
                pos = end;
                push_token(
                    &mut tokens,
                    TokenKind::DateTime(datetime),
                    &input[token_start..pos],
                    token_start,
                    pos,
                    had_whitespace,
                    input,
                );
                continue;
            }
        }

        // Hexadecimal and decimal numbers.
        if ch.is_ascii_digit() || (ch == '.' && next_is_digit(rest)) {
            if let Some((kind, end)) = scan_number(input, pos)? {
                pos = end;
                push_token(
                    &mut tokens,
                    kind,
                    &input[token_start..pos],
                    token_start,
                    pos,
                    had_whitespace,
                    input,
                );
                continue;
            }
        }

        // Member access: only after `]`, `)` or another member access, with no
        // whitespace before the dot.
        if ch == '.' {
            let eligible = matches!(
                tokens.last().map(|token| &token.kind),
                Some(TokenKind::RBracket) | Some(TokenKind::RParen) | Some(TokenKind::Member(_))
            );
            let member_first = input[token_start + 1..].chars().next();
            if eligible && member_first.is_some_and(|first| first.is_alphabetic() || first == '_') {
                if had_whitespace {
                    return Err(tokenizer_error(
                        token_start,
                        "parse error: whitespace before member access",
                    ));
                }
                pos += 1;
                let name_start = pos;
                while let Some(character) = input[pos..].chars().next() {
                    if character.is_alphanumeric() || character == '_' {
                        pos += character.len_utf8();
                    } else {
                        break;
                    }
                }
                let name = input[name_start..pos].to_string();
                push_token(
                    &mut tokens,
                    TokenKind::Member(name),
                    &input[token_start..pos],
                    token_start,
                    pos,
                    had_whitespace,
                    input,
                );
                continue;
            }
            if !starts_dotted_identifier(&input[token_start..]) {
                return Err(tokenizer_error(token_start, "parse error at: '.'"));
            }
        }

        // Words: keywords, function calls and identifiers. Numeric-looking
        // words that were not valid numbers (for example `1foo`) fall through
        // to identifiers, matching Dentaku's word-boundary numeric scanner.
        if is_word_start(ch)
            || ch.is_ascii_digit()
            || (ch == '.' && starts_dotted_identifier(&input[pos..]))
        {
            let (kind, end) = scan_word(input, pos, had_whitespace, tokens.last(), aliases)?;
            pos = end;
            // Function scanner emits the function token and its opening
            // parenthesis together.
            match kind {
                TokenKind::Function(name) => {
                    push_token(
                        &mut tokens,
                        TokenKind::Function(name.clone()),
                        &name,
                        token_start,
                        pos,
                        had_whitespace,
                        input,
                    );
                    push_synthetic(&mut tokens, TokenKind::LParen, "(", token_start, pos, input);
                    nesting += 1;
                }
                other => push_token(
                    &mut tokens,
                    other,
                    &input[token_start..pos],
                    token_start,
                    pos,
                    had_whitespace,
                    input,
                ),
            }
            continue;
        }

        // Two-character operators and punctuation.
        let next = input[pos + ch.len_utf8()..].chars().next();
        let (kind, len) = match (ch, next) {
            ('<', Some('=')) => (TokenKind::Le, 2),
            ('>', Some('=')) => (TokenKind::Ge, 2),
            ('!', Some('=')) => (TokenKind::Ne, 2),
            ('<', Some('>')) => (TokenKind::Ne, 2),
            ('=', Some('=')) => (TokenKind::Eq, 2),
            ('<', Some('<')) => (TokenKind::ShiftLeft, 2),
            ('>', Some('>')) => (TokenKind::ShiftRight, 2),
            ('&', Some('&')) => (TokenKind::And, 2),
            ('|', Some('|')) => (TokenKind::Or, 2),
            ('+', _) => (TokenKind::Plus, 1),
            ('-', _) => (TokenKind::Minus, 1),
            ('*', _) => (TokenKind::Star, 1),
            ('/', _) => (TokenKind::Slash, 1),
            ('%', _) => (TokenKind::Percent, 1),
            ('^', _) => (TokenKind::Caret, 1),
            ('|', _) => (TokenKind::BitOr, 1),
            ('&', _) => (TokenKind::BitAnd, 1),
            ('<', _) => (TokenKind::Lt, 1),
            ('>', _) => (TokenKind::Gt, 1),
            ('=', _) => (TokenKind::Eq, 1),
            ('!', _) => (TokenKind::Not, 1),
            ('(', _) => (TokenKind::LParen, 1),
            (')', _) => (TokenKind::RParen, 1),
            (',', _) => (TokenKind::Comma, 1),
            ('{', _) => (TokenKind::LBrace, 1),
            ('}', _) => (TokenKind::RBrace, 1),
            ('[', _) => (TokenKind::LBracket, 1),
            (']', _) => (TokenKind::RBracket, 1),
            _ => {
                return Err(tokenizer_error(
                    token_start,
                    format!("parse error at: '{}'", &input[token_start..]),
                ))
            }
        };
        pos += len;
        match kind {
            TokenKind::LParen => nesting += 1,
            TokenKind::RParen => {
                nesting -= 1;
                if nesting < 0 {
                    return Err(tokenizer_error(token_start, "too many closing parentheses"));
                }
            }
            _ => {}
        }
        push_token(
            &mut tokens,
            kind,
            &input[token_start..pos],
            token_start,
            pos,
            had_whitespace,
            input,
        );
    }
    if nesting > 0 {
        return Err(tokenizer_error(input.len(), "too many opening parentheses"));
    }
    Ok(tokens)
}

fn consume_whitespace(input: &str, pos: &mut usize) -> bool {
    let start = *pos;
    while let Some(ch) = input[*pos..].chars().next() {
        if ch.is_whitespace() {
            *pos += ch.len_utf8();
        } else {
            break;
        }
    }
    *pos > start
}

fn next_is_digit(rest: &str) -> bool {
    let mut chars = rest.chars();
    chars.next();
    chars.next().is_some_and(|ch| ch.is_ascii_digit())
}

#[allow(clippy::too_many_arguments)]
fn push_token(
    tokens: &mut Vec<Token>,
    kind: TokenKind,
    raw: &str,
    span_start: usize,
    end: usize,
    space_before: bool,
    input: &str,
) {
    let space_after = input[end..]
        .chars()
        .next()
        .map(char::is_whitespace)
        .unwrap_or(true);
    let _ = span_start;
    tokens.push(Token {
        kind,
        raw: raw.to_string(),
        space_before,
        space_after,
    });
}

fn push_synthetic(
    tokens: &mut Vec<Token>,
    kind: TokenKind,
    raw: &str,
    _start: usize,
    _end: usize,
    _input: &str,
) {
    let _ = tokens
        .last_mut()
        .map(|previous| previous.space_after = false);
    tokens.push(Token {
        kind,
        raw: raw.to_string(),
        space_before: false,
        space_after: false,
    });
}

fn scan_number(input: &str, start: usize) -> Result<Option<(TokenKind, usize)>, DentakuError> {
    let rest = &input[start..];
    if rest.starts_with("0x") || rest.starts_with("0X") {
        let mut end = start + 2;
        let digits_start = end;
        while end < input.len() && input.as_bytes()[end].is_ascii_hexdigit() {
            end += 1;
        }
        if end == digits_start {
            return Ok(None);
        }
        if end < input.len() && is_word_continue_char(input[end..].chars().next().unwrap()) {
            return Ok(None);
        }
        let text = &input[digits_start..end];
        let value = u128::from_str_radix(text, 16)
            .ok()
            .map(|v| v as f64)
            .ok_or_else(|| tokenizer_error(start, "invalid hexadecimal number"))?;
        return Ok(Some((TokenKind::Number(value), end)));
    }
    let bytes = input.as_bytes();
    let mut end = start;
    let mut digits = 0usize;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
        digits += 1;
    }
    if end < bytes.len() && bytes[end] == b'.' && bytes.get(end + 1).is_some_and(u8::is_ascii_digit)
    {
        end += 1;
        let mut frac = 0usize;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
            frac += 1;
        }
        digits += frac;
    }
    if digits == 0 {
        return Ok(None);
    }
    if end < bytes.len() && matches!(bytes[end], b'e' | b'E') {
        let exp_start = end;
        end += 1;
        if end < bytes.len() && matches!(bytes[end], b'+' | b'-') {
            end += 1;
        }
        let exp_digits = end;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
        if end == exp_digits {
            end = exp_start;
        }
    }
    if end < bytes.len() && is_word_continue_char(input[end..].chars().next().unwrap()) {
        return Ok(None);
    }
    let raw = &input[start..end];
    let value = raw
        .parse::<f64>()
        .ok()
        .ok_or_else(|| tokenizer_error(start, format!("invalid number {raw:?}")))?;
    Ok(Some((TokenKind::Number(value), end)))
}

fn is_word_start(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_' || is_combining_mark(ch)
}

fn starts_dotted_identifier(input: &str) -> bool {
    let mut rest = input;
    while let Some(stripped) = rest.strip_prefix('.') {
        rest = stripped;
    }
    rest.chars().next().is_some_and(is_word_continue_char)
}

fn is_combining_mark(ch: char) -> bool {
    matches!(
        ch as u32,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F
    )
}

fn is_word_continue_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_' || is_combining_mark(ch)
}

fn scan_word(
    input: &str,
    start: usize,
    _had_whitespace: bool,
    previous: Option<&Token>,
    aliases: &HashMap<String, String>,
) -> Result<(TokenKind, usize), DentakuError> {
    let mut pos = start;
    while let Some(ch) = input[pos..].chars().next() {
        if is_word_continue_char(ch) {
            pos += ch.len_utf8();
        } else {
            break;
        }
    }
    let word_end = pos;
    let mut bang = false;
    if input[pos..].starts_with('!') {
        bang = true;
        pos += 1;
    }
    let word = &input[start..word_end];
    let lower = lowercase_ruby(word);
    let mut after_word = pos;
    while let Some(ch) = input[after_word..].chars().next() {
        if ch.is_whitespace() {
            after_word += ch.len_utf8();
        } else {
            break;
        }
    }
    let followed_by_paren = input[after_word..].starts_with('(');

    let operand_expected = previous.is_none_or(|token| {
        matches!(
            token.kind,
            TokenKind::Plus
                | TokenKind::Minus
                | TokenKind::Star
                | TokenKind::Slash
                | TokenKind::Percent
                | TokenKind::Caret
                | TokenKind::BitOr
                | TokenKind::BitAnd
                | TokenKind::ShiftLeft
                | TokenKind::ShiftRight
                | TokenKind::Eq
                | TokenKind::Ne
                | TokenKind::Lt
                | TokenKind::Le
                | TokenKind::Gt
                | TokenKind::Ge
                | TokenKind::And
                | TokenKind::Or
                | TokenKind::Xor
                | TokenKind::Not
                | TokenKind::LParen
                | TokenKind::Comma
                | TokenKind::LBrace
                | TokenKind::LBracket
                | TokenKind::When
                | TokenKind::Then
                | TokenKind::Else
                | TokenKind::Case
        )
    });

    // Function aliases are checked before keywords; they only apply to calls.
    if followed_by_paren {
        let candidate = if bang {
            format!("{}!", lower)
        } else {
            lower.clone()
        };
        if let Some(canonical) = aliases.get(&candidate) {
            return Ok((TokenKind::Function(canonical.clone()), after_word + 1));
        }
    }

    if !bang {
        match lower.as_str() {
            "null" => return Ok((TokenKind::Null, word_end)),
            "true" => return Ok((TokenKind::Bool(true), word_end)),
            "false" => return Ok((TokenKind::Bool(false), word_end)),
            "case" => return Ok((TokenKind::Case, word_end)),
            "when" => return Ok((TokenKind::When, word_end)),
            "then" => return Ok((TokenKind::Then, word_end)),
            "else" => return Ok((TokenKind::Else, word_end)),
            "end" => return Ok((TokenKind::End, word_end)),
            "not" => {
                if followed_by_paren {
                    return Ok((TokenKind::Function("not".to_string()), after_word + 1));
                }
                return Ok((TokenKind::Not, word_end));
            }
            "and" | "or" | "xor" => {
                if operand_expected && followed_by_paren {
                    return Ok((TokenKind::Function(lower), after_word + 1));
                }
                let kind = match lower.as_str() {
                    "and" => TokenKind::And,
                    "or" => TokenKind::Or,
                    _ => TokenKind::Xor,
                };
                return Ok((kind, word_end));
            }
            _ => {}
        }
    }

    if followed_by_paren {
        let name = if bang { format!("{}!", lower) } else { lower };
        return Ok((TokenKind::Function(name), after_word + 1));
    }

    if bang {
        return Err(tokenizer_error(word_end, "parse error: unexpected '!'"));
    }

    // Identifiers may contain internal dots (`user.age`). Member access after
    // `]` or `)` was handled before this function is called.
    let mut ident_end = word_end;
    loop {
        let dots_start = ident_end;
        let mut probe = dots_start;
        while input[probe..].starts_with('.') {
            probe += 1;
        }
        if probe == dots_start {
            break;
        }
        let Some(next) = input[probe..].chars().next() else {
            break;
        };
        if !is_word_continue_char(next) {
            break;
        }
        ident_end = probe;
        while let Some(ch) = input[ident_end..].chars().next() {
            if is_word_continue_char(ch) {
                ident_end += ch.len_utf8();
            } else {
                break;
            }
        }
    }
    Ok((
        TokenKind::Identifier(input[start..ident_end].to_string()),
        ident_end,
    ))
}

fn scan_datetime(
    input: &str,
    start: usize,
) -> Result<Option<(DateTimeValue, usize)>, DentakuError> {
    let bytes = input.as_bytes();
    let mut digits = 0usize;
    while start + digits < bytes.len() && bytes[start + digits].is_ascii_digit() {
        digits += 1;
    }
    if digits != 2 && digits != 4 {
        return Ok(None);
    }
    let year_end = start + digits;
    if bytes.get(year_end) != Some(&b'-') {
        return Ok(None);
    }
    let mut pos = year_end + 1;
    let month_start = pos;
    while pos < bytes.len() && bytes[pos].is_ascii_digit() && pos - month_start < 2 {
        pos += 1;
    }
    let month_digits = pos - month_start;
    if month_digits == 0 || bytes.get(pos) != Some(&b'-') {
        return Ok(None);
    }
    pos += 1;
    let day_start = pos;
    while pos < bytes.len() && bytes[pos].is_ascii_digit() && pos - day_start < 2 {
        pos += 1;
    }
    let day_digits = pos - day_start;
    if day_digits == 0 {
        return Ok(None);
    }
    if bytes.get(pos).is_some_and(u8::is_ascii_digit) {
        return Ok(None);
    }
    let mut end = pos;
    // Optional time.
    if let Some(&separator) = bytes.get(end) {
        if matches!(separator, b' ' | b'T' | b'|') {
            let after_sep = end + 1;
            if let Some(time_end) = match_time(input, after_sep) {
                end = time_end;
            }
        }
    }
    // Optional zone, allowing one space before it.
    let zone_start = if bytes.get(end) == Some(&b' ') {
        end + 1
    } else {
        end
    };
    if bytes.get(zone_start) == Some(&b'Z') {
        end = zone_start + 1;
    } else if matches!(bytes.get(zone_start), Some(b'+') | Some(b'-'))
        && bytes.get(zone_start + 1).is_some_and(u8::is_ascii_digit)
    {
        let mut cursor = zone_start + 1;
        if cursor + 2 > bytes.len()
            || !bytes[cursor].is_ascii_digit()
            || !bytes[cursor + 1].is_ascii_digit()
        {
            return Ok(None);
        }
        cursor += 2;
        if bytes.get(cursor) == Some(&b':') {
            cursor += 1;
        }
        if cursor + 2 > bytes.len()
            || !bytes[cursor].is_ascii_digit()
            || !bytes[cursor + 1].is_ascii_digit()
        {
            return Ok(None);
        }
        cursor += 2;
        end = cursor;
    }
    if bytes.get(end).is_some_and(u8::is_ascii_digit) {
        return Ok(None);
    }
    let raw = &input[start..end];
    match DateTimeValue::parse(raw) {
        Some(value) => Ok(Some((value, end))),
        None => Err(tokenizer_error(start, format!("invalid date/time {raw:?}"))),
    }
}

fn match_time(input: &str, start: usize) -> Option<usize> {
    let bytes = input.as_bytes();
    let mut pos = start;
    let hour_start = pos;
    while pos < bytes.len() && bytes[pos].is_ascii_digit() && pos - hour_start < 2 {
        pos += 1;
    }
    if pos == hour_start || bytes.get(pos) != Some(&b':') {
        return None;
    }
    pos += 1;
    let minute_start = pos;
    while pos < bytes.len() && bytes[pos].is_ascii_digit() && pos - minute_start < 2 {
        pos += 1;
    }
    if pos == minute_start || bytes.get(pos) != Some(&b':') {
        return None;
    }
    pos += 1;
    let second_start = pos;
    while pos < bytes.len() && bytes[pos].is_ascii_digit() && pos - second_start < 2 {
        pos += 1;
    }
    if pos == second_start {
        return None;
    }
    if bytes.get(pos) == Some(&b'.') {
        pos += 1;
        while pos < bytes.len() && bytes[pos].is_ascii_digit() {
            pos += 1;
        }
    }
    Some(pos)
}
