//! Built-in function evaluation.

use super::eval::{logical_value, EvalContext};
use super::functions::{
    decimal_round, erf_approx, erfc_approx, factorial_gamma, log_gamma, RoundMode,
};
use super::lexer::TokenKind;
use super::parser::Expr;
use super::types::{
    ensure_finite, ensure_numeric, type_error, value_eq, DentakuError, DurationValue, Value,
};

pub(crate) fn eval_builtin(
    ctx: &mut EvalContext<'_>,
    name: &str,
    args: &[Expr],
) -> Result<Value, DentakuError> {
    match name {
        "if" => eval_if(ctx, args),
        "and" => eval_and_or(ctx, args, true),
        "or" => eval_and_or(ctx, args, false),
        "xor" => eval_xor(ctx, args),
        "not" => {
            let value = ctx.eval_expr(&args[0])?;
            Ok(Value::Bool(!value.is_truthy()))
        }
        "switch" => eval_switch(ctx, args),
        "duration" => eval_duration(ctx, args),
        "all" | "any" | "filter" | "map" => eval_collection(ctx, name, args),
        "reduce" => eval_reduce(ctx, args),
        "pluck" => eval_pluck(ctx, args),
        _ => eval_eager(ctx, name, args),
    }
}

fn eval_if(ctx: &mut EvalContext<'_>, args: &[Expr]) -> Result<Value, DentakuError> {
    let predicate = ctx.eval_expr(&args[0])?;
    if predicate.is_truthy() {
        ctx.eval_expr(&args[1])
    } else {
        ctx.eval_expr(&args[2])
    }
}

fn eval_and_or(
    ctx: &mut EvalContext<'_>,
    args: &[Expr],
    is_and: bool,
) -> Result<Value, DentakuError> {
    let mut values = Vec::with_capacity(args.len());
    for arg in args {
        values.push(ctx.eval_expr(arg)?);
    }
    for value in &values {
        let flag = logical_value(value)?;
        if is_and && !flag {
            return Ok(Value::Bool(false));
        }
        if !is_and && flag {
            return Ok(Value::Bool(true));
        }
    }
    Ok(Value::Bool(is_and))
}

fn eval_xor(ctx: &mut EvalContext<'_>, args: &[Expr]) -> Result<Value, DentakuError> {
    let mut count = 0usize;
    for arg in args {
        let value = ctx.eval_expr(arg)?;
        if logical_value(&value)? {
            count += 1;
        }
    }
    Ok(Value::Bool(count % 2 == 1))
}

fn eval_switch(ctx: &mut EvalContext<'_>, args: &[Expr]) -> Result<Value, DentakuError> {
    let mut values = Vec::with_capacity(args.len());
    for arg in args {
        values.push(ctx.eval_expr(arg)?);
    }
    let switched = values.remove(0);
    let default = if values.len() % 2 == 1 {
        values.pop()
    } else {
        None
    };
    let mut index = 0usize;
    while index + 1 < values.len() {
        if value_eq(&values[index], &switched) {
            return Ok(values[index + 1].clone());
        }
        index += 2;
    }
    Ok(default.unwrap_or(Value::Null))
}

fn eval_duration(ctx: &mut EvalContext<'_>, args: &[Expr]) -> Result<Value, DentakuError> {
    let amount = ctx.eval_expr(&args[0])?;
    let amount = ensure_numeric(&amount)?;
    let unit_name = match &args[1] {
        Expr::Identifier(name) => name.clone(),
        _ => {
            return Err(type_error(
                "DURATION() requires second argument to be an identifier",
            ))
        }
    };
    let duration = DurationValue::new(amount, &unit_name)
        .ok_or_else(|| type_error(format!("'{unit_name}' is not a valid duration unit")))?;
    ensure_finite(amount, "duration")?;
    Ok(Value::Duration(duration))
}

fn collection_items(value: Value) -> Vec<Value> {
    match value {
        Value::Array(items) => items,
        Value::Null | Value::Undefined => Vec::new(),
        other => vec![other],
    }
}

