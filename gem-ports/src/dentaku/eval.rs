//! AST evaluation core.

use std::collections::HashMap;

use super::calculator::Calculator;
use super::functions::builtin_info;
use super::parser::{Ast, BinaryOp, Expr, UnaryOp};
use super::types::{
    ensure_numeric, lowercase_ruby, type_error, value_eq, value_type_name, DentakuError, Value,
};

pub(crate) struct EvalContext<'a> {
    pub calculator: &'a Calculator,
    pub values: HashMap<String, Value>,
    pub locals: Vec<(String, Value)>,
    pub strict: bool,
    pub resolving: Vec<String>,
}

impl<'a> EvalContext<'a> {
    pub fn new(calculator: &'a Calculator, data: &HashMap<String, Value>, strict: bool) -> Self {
        let case_sensitive = calculator.options.case_sensitive;
        let mut values = calculator.memory.clone();
        let mut data_values: HashMap<String, Value> = HashMap::new();
        for (key, value) in data {
            let canonical = standardize(key, case_sensitive);
            if case_sensitive || key == &canonical {
                data_values.insert(canonical, value.clone());
            }
        }
        for (key, value) in data {
            let canonical = standardize(key, case_sensitive);
            data_values
                .entry(canonical)
                .or_insert_with(|| value.clone());
        }
        values.extend(data_values);
        Self {
            calculator,
            values,
            locals: Vec::new(),
            strict,
            resolving: Vec::new(),
        }
    }

    pub fn push_local(&mut self, name: String, value: Value) {
        self.locals.push((name, value));
    }

    pub fn pop_local(&mut self) {
        self.locals.pop();
    }

    /// Resolve an identifier in locals, values or a stored formula.
    pub fn lookup_identifier(&mut self, name: &str) -> Result<Value, DentakuError> {
        if let Some(value) = self.lookup_value(name) {
            return Ok(value);
        }
        if let Some(ast) = self.calculator.formulas.get(name).cloned() {
            if self.resolving.iter().any(|active| active == name) {
                let mut cycle = self.resolving.clone();
                cycle.push(name.to_string());
                return Err(DentakuError::CyclicDependency(cycle));
            }
            self.resolving.push(name.to_string());
            let result = self.eval_expr(&ast.expr);
            self.resolving.pop();
            return result;
        }
        Err(DentakuError::UnknownVariable(name.to_string()))
    }

    pub fn lookup_value(&self, name: &str) -> Option<Value> {
        let case_sensitive = self.calculator.options.case_sensitive;
        let nested = self.calculator.options.nested_data_support;
        for (key, value) in self.locals.iter().rev() {
            if let Some(rest) = name
                .strip_prefix(key.as_str())
                .and_then(|rest| rest.strip_prefix('.'))
            {
                return descend_value(value, rest, case_sensitive).cloned();
            }
            if key == name {
                return Some(value.clone());
            }
        }
        if let Some(value) = self.values.get(name) {
            return Some(value.clone());
        }
        if nested {
            if let Some((root, rest)) = name.split_once('.') {
                if let Some(value) = self.values.get(root) {
                    return descend_value(value, rest, case_sensitive).cloned();
                }
            }
        }
        None
    }

