//! Formula printing and humanization visitors.

use std::collections::HashMap;

use super::parser::{Ast, BinaryOp, Expr, UnaryOp};
use super::types::Value;

impl Ast {
    /// Render the AST back to a parseable formula.
    pub fn to_formula_string(&self) -> String {
        print_expr(&self.expr, 0, false, true)
    }

    /// Render a formula as English text, substituting identifiers when values
    /// are supplied.
    pub fn humanize(&self, values: &HashMap<String, Value>) -> String {
        humanize_expr(&self.expr, values)
    }
}

fn binary_precedence(op: BinaryOp) -> u8 {
    match op {
        BinaryOp::And
        | BinaryOp::Or
        | BinaryOp::Xor
        | BinaryOp::BitOr
        | BinaryOp::BitAnd
        | BinaryOp::ShiftLeft
        | BinaryOp::ShiftRight => 0,
        BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
            5
        }
        BinaryOp::Add | BinaryOp::Sub => 10,
        BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod => 20,
        BinaryOp::Pow => 30,
    }
}

fn unary_precedence(op: UnaryOp) -> u8 {
    match op {
        UnaryOp::Not => 3,
        UnaryOp::Percentage => 30,
        UnaryOp::Negate => 40,
    }
}

fn expr_precedence(expr: &Expr) -> Option<u8> {
    match expr {
        Expr::Binary { op, .. } => Some(binary_precedence(*op)),
        Expr::Unary { op, .. } => Some(unary_precedence(*op)),
        _ => None,
    }
}