fn identifier_name(expr: &Expr, function: &str) -> Result<String, DentakuError> {
    match expr {
        Expr::Identifier(name) => Ok(name.clone()),
        _ => Err(type_error(format!(
            "{function}() requires an identifier argument"
        ))),
    }
}

fn eval_collection(
    ctx: &mut EvalContext<'_>,
    name: &str,
    args: &[Expr],
) -> Result<Value, DentakuError> {
    let collection = collection_items(ctx.eval_expr(&args[0])?);
    let loop_name = identifier_name(&args[1], name)?;
    let body = &args[2];
    match name {
        "all" => {
            for item in collection {
                ctx.push_local(loop_name.clone(), item);
                let result = ctx.eval_expr(body);
                ctx.pop_local();
                let value = match result {
                    Ok(value) => value,
                    Err(_error) if !ctx.strict => continue,
                    Err(error) => return Err(error),
                };
                if !value.is_truthy() {
                    return Ok(Value::Bool(false));
                }
            }
            Ok(Value::Bool(true))
        }
        "any" => {
            for item in collection {
                ctx.push_local(loop_name.clone(), item);
                let result = ctx.eval_expr(body);
                ctx.pop_local();
                let value = match result {
                    Ok(value) => value,
                    Err(_error) if !ctx.strict => continue,
                    Err(error) => return Err(error),
                };
                if value.is_truthy() {
                    return Ok(Value::Bool(true));
                }
            }
            Ok(Value::Bool(false))
        }
        "filter" => {
            let mut kept = Vec::new();
            for item in collection {
                ctx.push_local(loop_name.clone(), item.clone());
                let result = ctx.eval_expr(body);
                ctx.pop_local();
                let value = result?;
                if value.is_truthy() {
                    kept.push(item);
                }
            }
            Ok(Value::Array(kept))
        }
        "map" => {
            let mut mapped = Vec::with_capacity(collection.len());
            for item in collection {
                ctx.push_local(loop_name.clone(), item);
                let result = ctx.eval_expr(body);
                ctx.pop_local();
                match result {
                    Ok(value) => mapped.push(value),
                    Err(_error) if !ctx.strict => mapped.push(Value::Null),
                    Err(error) => return Err(error),
                }
            }
            Ok(Value::Array(mapped))
        }
        _ => unreachable!(),
    }
}

fn eval_reduce(ctx: &mut EvalContext<'_>, args: &[Expr]) -> Result<Value, DentakuError> {
    let collection = collection_items(ctx.eval_expr(&args[0])?);
    let memo_name = identifier_name(&args[1], "reduce")?;
    let item_name = identifier_name(&args[2], "reduce")?;
    let body = &args[3];
    let initial = if args.len() == 5 {
        Some(ctx.eval_expr(&args[4])?)
    } else {
        None
    };
    let (mut memo, items): (Value, Vec<Value>) = match initial {
        Some(value) => (value, collection),
        None => {
            if collection.is_empty() {
                return Ok(Value::Null);
            }
            (Value::Null, collection)
        }
    };
    for item in items {
        ctx.push_local(memo_name.clone(), memo);
        ctx.push_local(item_name.clone(), item);
        let result = ctx.eval_expr(body);
        ctx.pop_local();
        ctx.pop_local();
        memo = result?;
    }
    Ok(memo)
}

fn eval_pluck(ctx: &mut EvalContext<'_>, args: &[Expr]) -> Result<Value, DentakuError> {
    let collection = collection_items(ctx.eval_expr(&args[0])?);
    let key = identifier_name(&args[1], "pluck")?;
    let mut values = Vec::with_capacity(collection.len());
    for item in collection {
        let Value::Object(entries) = &item else {
            return Err(type_error(
                "PLUCK() requires first argument to be an array of hashes",
            ));
        };
        let found = entries
            .iter()
            .find(|(name, _)| name == &key)
            .or_else(|| {
                if ctx.calculator.options.case_sensitive {
                    None
                } else {
                    entries
                        .iter()
                        .find(|(name, _)| name.eq_ignore_ascii_case(&key))
                }
            })
            .map(|(_, value)| value.clone());
        if let Some(value) = found {
            values.push(value);
        } else if args.len() == 3 {
            values.push(ctx.eval_expr(&args[2])?);
        } else {
            values.push(Value::Null);
        }
    }
    Ok(Value::Array(values))
}

