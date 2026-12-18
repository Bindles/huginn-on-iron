//! Value, date, duration and error types for the Dentaku port.

use std::fmt;

/// A computed or bound value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(f64),
    Bool(bool),
    String(String),
    Null,
    Array(Vec<Value>),
    /// An ordered object with string keys. Member access is case-insensitive
    /// unless the calculator is in case-sensitive mode.
    Object(Vec<(String, Value)>),
    DateTime(DateTimeValue),
    Duration(DurationValue),
    /// Marker used by lenient bulk solving for formulas that failed.
    Undefined,
}

impl Value {
    pub fn number(value: f64) -> Self {
        Value::Number(value)
    }

    pub fn string(value: impl Into<String>) -> Self {
        Value::String(value.into())
    }

    pub fn array(values: Vec<Value>) -> Self {
        Value::Array(values)
    }

    /// Ruby-style truthiness: only `false` and `nil` are false.
    pub fn is_truthy(&self) -> bool {
        !matches!(self, Value::Bool(false) | Value::Null | Value::Undefined)
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            Value::Number(number) => Some(*number),
            _ => None,
        }
    }

    /// Get an object member by exact key first, then case-insensitively unless
    /// `case_sensitive` is set.
    pub fn member(&self, key: &str, case_sensitive: bool) -> Option<&Value> {
        let Value::Object(entries) = self else {
            return None;
        };
        if let Some((_, value)) = entries.iter().find(|(name, _)| name == key) {
            return Some(value);
        }
        if case_sensitive {
            return None;
        }
        entries
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(key))
            .map(|(_, value)| value)
    }

    /// Ruby `to_s`-like text used by string functions and CONCAT.
    pub fn to_display_string(&self) -> String {
        match self {
            Value::Number(number) => format_number(*number),
            Value::Bool(flag) => flag.to_string(),
            Value::String(text) => text.clone(),
            Value::Null | Value::Undefined => String::new(),
            Value::Array(items) => {
                let parts: Vec<String> = items.iter().map(Value::inspect_string).collect();
                format!("[{}]", parts.join(", "))
            }
            Value::Object(entries) => {
                let parts: Vec<String> = entries
                    .iter()
                    .map(|(key, value)| format!("{key:?} => {}", value.inspect_string()))
                    .collect();
                format!("{{{}}}", parts.join(", "))
            }
            Value::DateTime(datetime) => datetime.to_string(),
            Value::Duration(duration) => {
                format!("{} {:?}", format_number(duration.amount), duration.unit).to_lowercase()
            }
        }
    }

    fn inspect_string(&self) -> String {
        match self {
            Value::String(text) => format!("{text:?}"),
            Value::Null => "nil".to_string(),
            Value::Undefined => "undefined".to_string(),
            other => other.to_display_string(),
        }
    }
}

fn format_number(number: f64) -> String {
    if number.is_finite() && number.fract() == 0.0 && number.abs() < 1e15 {
        format!("{number:.0}")
    } else {
        format!("{number}")
    }
}

/// A calendar date or date-time with an optional timezone offset in minutes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DateTimeValue {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub nanosecond: u32,
    pub offset_minutes: i32,
}

