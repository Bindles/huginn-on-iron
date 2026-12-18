//! A focused port of the Dentaku formula parser and evaluator.
//!
//! Parses arithmetic, comparisons, boolean logic, variables and a small set
//! of built-in functions. It has no strings, dates, custom functions or
//! case-insensitive variables; those are documented gaps.

use std::collections::HashMap;
use std::fmt;

/// A computed value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    Number(f64),
    Bool(bool),
}

/// A formula error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DentakuError {
    Parse {
        position: usize,
        message: String,
    },
    UnknownVariable(String),
    UnknownFunction(String),
    Arity {
        name: String,
        expected: String,
        got: usize,
    },
    TypeError(String),
    DivisionByZero,
}

impl fmt::Display for DentakuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DentakuError::Parse { position, message } => {
                write!(f, "parse error at {position}: {message}")
            }
            DentakuError::UnknownVariable(name) => write!(f, "unknown variable {name:?}"),
            DentakuError::UnknownFunction(name) => write!(f, "unknown function {name:?}"),
            DentakuError::Arity {
                name,
                expected,
                got,
            } => write!(f, "function {name} expects {expected} arguments, got {got}"),
            DentakuError::TypeError(message) => write!(f, "type error: {message}"),
            DentakuError::DivisionByZero => write!(f, "division by zero"),
        }
    }
}

impl std::error::Error for DentakuError {}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    Ident(String),
    True,
    False,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    Not,
    LParen,
    RParen,
    Comma,
}

fn tokenize(input: &str) -> Result<Vec<Token>, DentakuError> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        if ch.is_ascii_digit()
            || (ch == '.' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit())
        {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
                let exponent_start = i;
                i += 1;
                if i < chars.len() && (chars[i] == '+' || chars[i] == '-') {
                    i += 1;
                }
                let digits_start = i;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
                if digits_start == i {
                    i = exponent_start;
                }
            }
            let text: String = chars[start..i].iter().collect();
            let number = text
                .parse::<f64>()
                .ok()
                .filter(|n| n.is_finite())
                .ok_or_else(|| DentakuError::Parse {
                    position: start,
                    message: format!("invalid number {text:?}"),
                })?;
            tokens.push(Token::Number(number));
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let token = match word.to_ascii_lowercase().as_str() {
                "and" => Token::And,
                "or" => Token::Or,
                "not" => Token::Not,
                "true" => Token::True,
                "false" => Token::False,
                _ => Token::Ident(word),
            };
            tokens.push(token);
            continue;
        }
        let next = chars.get(i + 1).copied();
        match (ch, next) {
            ('!', Some('=')) | ('<', Some('>')) => {
                tokens.push(Token::Ne);
                i += 2;
            }
            ('=', Some('=')) => {
                tokens.push(Token::Eq);
                i += 2;
            }
            ('=', _) => {
                tokens.push(Token::Eq);
                i += 1;
            }
            ('<', Some('=')) => {
                tokens.push(Token::Le);
                i += 2;
            }
            ('>', Some('=')) => {
                tokens.push(Token::Ge);
                i += 2;
            }
            ('<', _) => {
                tokens.push(Token::Lt);
                i += 1;
            }
            ('>', _) => {
                tokens.push(Token::Gt);
                i += 1;
            }
            ('+', _) => {
                tokens.push(Token::Plus);
                i += 1;
            }
            ('-', _) => {
                tokens.push(Token::Minus);
                i += 1;
            }
            ('*', _) => {
                tokens.push(Token::Star);
                i += 1;
            }
            ('/', _) => {
                tokens.push(Token::Slash);
                i += 1;
            }
            ('%', _) => {
                tokens.push(Token::Percent);
                i += 1;
            }
            ('^', _) => {
                tokens.push(Token::Caret);
                i += 1;
            }
            ('(', _) => {
                tokens.push(Token::LParen);
                i += 1;
            }
            (')', _) => {
                tokens.push(Token::RParen);
                i += 1;
            }
            (',', _) => {
                tokens.push(Token::Comma);
                i += 1;
            }
            _ => {
                return Err(DentakuError::Parse {
                    position: i,
                    message: format!("unexpected character {ch:?}"),
                });
            }
        }
    }
    Ok(tokens)
}

