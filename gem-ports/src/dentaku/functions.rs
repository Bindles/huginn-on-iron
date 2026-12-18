//! Built-in function metadata and numerical helpers.

use std::sync::Arc;

use super::types::{type_error, DentakuError, FunctionType, Value};

pub type FunctionCallback = Arc<dyn Fn(&[Value]) -> Result<Value, DentakuError> + Send + Sync>;

#[derive(Clone)]
pub struct CustomFunction {
    pub return_type: FunctionType,
    pub min_args: usize,
    pub max_args: Option<usize>,
    pub volatile: bool,
    pub callback: FunctionCallback,
}

impl std::fmt::Debug for CustomFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CustomFunction")
            .field("return_type", &self.return_type)
            .field("min_args", &self.min_args)
            .field("max_args", &self.max_args)
            .field("volatile", &self.volatile)
            .finish()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BuiltinInfo {
    pub return_type: FunctionType,
    pub min_args: usize,
    pub max_args: Option<usize>,
}

/// Metadata for every built-in function. Names are lowercase.
pub fn builtin_info(name: &str) -> Option<BuiltinInfo> {
    let (return_type, min_args, max_args) = match name {
        "abs" | "floor" | "ceil" | "trunc" => (FunctionType::Numeric, 1, Some(1)),
        "round" | "roundup" | "rounddown" => (FunctionType::Numeric, 1, Some(2)),
        "sum" | "mul" | "avg" => (FunctionType::Numeric, 1, None),
        "min" | "max" => (FunctionType::Numeric, 0, None),
        "intercept" => (FunctionType::List, 2, Some(2)),
        "count" => (FunctionType::Numeric, 0, None),
        "all" | "any" => (FunctionType::Logical, 3, Some(3)),
        "and" | "or" | "xor" => (FunctionType::Logical, 1, None),
        "not" => (FunctionType::Logical, 1, Some(1)),
        "if" => (FunctionType::Any, 3, Some(3)),
        "switch" => (FunctionType::Any, 1, None),
        "filter" => (FunctionType::Array, 3, Some(3)),
        "map" => (FunctionType::Array, 3, Some(3)),
        "pluck" => (FunctionType::Array, 2, Some(3)),
        "reduce" => (FunctionType::Any, 4, Some(5)),
        "concat" => (FunctionType::String, 1, None),
        "left" | "right" => (FunctionType::String, 2, Some(2)),
        "mid" | "substitute" => (FunctionType::String, 3, Some(3)),
        "len" => (FunctionType::Numeric, 1, Some(1)),
        "find" => (FunctionType::Numeric, 2, Some(2)),
        "contains" => (FunctionType::Logical, 2, Some(2)),
        "duration" => (FunctionType::Duration, 2, Some(2)),
        "acos" | "acosh" | "asin" | "asinh" | "atan" | "atanh" | "cbrt" | "cos" | "cosh"
        | "erf" | "erfc" | "exp" | "expm1" | "gamma" | "log2" | "log10" | "log1p" | "sin"
        | "sinh" | "sqrt" | "tan" | "tanh" => (FunctionType::Numeric, 1, Some(1)),
        "atan2" | "hypot" | "ldexp" => (FunctionType::Numeric, 2, Some(2)),
        "log" => (FunctionType::Numeric, 1, Some(2)),
        "frexp" | "lgamma" => (FunctionType::Array, 1, Some(1)),
        _ => return None,
    };
    Some(BuiltinInfo {
        return_type,
        min_args,
        max_args,
    })
}

/// Round in base 10 using the shortest decimal representation, matching Ruby's
/// `Float#round`/`BigDecimal#round`, `ceil` and `floor` for directed rounding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundMode {
    Nearest,
    Ceil,
    Floor,
}

pub fn decimal_round(value: f64, places: i32, mode: RoundMode) -> Result<f64, DentakuError> {
    if !value.is_finite() {
        return Err(type_error("round requires a finite number"));
    }
    if places > 308 {
        return Err(type_error("round precision is too large"));
    }
    if places < -308 {
        return match mode {
            RoundMode::Nearest => Ok(0.0),
            RoundMode::Ceil if value <= 0.0 => Ok(0.0),
            RoundMode::Floor if value >= 0.0 => Ok(0.0),
            RoundMode::Ceil | RoundMode::Floor => {
                Err(type_error("rounded result has too many digits"))
            }
        };
    }
    if value == 0.0 {
        return Ok(0.0);
    }
    let negative = value.is_sign_negative();
    let magnitude = value.abs();
    let plain = plain_decimal(magnitude);
    let (int_part, frac_part) = match plain.split_once('.') {
        Some((int_part, frac_part)) => (int_part.to_string(), frac_part.to_string()),
        None => (plain, String::new()),
    };
    let digits = format!("{int_part}{frac_part}");
    let decimal_pos = int_part.len() as i64;

    let result = if places >= 0 {
        let keep = decimal_pos + i64::from(places);
        if keep >= digits.len() as i64 {
            return Ok(value);
        }
        let keep = keep.max(0) as usize;
        let discarded = &digits[keep..];
        let increment = should_increment(discarded, negative, mode, digits[..keep].to_string());
        let mut kept: Vec<u8> = digits[..keep].bytes().collect();
        if increment {
            increment_digits(&mut kept);
        }
        let kept_text = String::from_utf8(kept).expect("ascii digits");
        let target_len = keep;
        reconstruct_decimal(&kept_text, target_len, places.max(0) as usize)
    } else {
        let cut = (-places) as usize;
        let int_len = int_part.len();
        if cut > int_len {
            let discarded = &digits;
            let any = discarded.bytes().any(|b| b != b'0');
            if !any {
                return Ok(value);
            }
            let increment = should_increment(discarded, negative, mode, String::new());
            if !increment {
                0.0
            } else {
                // 10^cut, which only fits when cut <= 308.
                let power = format!("1{}", "0".repeat(cut));
                power
                    .parse::<f64>()
                    .map_err(|_| type_error("rounded result has too many digits"))?
            }
        } else {
            let keep = int_len - cut;
            let discarded = &digits[keep..];
            let increment = should_increment(discarded, negative, mode, digits[..keep].to_string());
            let mut kept: Vec<u8> = digits[..keep].bytes().collect();
            if increment {
                increment_digits(&mut kept);
            }
            let kept_text = String::from_utf8(kept).expect("ascii digits");
            let scaled = format!("{}{}", kept_text, "0".repeat(cut));
            reconstruct_decimal(&scaled, scaled.len(), 0)
        }
    };
    if !result.is_finite() {
        return Err(type_error("round result is not finite"));
    }
    Ok(if negative { -result } else { result })
}