impl DateTimeValue {
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        Self::datetime(year, month, day, 0, 0, 0, 0, 0)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn datetime(
        year: i32,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        second: u32,
        nanosecond: u32,
        offset_minutes: i32,
    ) -> Option<Self> {
        if !(1..=12).contains(&month)
            || day == 0
            || day > days_in_month(year, month)
            || hour > 23
            || minute > 59
            || second > 60
            || nanosecond >= 1_000_000_000
            || !(-24 * 60..=24 * 60).contains(&offset_minutes)
        {
            return None;
        }
        Some(Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
            nanosecond,
            offset_minutes,
        })
    }

    /// Parse ISO-style dates accepted by Dentaku:
    /// `YYYY-MM-DD`, `YY-M-D`, optional `[ |T|]HH:MM:SS(.frac)`, optional zone.
    pub fn parse(input: &str) -> Option<Self> {
        let bytes = input.as_bytes();
        let mut pos = 0usize;
        let year = read_digits(bytes, &mut pos, 2, 4)?;
        if pos >= bytes.len() || bytes[pos] != b'-' {
            return None;
        }
        pos += 1;
        let month = read_range(bytes, &mut pos, 1, 2)?;
        if pos >= bytes.len() || bytes[pos] != b'-' {
            return None;
        }
        pos += 1;
        let day = read_range(bytes, &mut pos, 1, 2)?;
        if pos < bytes.len() && bytes[pos].is_ascii_digit() {
            return None;
        }
        let year = if (0..100).contains(&year) {
            2000 + year as i32
        } else {
            year as i32
        };
        let mut hour = 0u32;
        let mut minute = 0u32;
        let mut second = 0u32;
        let mut nanosecond = 0u32;
        if pos < bytes.len()
            && matches!(bytes[pos], b' ' | b'T' | b'|')
            && looks_like_time(&bytes[pos + 1..])
        {
            pos += 1;
            hour = read_range(bytes, &mut pos, 1, 2)?;
            if bytes.get(pos) != Some(&b':') {
                return None;
            }
            pos += 1;
            minute = read_range(bytes, &mut pos, 1, 2)?;
            if bytes.get(pos) != Some(&b':') {
                return None;
            }
            pos += 1;
            second = read_range(bytes, &mut pos, 1, 2)?;
            if bytes.get(pos) == Some(&b'.') {
                pos += 1;
                let start = pos;
                while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                    pos += 1;
                }
                let fraction = &input[start..pos];
                let mut scale = 100_000_000u32;
                for byte in fraction.bytes().take(9) {
                    nanosecond += u32::from(byte - b'0') * scale;
                    scale /= 10;
                }
            }
        }
        let mut offset_minutes = 0i32;
        let zone_start = if bytes.get(pos) == Some(&b' ') {
            pos + 1
        } else {
            pos
        };
        if bytes.get(zone_start) == Some(&b'Z') {
            pos = zone_start + 1;
        } else if matches!(bytes.get(zone_start), Some(b'+') | Some(b'-')) {
            let sign = if bytes[zone_start] == b'-' { -1 } else { 1 };
            let mut cursor = zone_start + 1;
            let hours = read_range(bytes, &mut cursor, 2, 2)?;
            if bytes.get(cursor) == Some(&b':') {
                cursor += 1;
            }
            let minutes = read_range(bytes, &mut cursor, 2, 2)?;
            if hours > 23 || minutes > 59 {
                return None;
            }
            offset_minutes = sign * (hours as i32 * 60 + minutes as i32);
            pos = cursor;
        }
        if pos != bytes.len() {
            return None;
        }
        Self::datetime(
            year,
            month,
            day,
            hour,
            minute,
            second,
            nanosecond,
            offset_minutes,
        )
    }

    /// Seconds since the Unix epoch, treating this value as UTC-adjusted.
    pub fn epoch_seconds(&self) -> f64 {
        let days = days_from_civil(self.year, self.month, self.day) as f64;
        let seconds = self.hour as f64 * 3600.0 + self.minute as f64 * 60.0 + self.second as f64
            - self.offset_minutes as f64 * 60.0
            + self.nanosecond as f64 / 1_000_000_000.0;
        days * 86_400.0 + seconds
    }

    pub fn add_days(&self, days: i64) -> Self {
        let total = days_from_civil(self.year, self.month, self.day) + days;
        let (year, month, day) = civil_from_days(total);
        Self {
            year,
            month,
            day,
            ..self.clone()
        }
    }

    pub fn add_seconds(&self, seconds: f64) -> Self {
        let days = (seconds / 86_400.0).trunc() as i64;
        let remainder = seconds - days as f64 * 86_400.0;
        let shifted = self.add_days(days);
        let base = shifted.hour as f64 * 3600.0
            + shifted.minute as f64 * 60.0
            + shifted.second as f64
            + shifted.nanosecond as f64 / 1e9
            + remainder;
        let day_shift = (base / 86_400.0).floor() as i64;
        let within = base - day_shift as f64 * 86_400.0;
        let date = if day_shift == 0 {
            shifted
        } else {
            shifted.add_days(day_shift)
        };
        let hour = (within / 3600.0).floor() as u32;
        let minute = ((within - hour as f64 * 3600.0) / 60.0).floor() as u32;
        let second = (within - hour as f64 * 3600.0 - minute as f64 * 60.0).floor() as u32;
        let nanosecond = ((within - second as f64) * 1e9)
            .round()
            .clamp(0.0, 999_999_999.0) as u32;
        Self {
            hour,
            minute,
            second,
            nanosecond,
            ..date
        }
    }

    /// Shift by calendar months, clamping the day like Ruby `Date#>>`.
    pub fn add_months(&self, months: i64) -> Self {
        let total = self.year as i64 * 12 + (self.month as i64 - 1) + months;
        let year = total.div_euclid(12) as i32;
        let month = (total.rem_euclid(12) + 1) as u32;
        let day = self.day.min(days_in_month(year, month));
        Self {
            year,
            month,
            day,
            ..self.clone()
        }
    }

    /// Difference in days (with fractional time) from `other` to `self`.
    pub fn diff_days(&self, other: &Self) -> f64 {
        (self.epoch_seconds() - other.epoch_seconds()) / 86_400.0
    }
}