    pub fn eval_expr(&mut self, expr: &Expr) -> Result<Value, DentakuError> {
        match expr {
            Expr::Literal(value) => Ok(value.clone()),
            Expr::Identifier(name) => self.lookup_identifier(name),
            Expr::Unary { op, expr } => {
                let value = self.eval_expr(expr)?;
                self.eval_unary(*op, value)
            }
            Expr::Binary { op, left, right } => self.eval_binary(*op, left, right),
            Expr::Function { name, args } => self.eval_function(name, args),
            Expr::Array(elements) => {
                let mut values = Vec::with_capacity(elements.len());
                for element in elements {
                    values.push(self.eval_expr(element)?);
                }
                Ok(Value::Array(values))
            }
            Expr::Access { target, index } => {
                let container = self.eval_expr(target)?;
                if matches!(container, Value::Null) {
                    return Ok(Value::Null);
                }
                let index = self.eval_expr(index)?;
                self.eval_access(container, index)
            }
            Expr::Member { target, member } => {
                let value = self.eval_expr(target)?;
                if matches!(value, Value::Null) {
                    return Ok(Value::Null);
                }
                let Value::Object(entries) = &value else {
                    return Err(type_error(format!(
                        "member access requires a hash, but got {}",
                        ruby_class_name(&value)
                    )));
                };
                match value.member(member, self.calculator.options.case_sensitive) {
                    Some(found) => Ok(found.clone()),
                    None => {
                        let dotted = entries
                            .iter()
                            .find(|(key, _)| key.starts_with(&format!("{member}.")))
                            .map(|(key, _)| key.clone());
                        let message = match dotted {
                            Some(key) => format!(
                                "no key '{member}' in object; member access only reads keys that look like identifiers, use brackets for '{key}'"
                            ),
                            None => format!("no key '{member}'"),
                        };
                        Err(type_error(message))
                    }
                }
            }
            Expr::Case {
                switch,
                branches,
                else_expr,
            } => {
                let switched = self.eval_expr(switch)?;
                for (when, then) in branches {
                    let candidate = self.eval_expr(when)?;
                    if value_eq(&candidate, &switched) {
                        return self.eval_expr(then);
                    }
                }
                if let Some(otherwise) = else_expr {
                    self.eval_expr(otherwise)
                } else {
                    Err(type_error(format!(
                        "No block matched the switch value '{}'",
                        switched.to_display_string()
                    )))
                }
            }
        }
    }

    pub fn eval_unary(&self, op: UnaryOp, value: Value) -> Result<Value, DentakuError> {
        match op {
            UnaryOp::Negate => {
                let number = ensure_numeric(&value)?;
                Ok(Value::Number(-number))
            }
            UnaryOp::Not => Ok(Value::Bool(!value.is_truthy())),
            UnaryOp::Percentage => {
                let number = ensure_numeric(&value)?;
                Ok(Value::Number(number * 0.01))
            }
        }
    }

    pub fn eval_binary(
        &mut self,
        op: BinaryOp,
        left: &Expr,
        right: &Expr,
    ) -> Result<Value, DentakuError> {
        match op {
            BinaryOp::And => {
                let left_result = self.eval_expr(left);
                match left_result {
                    Ok(value) => {
                        if !value.is_truthy() {
                            return Ok(value);
                        }
                        self.eval_expr(right)
                    }
                    Err(error) if is_unbound(&error) => {
                        let right_value = self.eval_expr(right)?;
                        if !right_value.is_truthy() {
                            Ok(right_value)
                        } else {
                            Err(error)
                        }
                    }
                    Err(error) => Err(error),
                }
            }
            BinaryOp::Or => {
                let left_result = self.eval_expr(left);
                match left_result {
                    Ok(value) => {
                        if value.is_truthy() {
                            return Ok(value);
                        }
                        self.eval_expr(right)
                    }
                    Err(error) if is_unbound(&error) => {
                        let right_value = self.eval_expr(right)?;
                        if right_value.is_truthy() {
                            Ok(right_value)
                        } else {
                            Err(error)
                        }
                    }
                    Err(error) => Err(error),
                }
            }
            BinaryOp::Xor => {
                let left = self.eval_expr(left)?;
                let right = self.eval_expr(right)?;
                Ok(Value::Bool(logical_value(&left)? ^ logical_value(&right)?))
            }
            BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => {
                let left = self.eval_expr(left)?;
                let right = self.eval_expr(right)?;
                compare_values(op, left, right).map(Value::Bool)
            }
            BinaryOp::BitOr | BinaryOp::BitAnd | BinaryOp::ShiftLeft | BinaryOp::ShiftRight => {
                let left = self.eval_expr(left)?;
                let right = self.eval_expr(right)?;
                eval_bitwise(op, &left, &right).map(Value::Number)
            }
            BinaryOp::Add
            | BinaryOp::Sub
            | BinaryOp::Mul
            | BinaryOp::Div
            | BinaryOp::Mod
            | BinaryOp::Pow => {
                let left = self.eval_expr(left)?;
                let right = self.eval_expr(right)?;
                eval_arithmetic(op, left, right)
            }
        }
    }