fn print_expr(expr: &Expr, parent: u8, right_side: bool, bare: bool) -> String {
    let text = match expr {
        Expr::Literal(value) => match value {
            Value::Number(number) => print_number(*number),
            Value::Bool(flag) => flag.to_string(),
            Value::String(text) => format!("{text:?}"),
            Value::Null => "NULL".to_string(),
            Value::DateTime(datetime) => print_datetime_literal(datetime),
            Value::Duration(duration) => {
                format!("{} {:?}", print_number(duration.amount), duration.unit)
            }
            Value::Array(items) => format!(
                "{{{}}}",
                items
                    .iter()
                    .map(humanize_literal)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Value::Object(_) | Value::Undefined => "NULL".to_string(),
        },
        Expr::Identifier(name) => print_identifier(name),
        Expr::Array(items) => format!(
            "{{{}}}",
            items
                .iter()
                .map(|item| print_expr(item, 0, false, true))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Expr::Unary { op, expr } => match op {
            UnaryOp::Negate => {
                let inner = print_expr(expr, 40, true, false);
                if matches!(expr.as_ref(), Expr::Literal(Value::Number(_))) {
                    format!("-{inner}")
                } else {
                    format!("-({})", print_expr(expr, 0, false, true))
                }
            }
            UnaryOp::Not => {
                let needs_parens = match expr.as_ref() {
                    Expr::Unary {
                        op: UnaryOp::Not, ..
                    } => true,
                    Expr::Binary { op, .. } => binary_precedence(*op) < 3,
                    _ => false,
                };
                if needs_parens {
                    format!("not ({})", print_expr(expr, 0, false, true))
                } else {
                    format!("not {}", print_expr(expr, 3, true, false))
                }
            }
            UnaryOp::Percentage => {
                let inner = print_expr(expr, 30, false, false);
                match expr_precedence(expr) {
                    Some(precedence) if precedence < 30 => format!("({inner})%"),
                    _ => format!("{inner}%"),
                }
            }
        },
        Expr::Binary { op, left, right } => {
            let precedence = binary_precedence(*op);
            let left_text = match expr_precedence(left) {
                Some(child) if child < precedence => {
                    format!("({})", print_expr(left, 0, false, true))
                }
                _ => print_expr(left, precedence, false, true),
            };
            let right_parens = match expr_precedence(right) {
                Some(child) if child < precedence => true,
                Some(child) if child == precedence => !matches!(
                    op,
                    BinaryOp::And
                        | BinaryOp::Or
                        | BinaryOp::Xor
                        | BinaryOp::BitOr
                        | BinaryOp::BitAnd
                ),
                _ => false,
            };
            let right_text = if right_parens {
                format!("({})", print_expr(right, 0, false, true))
            } else {
                print_expr(right, precedence, true, true)
            };
            let operator = match op {
                BinaryOp::And => "and",
                BinaryOp::Or => "or",
                BinaryOp::Xor => "xor",
                other => other.symbol(),
            };
            format!("{left_text} {operator} {right_text}")
        }
        Expr::Function { name, args } => {
            let rendered: Vec<String> = args
                .iter()
                .map(|arg| print_expr(arg, 0, false, true))
                .collect();
            format!("{}({})", name.to_uppercase(), rendered.join(", "))
        }
        Expr::Access { target, index } => {
            let structure = match target.as_ref() {
                Expr::Identifier(_)
                | Expr::Array(_)
                | Expr::Access { .. }
                | Expr::Function { .. } => print_expr(target, 0, false, true),
                Expr::Member { .. } => print_expr(target, 0, false, true),
                _ => format!("({})", print_expr(target, 0, false, true)),
            };
            format!("{structure}[{}]", print_expr(index, 0, false, true))
        }
        Expr::Member { target, member } => {
            let structure = match target.as_ref() {
                Expr::Access { .. } | Expr::Function { .. } | Expr::Member { .. } => {
                    print_expr(target, 0, false, true)
                }
                _ => format!("({})", print_expr(target, 0, false, true)),
            };
            format!("{structure}.{member}")
        }
        Expr::Case {
            switch,
            branches,
            else_expr,
        } => {
            let mut out = format!("CASE {}", print_expr(switch, 0, false, true));
            for (when, then) in branches {
                out.push_str(&format!(
                    " WHEN {} THEN {}",
                    print_expr(when, 0, false, true),
                    print_expr(then, 0, false, true)
                ));
            }
            if let Some(otherwise) = else_expr {
                out.push_str(&format!(" ELSE {}", print_expr(otherwise, 0, false, true)));
            }
            out.push_str(" END");
            out
        }
    };

    let needs_parentheses = parent > 0
        && expr_precedence(expr)
            .is_some_and(|precedence| precedence < parent || (right_side && precedence == parent));
    if needs_parentheses && bare {
        format!("({text})")
    } else {
        text
    }
}

fn print_identifier(name: &str) -> String {
    let reserved = matches!(
        name.to_ascii_lowercase().as_str(),
        "true"
            | "false"
            | "null"
            | "and"
            | "or"
            | "xor"
            | "not"
            | "case"
            | "when"
            | "then"
            | "else"
            | "end"
    );
    let mut chars = name.chars();
    let valid_start = chars
        .next()
        .is_some_and(|ch| ch.is_alphabetic() || ch == '_');
    let valid_rest = chars.all(|ch| ch.is_alphanumeric() || ch == '_' || ch == '.');
    if valid_start && valid_rest && !reserved {
        name.to_string()
    } else {
        format!("`{name}`")
    }
}

fn print_datetime_literal(datetime: &super::types::DateTimeValue) -> String {
    let mut out = if datetime.hour == 0
        && datetime.minute == 0
        && datetime.second == 0
        && datetime.nanosecond == 0
    {
        format!(
            "{:04}-{:02}-{:02}",
            datetime.year, datetime.month, datetime.day
        )
    } else {
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            datetime.year,
            datetime.month,
            datetime.day,
            datetime.hour,
            datetime.minute,
            datetime.second
        )
    };
    if datetime.nanosecond != 0 {
        out.push_str(&format!(".{:09}", datetime.nanosecond));
    }
    if datetime.offset_minutes != 0 {
        let sign = if datetime.offset_minutes < 0 {
            '-'
        } else {
            '+'
        };
        let abs = datetime.offset_minutes.unsigned_abs();
        out.push_str(&format!(" {sign}{:02}:{:02}", abs / 60, abs % 60));
    }
    out
}

fn print_number(number: f64) -> String {
    if number.is_finite() && number.fract() == 0.0 && number.abs() < 1e15 {
        format!("{number:.0}")
    } else {
        format!("{number}")
    }
}

fn humanize_expr(expr: &Expr, values: &HashMap<String, Value>) -> String {
    match expr {
        Expr::Literal(value) => humanize_literal(value),
        Expr::Identifier(name) => {
            if let Some(value) = lookup_value(values, name) {
                humanize_value(value)
            } else {
                print_identifier(name)
            }
        }
        Expr::Array(items) => format!(
            "{{{}}}",
            items
                .iter()
                .map(|item| humanize_expr(item, values))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Expr::Unary { op, expr } => match op {
            UnaryOp::Negate => format!("negative {}", humanize_operand(expr, values, 0)),
            UnaryOp::Not => {
                let needs_parens = match expr.as_ref() {
                    Expr::Binary { op, .. } => binary_precedence(*op) < 3,
                    Expr::Unary {
                        op: UnaryOp::Not, ..
                    } => true,
                    _ => false,
                };
                if needs_parens {
                    format!("not ({})", humanize_expr(expr, values))
                } else {
                    format!("not {}", humanize_expr(expr, values))
                }
            }
            UnaryOp::Percentage => format!("{} percent", humanize_expr(expr, values)),
        },
        Expr::Binary { op, left, right } => {
            let phrase = match op {
                BinaryOp::Add => "plus",
                BinaryOp::Sub => "minus",
                BinaryOp::Mul => "times",
                BinaryOp::Div => "divided by",
                BinaryOp::Mod => "modulo",
                BinaryOp::Pow => "to the power of",
                BinaryOp::Eq => "equals",
                BinaryOp::Ne => "does not equal",
                BinaryOp::Lt => "is less than",
                BinaryOp::Le => "is less than or equal to",
                BinaryOp::Gt => "is greater than",
                BinaryOp::Ge => "is greater than or equal to",
                BinaryOp::And => "and",
                BinaryOp::Or => "or",
                BinaryOp::Xor => "exclusive-or",
                BinaryOp::BitAnd => "bitwise and",
                BinaryOp::BitOr => "bitwise or",
                BinaryOp::ShiftLeft => "shifted left by",
                BinaryOp::ShiftRight => "shifted right by",
            };
            let precedence = binary_precedence(*op);
            format!(
                "{} {phrase} {}",
                humanize_operand(left, values, precedence),
                humanize_operand(right, values, precedence + 1)
            )
        }
        Expr::Access { target, index } => {
            let structure = match target.as_ref() {
                Expr::Identifier(_) | Expr::Array(_) | Expr::Access { .. } => {
                    humanize_expr(target, values)
                }
                Expr::Member { .. } => humanize_expr(target, values),
                _ => format!("({})", humanize_expr(target, values)),
            };
            format!("{structure}[{}]", humanize_expr(index, values))
        }
        Expr::Member { target, member } => {
            let structure = match target.as_ref() {
                Expr::Access { .. } | Expr::Function { .. } | Expr::Member { .. } => {
                    humanize_expr(target, values)
                }
                _ => format!("({})", humanize_expr(target, values)),
            };
            format!("{structure}.{member}")
        }
        Expr::Case {
            switch,
            branches,
            else_expr,
        } => {
            let mut out = format!("{} case:", humanize_expr(switch, values));
            for (when, then) in branches {
                out.push_str(&format!(
                    " when {} then {}",
                    humanize_expr(when, values),
                    humanize_expr(then, values)
                ));
            }
            if let Some(otherwise) = else_expr {
                out.push_str(&format!("; otherwise {}", humanize_expr(otherwise, values)));
            }
            out
        }
        Expr::Function { name, args } => humanize_function(name, args, values),
    }
}

fn humanize_operand(expr: &Expr, values: &HashMap<String, Value>, parent: u8) -> String {
    let text = humanize_expr(expr, values);
    match expr {
        Expr::Binary { op, .. } if binary_precedence(*op) < parent => format!("({text})"),
        _ => text,
    }
}

fn humanize_literal(value: &Value) -> String {
    match value {
        Value::String(text) => format!("{text:?}"),
        Value::Null | Value::Undefined => "null".to_string(),
        other => humanize_value(other),
    }
}

fn humanize_value(value: &Value) -> String {
    match value {
        Value::String(text) => format!("{text:?}"),
        Value::Number(number) => print_number(*number),
        Value::Bool(flag) => flag.to_string(),
        Value::Null | Value::Undefined => "null".to_string(),
        Value::Array(items) => format!(
            "{{{}}}",
            items
                .iter()
                .map(humanize_value)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        other => other.to_display_string(),
    }
}

fn lookup_value<'a>(values: &'a HashMap<String, Value>, name: &str) -> Option<&'a Value> {
    if let Some(value) = values.get(name) {
        return Some(value);
    }
    values
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value)
}