impl fmt::Display for DateTimeValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )?;
        if self.nanosecond != 0 {
            write!(f, ".{:09}", self.nanosecond)?;
        }
        if self.offset_minutes == 0 {
            write!(f, "Z")
        } else {
            let sign = if self.offset_minutes < 0 { '-' } else { '+' };
            let abs = self.offset_minutes.unsigned_abs();
            write!(f, "{}{:02}:{:02}", sign, abs / 60, abs % 60)
        }
    }
}

fn read_digits(bytes: &[u8], pos: &mut usize, min: usize, max: usize) -> Option<u32> {
    let start = *pos;
    while *pos < bytes.len() && bytes[*pos].is_ascii_digit() && *pos - start < max {
        *pos += 1;
    }
    let count = *pos - start;
    if count < min {
        return None;
    }
    let text = std::str::from_utf8(&bytes[start..*pos]).ok()?;
    text.parse().ok()
}

fn read_range(bytes: &[u8], pos: &mut usize, min: usize, max: usize) -> Option<u32> {
    read_digits(bytes, pos, min, max)
}

fn looks_like_time(bytes: &[u8]) -> bool {
    let mut cursor = 0usize;
    let Some(_) = read_range(bytes, &mut cursor, 1, 2) else {
        return false;
    };
    if bytes.get(cursor) != Some(&b':') {
        return false;
    }
    cursor += 1;
    let Some(_) = read_range(bytes, &mut cursor, 1, 2) else {
        return false;
    };
    bytes.get(cursor) == Some(&b':')
}

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Days since 1970-01-01 (Howard Hinnant's civil calendar algorithm).
pub fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let year = i64::from(year) - i64::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month = i64::from(month);
    let day = i64::from(day);
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

pub fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    let year = year + i64::from(month <= 2);
    (year as i32, month as u32, day as u32)
}