    fn eval_access(&self, container: Value, index: Value) -> Result<Value, DentakuError> {
        if matches!(container, Value::Null) {
            return Ok(Value::Null);
        }
        match container {
            Value::Array(items) => {
                let position = integer_index(&index)?;
                let len = items.len() as i64;
                let resolved = if position < 0 {
                    len + position
                } else {
                    position
                };
                if resolved < 0 || resolved >= len {
                    Ok(Value::Null)
                } else {
                    Ok(items[resolved as usize].clone())
                }
            }
            Value::String(text) => {
                let position = integer_index(&index)?;
                let chars: Vec<char> = text.chars().collect();
                let len = chars.len() as i64;
                let resolved = if position < 0 {
                    len + position
                } else {
                    position
                };
                if resolved < 0 || resolved >= len {
                    Ok(Value::Null)
                } else {
                    Ok(Value::String(chars[resolved as usize].to_string()))
                }
            }
            Value::Object(entries) => {
                let key = match &index {
                    Value::String(text) => text.clone(),
                    Value::Number(number) => number.to_string(),
                    other => {
                        return Err(type_error(format!(
                            "index cannot be a {}",
                            value_type_name(other)
                        )))
                    }
                };
                if let Some((_, value)) = entries.iter().find(|(name, _)| name == &key) {
                    Ok(value.clone())
                } else {
                    Ok(Value::Null)
                }
            }
            other => Err(type_error(format!(
                "indexing requires an indexable structure, but got {}",
                value_type_name(&other)
            ))),
        }
    }

    pub fn eval_function(&mut self, name: &str, args: &[Expr]) -> Result<Value, DentakuError> {
        if let Some(custom) = self.calculator.custom_functions.get(name).cloned() {
            if args.len() < custom.min_args || custom.max_args.is_some_and(|max| args.len() > max) {
                return Err(super::functions::error_arity(
                    name,
                    &format!("{}", custom.min_args),
                    args.len(),
                ));
            }
            let mut values = Vec::with_capacity(args.len());
            for arg in args {
                values.push(self.eval_expr(arg)?);
            }
            return (custom.callback)(&values);
        }
        if builtin_info(name).is_none() {
            return Err(DentakuError::UnknownFunction(name.to_string()));
        }
        super::eval_functions::eval_builtin(self, name, args)
    }
}

pub(crate) fn standardize(value: &str, case_sensitive: bool) -> String {
    if case_sensitive {
        value.to_string()
    } else {
        lowercase_ruby(value)
    }
}

fn is_unbound(error: &DentakuError) -> bool {
    matches!(
        error,
        DentakuError::UnknownVariable(_) | DentakuError::UnboundVariables(_)
    )
}

pub(crate) fn logical_value(value: &Value) -> Result<bool, DentakuError> {
    match value {
        Value::Bool(flag) => Ok(*flag),
        Value::Null => Ok(false),
        other => Err(type_error(format!(
            "logical operand required, got {}",
            value_type_name(other)
        ))),
    }
}

fn ruby_class_name(value: &Value) -> &'static str {
    match value {
        Value::Number(number) if number.fract() == 0.0 => "Integer",
        Value::Number(_) => "Float",
        Value::Bool(_) => "Boolean",
        Value::String(_) => "String",
        Value::Null => "NilClass",
        Value::Array(_) => "Array",
        Value::Object(_) => "Hash",
        Value::DateTime(_) => "DateTime",
        Value::Duration(_) => "Duration",
        Value::Undefined => "NilClass",
    }
}

fn descend_value<'a>(mut value: &'a Value, path: &str, case_sensitive: bool) -> Option<&'a Value> {
    for segment in path.split('.') {
        let Value::Object(_) = value else {
            return None;
        };
        value = value.member(segment, case_sensitive)?;
    }
    Some(value)
}

fn integer_index(index: &Value) -> Result<i64, DentakuError> {
    match index {
        Value::Number(number)
            if number.is_finite()
                && number.fract() == 0.0
                && *number >= i64::MIN as f64
                && *number <= i64::MAX as f64 =>
        {
            Ok(*number as i64)
        }
        other => Err(type_error(format!(
            "index must be an integer, got {}",
            value_type_name(other)
        ))),
    }
}