struct Parser<'a> {
    tokens: Vec<Token>,
    pos: usize,
    variables: &'a HashMap<String, Value>,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn bump(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos).cloned();
        if token.is_some() {
            self.pos += 1;
        }
        token
    }

    fn parse_error(&self, message: impl Into<String>) -> DentakuError {
        DentakuError::Parse {
            position: self.pos,
            message: message.into(),
        }
    }

    fn parse(&mut self) -> Result<Value, DentakuError> {
        let value = self.parse_or()?;
        if let Some(token) = self.peek() {
            return Err(self.parse_error(format!("unexpected token {token:?}")));
        }
        Ok(value)
    }

    fn parse_or(&mut self) -> Result<Value, DentakuError> {
        let mut left = self.parse_and()?;
        while matches!(self.peek(), Some(Token::Or)) {
            self.bump();
            let right = self.parse_and()?;
            left = Value::Bool(require_bool(left, "or")? || require_bool(right, "or")?);
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Value, DentakuError> {
        let mut left = self.parse_not()?;
        while matches!(self.peek(), Some(Token::And)) {
            self.bump();
            let right = self.parse_not()?;
            left = Value::Bool(require_bool(left, "and")? && require_bool(right, "and")?);
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> Result<Value, DentakuError> {
        if matches!(self.peek(), Some(Token::Not)) {
            self.bump();
            let value = self.parse_not()?;
            return Ok(Value::Bool(!require_bool(value, "not")?));
        }
        self.parse_comparison()
    }

    fn parse_comparison(&mut self) -> Result<Value, DentakuError> {
        let left = self.parse_additive()?;
        let Some(op) = self.peek().cloned() else {
            return Ok(left);
        };
        if !matches!(
            op,
            Token::Eq | Token::Ne | Token::Lt | Token::Le | Token::Gt | Token::Ge
        ) {
            return Ok(left);
        }
        self.bump();
        let right = self.parse_additive()?;
        match (left, right) {
            (Value::Number(a), Value::Number(b)) => {
                let result = match op {
                    Token::Eq => (a - b).abs() <= 1e-9,
                    Token::Ne => (a - b).abs() > 1e-9,
                    Token::Lt => a < b,
                    Token::Le => a <= b,
                    Token::Gt => a > b,
                    Token::Ge => a >= b,
                    _ => unreachable!(),
                };
                Ok(Value::Bool(result))
            }
            (Value::Bool(a), Value::Bool(b)) if matches!(op, Token::Eq | Token::Ne) => {
                Ok(Value::Bool(if matches!(op, Token::Eq) {
                    a == b
                } else {
                    a != b
                }))
            }
            _ => Err(DentakuError::TypeError(
                "comparison needs two numbers or two booleans".into(),
            )),
        }
    }

    fn parse_additive(&mut self) -> Result<Value, DentakuError> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let op = match self.peek() {
                Some(Token::Plus) => Token::Plus,
                Some(Token::Minus) => Token::Minus,
                _ => break,
            };
            self.bump();
            let right = self.parse_multiplicative()?;
            let a = require_number(left, "arithmetic")?;
            let b = require_number(right, "arithmetic")?;
            let value = if matches!(op, Token::Plus) {
                a + b
            } else {
                a - b
            };
            left = checked_number(value, "arithmetic")?;
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Value, DentakuError> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Some(Token::Star) => Token::Star,
                Some(Token::Slash) => Token::Slash,
                Some(Token::Percent) => Token::Percent,
                _ => break,
            };
            self.bump();
            let right = self.parse_unary()?;
            let a = require_number(left, "arithmetic")?;
            let b = require_number(right, "arithmetic")?;
            let value = match op {
                Token::Star => a * b,
                Token::Slash => {
                    if b == 0.0 {
                        return Err(DentakuError::DivisionByZero);
                    }
                    a / b
                }
                Token::Percent => {
                    if b == 0.0 {
                        return Err(DentakuError::DivisionByZero);
                    }
                    a % b
                }
                _ => unreachable!(),
            };
            left = checked_number(value, "arithmetic")?;
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Value, DentakuError> {
        if matches!(self.peek(), Some(Token::Minus)) {
            self.bump();
            let value = self.parse_unary()?;
            return checked_number(-require_number(value, "unary minus")?, "unary minus");
        }
        if matches!(self.peek(), Some(Token::Plus)) {
            self.bump();
            return self.parse_unary();
        }
        self.parse_power()
    }

    fn parse_power(&mut self) -> Result<Value, DentakuError> {
        let base = self.parse_primary()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.bump();
            let exponent = self.parse_unary()?;
            let result = require_number(base, "power")?.powf(require_number(exponent, "power")?);
            return checked_number(result, "power");
        }
        Ok(base)
    }

    fn parse_primary(&mut self) -> Result<Value, DentakuError> {
        match self.bump() {
            Some(Token::Number(value)) => Ok(Value::Number(value)),
            Some(Token::True) => Ok(Value::Bool(true)),
            Some(Token::False) => Ok(Value::Bool(false)),
            Some(Token::LParen) => {
                let value = self.parse_or()?;
                match self.bump() {
                    Some(Token::RParen) => Ok(value),
                    _ => Err(self.parse_error("expected ')'")),
                }
            }
            Some(Token::Ident(name)) => {
                if matches!(self.peek(), Some(Token::LParen)) {
                    self.bump();
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(Token::RParen)) {
                        loop {
                            args.push(self.parse_or()?);
                            match self.peek() {
                                Some(Token::Comma) => {
                                    self.bump();
                                }
                                Some(Token::RParen) => break,
                                _ => return Err(self.parse_error("expected ',' or ')'")),
                            }
                        }
                    }
                    if !matches!(self.bump(), Some(Token::RParen)) {
                        return Err(self.parse_error("expected ')'"));
                    }
                    call_function(&name, args)
                } else {
                    self.variables
                        .get(&name)
                        .copied()
                        .ok_or(DentakuError::UnknownVariable(name))
                }
            }
            Some(token) => Err(self.parse_error(format!("unexpected token {token:?}"))),
            None => Err(self.parse_error("unexpected end of expression")),
        }
    }
}