/// A duration amount and calendar unit.
#[derive(Debug, Clone, PartialEq)]
pub struct DurationValue {
    pub amount: f64,
    pub unit: DurationUnit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurationUnit {
    Day,
    Month,
    Year,
}

impl DurationValue {
    pub fn new(amount: f64, unit_name: &str) -> Option<Self> {
        let unit = match unit_name.to_ascii_lowercase().as_str() {
            "day" | "days" => DurationUnit::Day,
            "month" | "months" => DurationUnit::Month,
            "year" | "years" => DurationUnit::Year,
            _ => return None,
        };
        Some(Self { amount, unit })
    }
}

/// Declared return type of a built-in or custom function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FunctionType {
    Numeric,
    Integer,
    Logical,
    String,
    Array,
    List,
    Duration,
    DateTime,
    Any,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StaticType {
    Unknown,
    Number,
    Integer,
    Logical,
    String,
    Array,
    List,
    Duration,
    DateTime,
}

impl From<FunctionType> for StaticType {
    fn from(value: FunctionType) -> Self {
        match value {
            FunctionType::Numeric => StaticType::Number,
            FunctionType::Integer => StaticType::Integer,
            FunctionType::Logical => StaticType::Logical,
            FunctionType::String => StaticType::String,
            FunctionType::Array => StaticType::Array,
            FunctionType::List => StaticType::List,
            FunctionType::Duration => StaticType::Duration,
            FunctionType::DateTime => StaticType::DateTime,
            FunctionType::Any => StaticType::Unknown,
        }
    }
}

/// A formula or evaluation error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DentakuError {
    Parse {
        position: usize,
        message: String,
    },
    Tokenizer {
        position: usize,
        message: String,
    },
    /// An exception outside Dentaku's own error hierarchy, as raised by
    /// calling `identifier` on a non-identifier duration unit in Ruby.
    NoMethod {
        receiver: String,
        method: String,
    },
    UnknownVariable(String),
    UnboundVariables(Vec<String>),
    UnknownFunction(String),
    Arity {
        name: String,
        expected: String,
        got: usize,
    },
    TypeError(String),
    DivisionByZero,
    CyclicDependency(Vec<String>),
}

impl fmt::Display for DentakuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DentakuError::Parse { position, message }
            | DentakuError::Tokenizer { position, message } => {
                write!(f, "parse error at {position}: {message}")
            }
            DentakuError::NoMethod { receiver, method } => {
                write!(
                    f,
                    "undefined method '{method}' for an instance of {receiver}"
                )
            }
            DentakuError::UnknownVariable(name) => write!(f, "unknown variable {name:?}"),
            DentakuError::UnboundVariables(names) => {
                write!(f, "no value provided for variables: {}", names.join(", "))
            }
            DentakuError::UnknownFunction(name) => write!(f, "unknown function {name:?}"),
            DentakuError::Arity {
                name,
                expected,
                got,
            } => write!(f, "function {name} expects {expected} arguments, got {got}"),
            DentakuError::TypeError(message) => write!(f, "type error: {message}"),
            DentakuError::DivisionByZero => write!(f, "division by zero"),
            DentakuError::CyclicDependency(names) => {
                write!(f, "cyclic dependency: {}", names.join(", "))
            }
        }
    }
}

impl std::error::Error for DentakuError {}

/// Parse or runtime errors with a stable class name for bridges.
impl DentakuError {
    pub fn class_name(&self) -> &'static str {
        match self {
            DentakuError::Parse { .. } => "Dentaku::ParseError",
            DentakuError::Tokenizer { .. } => "Dentaku::TokenizerError",
            DentakuError::NoMethod { .. } => "NoMethodError",
            DentakuError::UnknownVariable(_) | DentakuError::UnboundVariables(_) => {
                "Dentaku::UnboundVariableError"
            }
            DentakuError::UnknownFunction(_) => "Dentaku::ParseError",
            DentakuError::Arity { .. } | DentakuError::TypeError(_) => "Dentaku::ArgumentError",
            DentakuError::DivisionByZero => "Dentaku::ZeroDivisionError",
            DentakuError::CyclicDependency(_) => "TSort::Cyclic",
        }
    }

    /// Variables that were unbound, if this is an unbound-variable error.
    pub fn unbound_variables(&self) -> Vec<String> {
        match self {
            DentakuError::UnknownVariable(name) => vec![name.clone()],
            DentakuError::UnboundVariables(names) => names.clone(),
            _ => Vec::new(),
        }
    }
}