fn eval_bitwise(op: BinaryOp, left: &Value, right: &Value) -> Result<f64, DentakuError> {
    let left = bitwise_integer(left)?;
    let right = bitwise_integer(right)?;
    let result = match op {
        BinaryOp::BitOr => left | right,
        BinaryOp::BitAnd => left & right,
        BinaryOp::ShiftLeft => {
            if !(0..63).contains(&right) {
                return Err(type_error("shift count is out of range"));
            }
            left.checked_shl(right as u32)
                .ok_or_else(|| type_error("bitwise shift overflow"))?
        }
        BinaryOp::ShiftRight => {
            if !(0..64).contains(&right) {
                return Err(type_error("shift count is out of range"));
            }
            left.checked_shr(right as u32)
                .unwrap_or(if left < 0 { -1 } else { 0 })
        }
        _ => unreachable!(),
    };
    Ok(result as f64)
}

fn bitwise_integer(value: &Value) -> Result<i64, DentakuError> {
    let Value::Number(number) = value else {
        return Err(type_error(format!(
            "bitwise operation requires integer operands, got {}",
            value_type_name(value)
        )));
    };
    if !number.is_finite()
        || number.fract() != 0.0
        || *number < i64::MIN as f64
        || *number > i64::MAX as f64
    {
        return Err(type_error("bitwise operation requires integer operands"));
    }
    Ok(*number as i64)
}

fn eval_arithmetic(op: BinaryOp, left: Value, right: Value) -> Result<Value, DentakuError> {
    match op {
        BinaryOp::Add => {
            if let Value::DateTime(left) = &left {
                return date_add(left, right).map(Value::DateTime);
            }
            if let Value::String(text) = &left {
                if let Some(date) = super::types::DateTimeValue::parse(text) {
                    return date_add(&date, right).map(Value::DateTime);
                }
            }
            if let Value::Array(left_items) = left {
                let Value::Array(right_items) = right else {
                    return Err(type_error("arrays can only be added to arrays"));
                };
                let mut combined = left_items;
                combined.extend(right_items);
                return Ok(Value::Array(combined));
            }
        }
        BinaryOp::Sub => {
            if let Value::DateTime(left) = &left {
                return date_sub(left, right);
            }
            if let Value::String(text) = &left {
                if let Some(date) = super::types::DateTimeValue::parse(text) {
                    return date_sub(&date, right);
                }
            }
            if let Value::Array(left_items) = left {
                let Value::Array(right_items) = right else {
                    return Err(type_error("arrays can only be subtracted from arrays"));
                };
                let impossible = right_items;
                let filtered: Vec<Value> = left_items
                    .into_iter()
                    .filter(|item| !impossible.iter().any(|other| value_eq(item, other)))
                    .collect();
                return Ok(Value::Array(filtered));
            }
        }
        _ => {}
    }

    if matches!(left, Value::Array(_)) || matches!(right, Value::Array(_)) {
        return Err(type_error(format!(
            "{} is not compatible with arithmetic",
            value_type_name(if matches!(left, Value::Array(_)) {
                &left
            } else {
                &right
            })
        )));
    }
    let a = ensure_numeric(&left)?;
    let b = ensure_numeric(&right)?;
    let value = match op {
        BinaryOp::Add => a + b,
        BinaryOp::Sub => a - b,
        BinaryOp::Mul => {
            if (a.is_infinite() && b == 0.0) || (b.is_infinite() && a == 0.0) {
                0.0
            } else {
                a * b
            }
        }
        BinaryOp::Div => {
            if b == 0.0 {
                return Err(DentakuError::DivisionByZero);
            }
            if a.is_infinite() && b.is_infinite() {
                if a.is_sign_negative() == b.is_sign_negative() {
                    1.0
                } else {
                    -1.0
                }
            } else {
                a / b
            }
        }
        BinaryOp::Mod => {
            if b == 0.0 {
                return Err(DentakuError::DivisionByZero);
            }
            a - b * (a / b).floor()
        }
        BinaryOp::Pow => {
            if a == 0.0 && b < 0.0 {
                return Err(type_error("zero cannot be raised to a negative power"));
            }
            a.powf(b)
        }
        _ => unreachable!(),
    };
    Ok(Value::Number(value))
}