fn plain_decimal(magnitude: f64) -> String {
    let text = format!("{magnitude}");
    if !text.contains(['e', 'E']) {
        return text;
    }
    // Rust's shortest representation may use scientific notation for large or
    // small values; expand it to plain decimal digits.
    let (mantissa, exponent) = match text.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, exponent.parse::<i32>().unwrap_or(0)),
        None => return text,
    };
    let (int_part, frac_part) = match mantissa.split_once('.') {
        Some((int_part, frac_part)) => (int_part, frac_part),
        None => (mantissa, ""),
    };
    let mut digits = format!("{int_part}{frac_part}");
    let decimal_pos = int_part.len() as i32 + exponent;
    if decimal_pos <= 0 {
        let zeros = "0".repeat((-decimal_pos) as usize);
        format!("0.{zeros}{digits}")
    } else if decimal_pos as usize >= digits.len() {
        let zeros = "0".repeat(decimal_pos as usize - digits.len());
        format!("{digits}{zeros}")
    } else {
        let split = decimal_pos as usize;
        let tail = digits.split_off(split);
        format!("{digits}.{tail}")
    }
}

fn reconstruct_decimal(digits: &str, _scale: usize, places: usize) -> f64 {
    let digits = digits.trim_start_matches('0');
    if digits.is_empty() {
        return 0.0;
    }
    if places == 0 {
        return digits.parse::<f64>().unwrap_or(f64::INFINITY);
    }
    let mut padded = digits.to_string();
    if padded.len() <= places {
        padded = format!("0.{}{padded}", "0".repeat(places - padded.len()));
    } else {
        let split = padded.len() - places;
        padded.insert(split, '.');
    }
    padded.parse::<f64>().unwrap_or(f64::INFINITY)
}

fn should_increment(discarded: &str, negative: bool, mode: RoundMode, _kept: String) -> bool {
    let non_zero = discarded.bytes().any(|b| b != b'0');
    if !non_zero {
        return false;
    }
    match mode {
        RoundMode::Ceil => !negative,
        RoundMode::Floor => negative,
        RoundMode::Nearest => {
            let first = discarded.bytes().next().unwrap_or(b'0');
            if first > b'5' {
                true
            } else if first < b'5' {
                false
            } else {
                // Half away from zero: exactly 5 rounds away from zero.
                true
            }
        }
    }
}

fn increment_digits(digits: &mut Vec<u8>) {
    let mut index = digits.len();
    loop {
        if index == 0 {
            digits.insert(0, b'1');
            return;
        }
        index -= 1;
        if digits[index] == b'9' {
            digits[index] = b'0';
        } else {
            digits[index] += 1;
            return;
        }
    }
}

pub fn factorial_gamma(x: f64) -> f64 {
    if x.fract() == 0.0 && (1.0..=22.0).contains(&x) {
        let mut result = 1.0f64;
        let mut value = 2.0;
        while value < x {
            result *= value;
            value += 1.0;
        }
        return result;
    }
    // Lanczos approximation (g = 7, n = 9).
    const COEFFICIENTS: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        std::f64::consts::PI / ((std::f64::consts::PI * x).sin() * factorial_gamma(1.0 - x))
    } else {
        let z = x - 1.0;
        let mut a = COEFFICIENTS[0];
        for (i, coefficient) in COEFFICIENTS.iter().enumerate().skip(1) {
            a += coefficient / (z + i as f64);
        }
        let t = z + 7.5;
        (2.0 * std::f64::consts::PI).sqrt() * t.powf(z + 0.5) * (-t).exp() * a
    }
}

pub fn log_gamma(x: f64) -> f64 {
    if (x - 1.0).abs() < 1e-12 || (x - 2.0).abs() < 1e-12 {
        0.0
    } else if x > 0.0 {
        factorial_gamma(x).abs().ln()
    } else {
        (std::f64::consts::PI / (std::f64::consts::PI * x).sin().abs()).ln() - log_gamma(1.0 - x)
    }
}

pub fn erf_approx(x: f64) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();
    if x == 0.0 {
        return 0.0;
    }
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let y = 1.0
        - (((((1.061_405_429 * t - 1.453_152_027) * t + 1.421_413_741) * t - 0.284_496_736) * t
            + 0.254_829_592)
            * t)
            * (-x * x).exp();
    sign * y
}

pub fn erfc_approx(x: f64) -> f64 {
    if x.abs() > 6.0 {
        return if x > 0.0 { 0.0 } else { 2.0 };
    }
    1.0 - erf_approx(x)
}

pub(crate) fn error_arity(name: &str, expected: &str, got: usize) -> DentakuError {
    DentakuError::Arity {
        name: name.to_string(),
        expected: expected.to_string(),
        got,
    }
}