fn require_number(value: Value, context: &str) -> Result<f64, DentakuError> {
    match value {
        Value::Number(number) => Ok(number),
        Value::Bool(_) => Err(DentakuError::TypeError(format!(
            "{context} needs a number, got a boolean"
        ))),
    }
}

fn require_bool(value: Value, context: &str) -> Result<bool, DentakuError> {
    match value {
        Value::Bool(flag) => Ok(flag),
        Value::Number(_) => Err(DentakuError::TypeError(format!(
            "{context} needs a boolean, got a number"
        ))),
    }
}

fn checked_number(value: f64, context: &str) -> Result<Value, DentakuError> {
    if value.is_finite() {
        Ok(Value::Number(value))
    } else {
        Err(DentakuError::TypeError(format!(
            "{context} result is not a finite number"
        )))
    }
}

fn check_arity(
    name: &str,
    args: &[Value],
    expected: &str,
    allowed: &[usize],
) -> Result<(), DentakuError> {
    if allowed.contains(&args.len()) {
        Ok(())
    } else {
        Err(DentakuError::Arity {
            name: name.to_string(),
            expected: expected.to_string(),
            got: args.len(),
        })
    }
}

fn call_function(name: &str, args: Vec<Value>) -> Result<Value, DentakuError> {
    let lower = name.to_ascii_lowercase();
    match lower.as_str() {
        "abs" => {
            check_arity(&lower, &args, "1", &[1])?;
            Ok(Value::Number(require_number(args[0], "abs")?.abs()))
        }
        "floor" => {
            check_arity(&lower, &args, "1", &[1])?;
            Ok(Value::Number(require_number(args[0], "floor")?.floor()))
        }
        "ceil" => {
            check_arity(&lower, &args, "1", &[1])?;
            Ok(Value::Number(require_number(args[0], "ceil")?.ceil()))
        }
        "sqrt" => {
            check_arity(&lower, &args, "1", &[1])?;
            let value = require_number(args[0], "sqrt")?;
            if value < 0.0 {
                return Err(DentakuError::TypeError("sqrt of a negative number".into()));
            }
            Ok(Value::Number(value.sqrt()))
        }
        "trunc" => {
            check_arity(&lower, &args, "1", &[1])?;
            Ok(Value::Number(require_number(args[0], "trunc")?.trunc()))
        }
        "round" => {
            check_arity(&lower, &args, "1 or 2", &[1, 2])?;
            let value = require_number(args[0], "round")?;
            let digits = if args.len() == 2 {
                require_number(args[1], "round")?.trunc() as i32
            } else {
                0
            };
            let factor = 10f64.powi(digits);
            checked_number((value * factor).round() / factor, "round")
        }
        "min" | "max" => {
            check_arity(&lower, &args, "2", &[2])?;
            let a = require_number(args[0], &lower)?;
            let b = require_number(args[1], &lower)?;
            Ok(Value::Number(if lower == "min" {
                a.min(b)
            } else {
                a.max(b)
            }))
        }
        "pow" => {
            check_arity(&lower, &args, "2", &[2])?;
            let result = require_number(args[0], "pow")?.powf(require_number(args[1], "pow")?);
            checked_number(result, "pow")
        }
        "if" => {
            check_arity(&lower, &args, "3", &[3])?;
            let condition = require_bool(args[0], "if")?;
            Ok(if condition { args[1] } else { args[2] })
        }
        _ => Err(DentakuError::UnknownFunction(name.to_string())),
    }
}