fn date_add(
    date: &super::types::DateTimeValue,
    right: Value,
) -> Result<super::types::DateTimeValue, DentakuError> {
    match right {
        Value::Number(days) => {
            if !days.is_finite() {
                return Err(type_error("duration is not finite"));
            }
            if days.fract() == 0.0 {
                Ok(date.add_days(days as i64))
            } else {
                Ok(date.add_seconds(days * 86_400.0))
            }
        }
        Value::Duration(duration) => Ok(apply_duration(date, &duration, 1.0)),
        other => Err(type_error(format!(
            "{} is not coercible for date arithmetic",
            value_type_name(&other)
        ))),
    }
}

fn date_sub(date: &super::types::DateTimeValue, right: Value) -> Result<Value, DentakuError> {
    match right {
        Value::Number(days) => {
            if !days.is_finite() {
                return Err(type_error("duration is not finite"));
            }
            if days.fract() == 0.0 {
                Ok(Value::DateTime(date.add_days(-(days as i64))))
            } else {
                Ok(Value::DateTime(date.add_seconds(-days * 86_400.0)))
            }
        }
        Value::Duration(duration) => Ok(Value::DateTime(apply_duration(date, &duration, -1.0))),
        Value::DateTime(other) => Ok(Value::Number(date.diff_days(&other))),
        Value::String(text) => {
            let other = super::types::DateTimeValue::parse(&text).ok_or_else(|| {
                type_error(format!("'{text}' is not coercible for date arithmetic"))
            })?;
            Ok(Value::Number(date.diff_days(&other)))
        }
        other => Err(type_error(format!(
            "{} is not coercible for date arithmetic",
            value_type_name(&other)
        ))),
    }
}

pub(crate) fn apply_duration(
    date: &super::types::DateTimeValue,
    duration: &super::types::DurationValue,
    sign: f64,
) -> super::types::DateTimeValue {
    let amount = duration.amount * sign;
    match duration.unit {
        super::types::DurationUnit::Day => {
            if amount.fract() == 0.0 {
                date.add_days(amount as i64)
            } else {
                date.add_seconds(amount * 86_400.0)
            }
        }
        super::types::DurationUnit::Month => date.add_months(amount.trunc() as i64),
        super::types::DurationUnit::Year => date.add_months((amount * 12.0).trunc() as i64),
    }
}

fn comparator_cast(value: Value) -> Value {
    match value {
        Value::String(text) => match super::types::parse_numeric_text(&text) {
            Some(number) => Value::Number(number),
            None => Value::String(text),
        },
        other => other,
    }
}

pub(crate) fn compare_values(
    op: BinaryOp,
    left: Value,
    right: Value,
) -> Result<bool, DentakuError> {
    let left = comparator_cast(left);
    let right = comparator_cast(right);
    let equal = value_eq(&left, &right);
    match op {
        BinaryOp::Eq => return Ok(equal),
        BinaryOp::Ne => return Ok(!equal),
        _ => {}
    }
    let ordering = compare_ordering(&left, &right);
    let Some(ordering) = ordering else {
        return Err(type_error(format!(
            "cannot compare {} and {}",
            value_type_name(&left),
            value_type_name(&right)
        )));
    };
    Ok(match op {
        BinaryOp::Lt => ordering.is_lt(),
        BinaryOp::Le => ordering.is_le(),
        BinaryOp::Gt => ordering.is_gt(),
        BinaryOp::Ge => ordering.is_ge(),
        _ => false,
    })
}

fn compare_ordering(left: &Value, right: &Value) -> Option<std::cmp::Ordering> {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a.partial_cmp(b),
        (Value::String(a), Value::String(b)) => Some(a.cmp(b)),
        (Value::DateTime(a), Value::DateTime(b)) => {
            a.epoch_seconds().partial_cmp(&b.epoch_seconds())
        }
        (Value::Array(a), Value::Array(b)) => {
            for (left_item, right_item) in a.iter().zip(b) {
                let ordering = compare_ordering(left_item, right_item)?;
                if ordering != std::cmp::Ordering::Equal {
                    return Some(ordering);
                }
            }
            Some(a.len().cmp(&b.len()))
        }
        _ => None,
    }
}

/// Evaluate a parsed AST in strict mode.
pub(crate) fn evaluate_ast(
    calculator: &Calculator,
    ast: &Ast,
    data: &HashMap<String, Value>,
) -> Result<Value, DentakuError> {
    let mut context = EvalContext::new(calculator, data, true);
    context.eval_expr(&ast.expr)
}