fn eval_eager(ctx: &mut EvalContext<'_>, name: &str, args: &[Expr]) -> Result<Value, DentakuError> {
    let mut values = Vec::with_capacity(args.len());
    for arg in args {
        values.push(ctx.eval_expr(arg)?);
    }
    match name {
        "abs" => Ok(Value::Number(ensure_numeric(&values[0])?.abs())),
        "floor" => Ok(Value::Number(ensure_numeric(&values[0])?.floor())),
        "ceil" => Ok(Value::Number(ensure_numeric(&values[0])?.ceil())),
        "trunc" => Ok(Value::Number(ensure_numeric(&values[0])?.trunc())),
        "sum" | "avg" | "mul" | "min" | "max" => {
            let flattened = flatten_values(&values);
            if flattened.is_empty() {
                return Ok(Value::Null);
            }
            let mut numbers = Vec::with_capacity(flattened.len());
            for value in &flattened {
                numbers.push(ensure_numeric(value)?);
            }
            let result = match name {
                "sum" => sum_numbers(&numbers),
                "avg" => sum_numbers(&numbers) / numbers.len() as f64,
                "mul" => numbers.iter().copied().product(),
                "min" => numbers.iter().copied().fold(f64::INFINITY, f64::min),
                "max" => numbers.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                _ => unreachable!(),
            };
            ensure_finite(result, name).map(Value::Number)
        }
        "count" => {
            if values.len() == 1 {
                let count = match &values[0] {
                    Value::Array(items) => items.len(),
                    Value::String(text) => text.chars().count(),
                    Value::Object(entries) => entries.len(),
                    _ => 1,
                };
                Ok(Value::Number(count as f64))
            } else {
                Ok(Value::Number(values.len() as f64))
            }
        }
        "round" | "roundup" | "rounddown" => {
            let number = ensure_numeric(&values[0])?;
            let places = if values.len() == 2 && !matches!(values[1], Value::Null) {
                let raw = ensure_numeric(&values[1])?;
                if raw > i32::MAX as f64 || raw < i32::MIN as f64 {
                    return Err(type_error("round precision is out of range"));
                }
                raw.trunc() as i32
            } else {
                0
            };
            let mode = match name {
                "round" => RoundMode::Nearest,
                "roundup" => RoundMode::Ceil,
                "rounddown" => RoundMode::Floor,
                _ => unreachable!(),
            };
            decimal_round(number, places, mode).map(Value::Number)
        }
        "intercept" => eval_intercept(&values),
        "concat" => Ok(Value::String(
            values.iter().map(Value::to_display_string).collect(),
        )),
        "left" => {
            let text = values[0].to_display_string();
            let length = non_negative_count(&values[1], "LEFT")?;
            Ok(Value::String(text.chars().take(length).collect()))
        }
        "right" => {
            let text = values[0].to_display_string();
            let length = non_negative_count(&values[1], "RIGHT")?;
            let chars: Vec<char> = text.chars().collect();
            let start = chars.len().saturating_sub(length);
            Ok(Value::String(chars[start..].iter().collect()))
        }
        "mid" => {
            let text = values[0].to_display_string();
            let offset = ensure_numeric(&values[1])?.trunc() as i64;
            if offset < 1 {
                return Err(type_error("MID() requires offset to be positive"));
            }
            let length = non_negative_count(&values[2], "MID")?;
            let chars: Vec<char> = text.chars().collect();
            let start = (offset - 1) as usize;
            let result = if start >= chars.len() {
                String::new()
            } else {
                chars[start..(start + length).min(chars.len())]
                    .iter()
                    .collect()
            };
            Ok(Value::String(result))
        }
        "len" => Ok(Value::Number(
            values[0].to_display_string().chars().count() as f64
        )),
        "find" => {
            let needle = values[0].to_display_string();
            let haystack = values[1].to_display_string();
            if needle.is_empty() {
                return Ok(Value::Number(1.0));
            }
            match haystack.find(&needle) {
                Some(byte_index) => {
                    let position = haystack[..byte_index].chars().count() + 1;
                    Ok(Value::Number(position as f64))
                }
                None => Ok(Value::Null),
            }
        }
        "substitute" => {
            let original = values[0].to_display_string();
            let search = values[1].to_display_string();
            let replacement = values[2].to_display_string();
            if search.is_empty() {
                return Ok(Value::String(original));
            }
            Ok(Value::String(original.replacen(&search, &replacement, 1)))
        }
        "contains" => {
            let needle = values[0].to_display_string();
            let haystack = values[1].to_display_string();
            Ok(Value::Bool(haystack.contains(&needle)))
        }
        _ if super::functions::builtin_info(name).is_some() => eval_math(name, &values),
        _ => Err(DentakuError::UnknownFunction(name.to_string())),
    }
}