pub(crate) fn parse_error(position: usize, message: impl Into<String>) -> DentakuError {
    DentakuError::Parse {
        position,
        message: message.into(),
    }
}

pub(crate) fn tokenizer_error(position: usize, message: impl Into<String>) -> DentakuError {
    DentakuError::Tokenizer {
        position,
        message: message.into(),
    }
}

/// Lowercase per character, without Rust's context-sensitive final sigma.
pub(crate) fn lowercase_ruby(value: &str) -> String {
    value.chars().flat_map(char::to_lowercase).collect()
}

pub(crate) fn type_error(message: impl Into<String>) -> DentakuError {
    DentakuError::TypeError(message.into())
}

/// Parse a numeric literal or numeric string, matching Dentaku's accepted
/// grammar: optional sign, decimal/scientific, or hexadecimal.
pub(crate) fn parse_numeric_text(raw: &str) -> Option<f64> {
    let text = raw;
    if text.is_empty() || !text.is_ascii() {
        return None;
    }
    let (negative, body) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    if body.is_empty() {
        return None;
    }
    let value = if let Some(hex) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        if hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        u128::from_str_radix(hex, 16).ok()? as f64
    } else {
        let bytes = body.as_bytes();
        let mut pos = 0usize;
        let mut digits = 0usize;
        while pos < bytes.len() && bytes[pos].is_ascii_digit() {
            pos += 1;
            digits += 1;
        }
        if pos < bytes.len() && bytes[pos] == b'.' {
            pos += 1;
            while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                pos += 1;
                digits += 1;
            }
        }
        if digits == 0 {
            return None;
        }
        if pos < bytes.len() && matches!(bytes[pos], b'e' | b'E') {
            let exp_start = pos;
            pos += 1;
            if pos < bytes.len() && matches!(bytes[pos], b'+' | b'-') {
                pos += 1;
            }
            let exp_digits = pos;
            while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                pos += 1;
            }
            if pos == exp_digits {
                pos = exp_start;
            }
        }
        if pos != bytes.len() {
            return None;
        }
        body.parse::<f64>().ok()?
    };
    Some(if negative { -value } else { value })
}

/// Coerce a value to a number, including numeric strings.
pub(crate) fn ensure_numeric(value: &Value) -> Result<f64, DentakuError> {
    match value {
        Value::Number(number) => Ok(*number),
        Value::String(text) => parse_numeric_text(text)
            .ok_or_else(|| type_error(format!("'{text}' is not coercible to numeric"))),
        other => Err(type_error(format!(
            "{} is not coercible to numeric",
            value_type_name(other)
        ))),
    }
}

pub(crate) fn value_type_name(value: &Value) -> &'static str {
    match value {
        Value::Number(_) => "Number",
        Value::Bool(_) => "Boolean",
        Value::String(_) => "String",
        Value::Null => "Null",
        Value::Array(_) => "Array",
        Value::Object(_) => "Object",
        Value::DateTime(_) => "DateTime",
        Value::Duration(_) => "Duration",
        Value::Undefined => "Undefined",
    }
}

pub(crate) fn ensure_finite(value: f64, context: &str) -> Result<f64, DentakuError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(type_error(format!(
            "{context} result is not a finite number"
        )))
    }
}

pub(crate) fn value_eq(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a == b,
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::String(a), Value::String(b)) => a == b,
        (Value::Null, Value::Null) => true,
        (Value::DateTime(a), Value::DateTime(b)) => a == b,
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| value_eq(x, y))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter().all(|(key, value)| {
                    b.iter()
                        .find(|(other, _)| other == key)
                        .is_some_and(|(_, other)| value_eq(value, other))
                })
        }
        (Value::Duration(a), Value::Duration(b)) => a == b,
        _ => false,
    }
}