/// Evaluate a formula with optional variables.
pub fn evaluate(
    expression: &str,
    variables: &HashMap<String, Value>,
) -> Result<Value, DentakuError> {
    let tokens = tokenize(expression)?;
    let mut parser = Parser {
        tokens,
        pos: 0,
        variables,
    };
    parser.parse()
}

/// Evaluate a formula and require a numeric result.
pub fn evaluate_number(
    expression: &str,
    variables: &HashMap<String, Value>,
) -> Result<f64, DentakuError> {
    match evaluate(expression, variables)? {
        Value::Number(number) => Ok(number),
        Value::Bool(_) => Err(DentakuError::TypeError(
            "formula returned a boolean, expected a number".into(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, Value)]) -> HashMap<String, Value> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_string(), *value))
            .collect()
    }

    #[test]
    fn arithmetic_precedence_and_associativity() {
        let none = HashMap::new();
        assert_eq!(evaluate_number("2 + 3 * 4", &none).unwrap(), 14.0);
        assert_eq!(evaluate_number("(2 + 3) * 4", &none).unwrap(), 20.0);
        assert_eq!(evaluate_number("2 ^ 3 ^ 2", &none).unwrap(), 512.0);
        assert_eq!(evaluate_number("-2 ^ 2", &none).unwrap(), -4.0);
        assert_eq!(evaluate_number("7 % 4", &none).unwrap(), 3.0);
        assert_eq!(evaluate_number("1.5e2 / 3", &none).unwrap(), 50.0);
    }

    #[test]
    fn variables_and_unary_operators() {
        let env = vars(&[("price", Value::Number(12.5)), ("tax", Value::Number(0.2))]);
        assert_eq!(evaluate_number("price * (1 + tax)", &env).unwrap(), 15.0);
        assert_eq!(
            evaluate("--2 + +3", &HashMap::new()),
            Ok(Value::Number(5.0))
        );
        assert_eq!(
            evaluate("missing + 1", &env),
            Err(DentakuError::UnknownVariable("missing".into()))
        );
    }

    #[test]
    fn comparisons_and_boolean_logic() {
        let env = vars(&[("x", Value::Number(12.0)), ("disabled", Value::Bool(false))]);
        assert_eq!(
            evaluate("x >= 10 and not disabled", &env),
            Ok(Value::Bool(true))
        );
        assert_eq!(evaluate("x == 12 or false", &env), Ok(Value::Bool(true)));
        assert_eq!(evaluate("x <> 12", &env), Ok(Value::Bool(false)));
        assert_eq!(
            evaluate("1 == 1.0000000001", &HashMap::new()),
            Ok(Value::Bool(true))
        );
    }

    #[test]
    fn built_in_functions_and_arity_errors() {
        let env = vars(&[("x", Value::Number(3.0))]);
        assert_eq!(
            evaluate_number("round(max(2.4, 3.6), 0)", &env).unwrap(),
            4.0
        );
        assert_eq!(evaluate_number("if(x > 2, abs(-5), 0)", &env).unwrap(), 5.0);
        assert_eq!(evaluate_number("sqrt(9) + floor(2.9)", &env).unwrap(), 5.0);
        assert_eq!(
            evaluate("abs(1, 2)", &env),
            Err(DentakuError::Arity {
                name: "abs".into(),
                expected: "1".into(),
                got: 2
            })
        );
        assert_eq!(
            evaluate("nope(1)", &env),
            Err(DentakuError::UnknownFunction("nope".into()))
        );
    }

    #[test]
    fn reports_parse_type_and_division_errors() {
        let env = HashMap::new();
        assert_eq!(evaluate("1 / 0", &env), Err(DentakuError::DivisionByZero));
        assert_eq!(evaluate("1 % 0", &env), Err(DentakuError::DivisionByZero));
        assert!(matches!(
            evaluate("1 and true", &env),
            Err(DentakuError::TypeError(_))
        ));
        assert!(matches!(
            evaluate("(1 + 2", &env),
            Err(DentakuError::Parse { .. })
        ));
        assert!(matches!(
            evaluate("1 @ 2", &env),
            Err(DentakuError::Parse { .. })
        ));
        assert!(matches!(
            evaluate("sqrt(-1)", &env),
            Err(DentakuError::TypeError(_))
        ));
        assert!(matches!(
            evaluate("1e308 * 10", &env),
            Err(DentakuError::TypeError(_))
        ));
        assert!(matches!(
            evaluate("1e308 + 1e308", &env),
            Err(DentakuError::TypeError(_))
        ));
        assert!(matches!(
            evaluate("round(1, 400)", &env),
            Err(DentakuError::TypeError(_))
        ));
    }
}