fn flatten_values(values: &[Value]) -> Vec<Value> {
    let mut out = Vec::new();
    fn visit(value: &Value, out: &mut Vec<Value>) {
        if let Value::Array(items) = value {
            for item in items {
                visit(item, out);
            }
        } else {
            out.push(value.clone());
        }
    }
    for value in values {
        visit(value, &mut out);
    }
    out
}

fn sum_numbers(numbers: &[f64]) -> f64 {
    numbers.iter().sum()
}

fn non_negative_count(value: &Value, function: &str) -> Result<usize, DentakuError> {
    let raw = ensure_numeric(value)?.trunc();
    if raw < 0.0 {
        return Err(type_error(format!(
            "{function}() requires length to be positive"
        )));
    }
    if raw > usize::MAX as f64 {
        return Err(type_error("length is too large"));
    }
    Ok(raw as usize)
}

fn eval_intercept(values: &[Value]) -> Result<Value, DentakuError> {
    let (Value::Array(x_values), Value::Array(y_values)) = (&values[0], &values[1]) else {
        return Err(type_error("INTERCEPT() requires arrays of equal length"));
    };
    if x_values.len() != y_values.len() || x_values.is_empty() {
        return Err(type_error("INTERCEPT() requires arrays of equal length"));
    }
    let x_values: Vec<f64> = x_values
        .iter()
        .map(ensure_numeric)
        .collect::<Result<_, _>>()?;
    let y_values: Vec<f64> = y_values
        .iter()
        .map(ensure_numeric)
        .collect::<Result<_, _>>()?;
    let n = x_values.len() as f64;
    let x_avg = x_values.iter().sum::<f64>() / n;
    let y_avg = y_values.iter().sum::<f64>() / n;
    let xy_sum: f64 = x_values
        .iter()
        .zip(&y_values)
        .map(|(x, y)| (x_avg - x) * (y_avg - y))
        .sum();
    let x_square_sum: f64 = x_values.iter().map(|x| (x_avg - x).powi(2)).sum();
    if x_square_sum == 0.0 {
        return Err(type_error("INTERCEPT() requires varying x values"));
    }
    let slope = xy_sum / x_square_sum;
    let intercept = x_values
        .iter()
        .zip(&y_values)
        .map(|(x, y)| y - slope * x)
        .sum::<f64>()
        / n;
    ensure_finite(intercept, "intercept").map(Value::Number)
}