fn humanize_function(name: &str, args: &[Expr], values: &HashMap<String, Value>) -> String {
    let arg = |index: usize| -> String {
        args.get(index)
            .map(|expr| humanize_expr(expr, values))
            .unwrap_or_default()
    };
    match name {
        "if" => format!("if {} then {} else {}", arg(0), arg(1), arg(2)),
        "and" | "or" | "xor" => {
            let conjunction = match name {
                "and" => "and",
                "or" => "or",
                _ => "exclusive-or",
            };
            args.iter()
                .map(|expr| humanize_expr(expr, values))
                .collect::<Vec<_>>()
                .join(&format!(" {conjunction} "))
        }
        "not" => format!("not {}", arg(0)),
        "switch" => {
            if args.is_empty() {
                return "switch".to_string();
            }
            let rest = &args[1..];
            let has_default = rest.len() % 2 == 1;
            let pair_len = if has_default {
                rest.len() - 1
            } else {
                rest.len()
            };
            let mut out = format!("{} switch:", arg(0));
            let mut index = 0;
            while index + 1 < pair_len {
                out.push_str(&format!(
                    " when {} use {};",
                    humanize_expr(&rest[index], values),
                    humanize_expr(&rest[index + 1], values)
                ));
                index += 2;
            }
            if has_default {
                out.push_str(&format!(
                    " otherwise {}",
                    humanize_expr(&rest[pair_len], values)
                ));
            } else if out.ends_with(';') {
                out.pop();
            }
            out
        }
        "min" | "max" | "sum" | "avg" | "count" => {
            let prefix = match name {
                "min" => "minimum of",
                "max" => "maximum of",
                "sum" => "sum of",
                "avg" => "average of",
                _ => "count of",
            };
            let joined = args
                .iter()
                .map(|expr| humanize_expr(expr, values))
                .collect::<Vec<_>>()
                .join(", ");
            format!("{prefix} {joined}")
        }
        "abs" => format!("absolute value of {}", arg(0)),
        "round" | "roundup" | "rounddown" => {
            let word = match name {
                "round" => "rounded to",
                "roundup" => "rounded up to",
                _ => "rounded down to",
            };
            let places = if args.len() > 1 {
                arg(1)
            } else {
                "0".to_string()
            };
            format!("{} {word} {places} decimal places", arg(0))
        }
        "intercept" => format!("linear intercept of {} and {}", arg(0), arg(1)),
        "left" => format!("first {} characters of {}", arg(1), arg(0)),
        "right" => format!("last {} characters of {}", arg(1), arg(0)),
        "mid" => format!(
            "{} characters of {} starting at position {}",
            arg(2),
            arg(0),
            arg(1)
        ),
        "len" => format!("length of {}", arg(0)),
        "find" => format!("position of {} in {}", arg(0), arg(1)),
        "substitute" => format!("{} with {} replaced by {}", arg(0), arg(1), arg(2)),
        "concat" => {
            let parts: Vec<String> = args
                .iter()
                .map(|expr| humanize_expr(expr, values))
                .collect();
            if parts.len() <= 1 {
                format!("{} joined", parts.join(""))
            } else {
                format!(
                    "{} and {} joined",
                    parts[..parts.len() - 1].join(", "),
                    parts[parts.len() - 1]
                )
            }
        }
        "contains" => format!("{} contains {}", arg(1), arg(0)),
        "map" => format!("for each {} in {}: {}", arg(1), arg(0), arg(2)),
        "filter" => format!("filter {} in {} where {}", arg(1), arg(0), arg(2)),
        "all" => format!("all {} in {} satisfy {}", arg(1), arg(0), arg(2)),
        "any" => format!("any {} in {} satisfy {}", arg(1), arg(0), arg(2)),
        "pluck" => {
            let mut out = format!("values of {} from {}", arg(1), arg(0));
            if args.len() == 3 {
                out.push_str(&format!(" (default: {})", arg(2)));
            }
            out
        }
        "reduce" => {
            if args.len() == 5 {
                format!(
                    "reduce {} with {} and {} starting at {}: {}",
                    arg(0),
                    arg(1),
                    arg(2),
                    arg(4),
                    arg(3)
                )
            } else {
                format!(
                    "reduce {} with {} and {}: {}",
                    arg(0),
                    arg(1),
                    arg(2),
                    arg(3)
                )
            }
        }
        "sin" => format!("sine of {}", arg(0)),
        "cos" => format!("cosine of {}", arg(0)),
        "tan" => format!("tangent of {}", arg(0)),
        "asin" => format!("arcsine of {}", arg(0)),
        "acos" => format!("arccosine of {}", arg(0)),
        "atan" => format!("arctangent of {}", arg(0)),
        "sinh" => format!("hyperbolic sine of {}", arg(0)),
        "cosh" => format!("hyperbolic cosine of {}", arg(0)),
        "tanh" => format!("hyperbolic tangent of {}", arg(0)),
        "asinh" => format!("inverse hyperbolic sine of {}", arg(0)),
        "acosh" => format!("inverse hyperbolic cosine of {}", arg(0)),
        "atanh" => format!("inverse hyperbolic tangent of {}", arg(0)),
        "sqrt" => format!("square root of {}", arg(0)),
        "cbrt" => format!("cube root of {}", arg(0)),
        "exp" => format!("exponential of {}", arg(0)),
        "log" => {
            if args.len() == 2 {
                format!("logarithm of {} in base {}", arg(0), arg(1))
            } else {
                format!("logarithm of {}", arg(0))
            }
        }
        "log2" => format!("base-2 logarithm of {}", arg(0)),
        "log10" => format!("base-10 logarithm of {}", arg(0)),
        "atan2" => format!("arctangent of {} and {}", arg(0), arg(1)),
        "hypot" => format!("hypotenuse of {} and {}", arg(0), arg(1)),
        "duration" => format!("duration of {} {}", arg(0), arg(1)),
        _ => {
            let rendered: Vec<String> = args
                .iter()
                .map(|expr| humanize_expr(expr, values))
                .collect();
            format!("{}({})", name.to_uppercase(), rendered.join(", "))
        }
    }
}