fn eval_math(name: &str, values: &[Value]) -> Result<Value, DentakuError> {
    let flattened = flatten_values(values);
    let mut numbers = Vec::with_capacity(flattened.len());
    for value in &flattened {
        numbers.push(ensure_numeric(value)?);
    }
    let fail = |_message: &str| type_error(format!("Math domain error in {name}"));
    let unary = |function: fn(f64) -> f64| -> Result<Value, DentakuError> {
        let result = function(numbers[0]);
        if result.is_finite() {
            Ok(Value::Number(result))
        } else {
            Err(type_error(format!("Math domain error in {name}")))
        }
    };
    match name {
        "acos" => unary(f64::acos),
        "acosh" => unary(f64::acosh),
        "asin" => unary(f64::asin),
        "asinh" => unary(f64::asinh),
        "atan" => unary(f64::atan),
        "atanh" => unary(f64::atanh),
        "cbrt" => unary(f64::cbrt),
        "cos" => unary(f64::cos),
        "cosh" => unary(f64::cosh),
        "erf" => unary(erf_approx),
        "erfc" => unary(erfc_approx),
        "exp" => unary(f64::exp),
        "expm1" => unary(f64::exp_m1),
        "gamma" => unary(factorial_gamma),
        "log2" => unary(f64::log2),
        "log10" => unary(f64::log10),
        "log1p" => unary(f64::ln_1p),
        "sin" => unary(f64::sin),
        "sinh" => unary(f64::sinh),
        "sqrt" => unary(f64::sqrt),
        "tan" => unary(f64::tan),
        "tanh" => unary(f64::tanh),
        "atan2" => {
            let result = numbers[0].atan2(numbers[1]);
            if result.is_finite() {
                Ok(Value::Number(result))
            } else {
                Err(fail("atan2"))
            }
        }
        "hypot" => {
            let result = numbers[0].hypot(numbers[1]);
            if result.is_finite() {
                Ok(Value::Number(result))
            } else {
                Err(fail("hypot"))
            }
        }
        "ldexp" => {
            let exponent = numbers[1];
            if exponent.fract() != 0.0 || !(-1024.0..=1024.0).contains(&exponent) {
                return Err(fail("ldexp"));
            }
            let result = numbers[0] * 2f64.powi(exponent as i32);
            if result.is_finite() {
                Ok(Value::Number(result))
            } else {
                Err(fail("ldexp"))
            }
        }
        "log" => {
            let result = if numbers.len() == 2 {
                let base = numbers[1];
                if numbers[0] <= 0.0 || base <= 0.0 || base == 1.0 {
                    return Err(fail("log"));
                }
                numbers[0].ln() / base.ln()
            } else {
                numbers[0].ln()
            };
            if result.is_finite() {
                Ok(Value::Number(result))
            } else {
                Err(fail("log"))
            }
        }
        "frexp" => {
            let value = numbers[0];
            if value == 0.0 {
                return Ok(Value::Array(vec![Value::Number(0.0), Value::Number(0.0)]));
            }
            if !value.is_finite() {
                return Err(fail("frexp"));
            }
            let exponent = value.abs().log2().floor() as i32 + 1;
            let fraction = value / 2f64.powi(exponent);
            Ok(Value::Array(vec![
                Value::Number(fraction),
                Value::Number(f64::from(exponent)),
            ]))
        }
        "lgamma" => {
            let value = numbers[0];
            if value <= 0.0 && value.fract() == 0.0 {
                return Err(fail("lgamma"));
            }
            let gamma = factorial_gamma(value);
            if !gamma.is_finite() || gamma == 0.0 {
                return Err(fail("lgamma"));
            }
            let sign = if gamma < 0.0 { -1.0 } else { 1.0 };
            Ok(Value::Array(vec![
                Value::Number(log_gamma(value)),
                Value::Number(sign),
            ]))
        }
        _ => Err(DentakuError::UnknownFunction(name.to_string())),
    }
}

#[allow(dead_code)]
fn token_duration_name(kind: &TokenKind) -> Option<String> {
    match kind {
        TokenKind::Identifier(name) => Some(name.clone()),
        _ => None,
    }
}
