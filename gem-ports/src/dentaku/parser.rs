//! Recursive-descent parser and static validation for Dentaku expressions.

use std::collections::HashMap;

use super::functions::{builtin_info, CustomFunction};
use super::lexer::{Token, TokenKind, TokenizeOptions};
use super::types::{lowercase_ruby, parse_error, DentakuError, StaticType, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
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
}

impl BinaryOp {
    pub fn symbol(self) -> &'static str {
        match self {
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::Mod => "%",
            BinaryOp::Pow => "^",
            BinaryOp::BitOr => "|",
            BinaryOp::BitAnd => "&",
            BinaryOp::ShiftLeft => "<<",
            BinaryOp::ShiftRight => ">>",
            BinaryOp::Eq => "=",
            BinaryOp::Ne => "!=",
            BinaryOp::Lt => "<",
            BinaryOp::Le => "<=",
            BinaryOp::Gt => ">",
            BinaryOp::Ge => ">=",
            BinaryOp::And => "AND",
            BinaryOp::Or => "OR",
            BinaryOp::Xor => "XOR",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Negate,
    Not,
    Percentage,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Literal(Value),
    Identifier(String),
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Function {
        name: String,
        args: Vec<Expr>,
    },
    Array(Vec<Expr>),
    Access {
        target: Box<Expr>,
        index: Box<Expr>,
    },
    Member {
        target: Box<Expr>,
        member: String,
    },
    Case {
        switch: Box<Expr>,
        branches: Vec<(Expr, Expr)>,
        else_expr: Option<Box<Expr>>,
    },
}

/// A parsed formula.
#[derive(Debug, Clone, PartialEq)]
pub struct Ast {
    pub expr: Expr,
}

impl Ast {
    pub fn new(expr: Expr) -> Self {
        Self { expr }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ParseOptions {
    pub tokenize: TokenizeOptions,
    pub case_sensitive: bool,
}

pub fn parse_tokens(
    tokens: &[Token],
    case_sensitive: bool,
    custom: &HashMap<String, CustomFunction>,
) -> Result<Ast, DentakuError> {
    let mut parser = Parser {
        tokens,
        pos: 0,
        case_sensitive,
        custom,
    };
    if tokens.is_empty() {
        return Ok(Ast::new(Expr::Literal(Value::Null)));
    }
    let expr = parser.parse_expr()?;
    if parser.peek().is_some() {
        return Err(parser.error_at_current("unexpected trailing tokens"));
    }
    Ok(Ast::new(expr))
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    case_sensitive: bool,
    custom: &'a HashMap<String, CustomFunction>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&'a Token> {
        self.tokens.get(self.pos)
    }

    fn peek_kind(&self) -> Option<&'a TokenKind> {
        self.peek().map(|token| &token.kind)
    }

    fn peek_next(&self) -> Option<&'a Token> {
        self.tokens.get(self.pos + 1)
    }

    fn next(&mut self) -> Option<&'a Token> {
        let token = self.tokens.get(self.pos);
        if token.is_some() {
            self.pos += 1;
        }
        token
    }

    fn error_at_current(&self, message: impl Into<String>) -> DentakuError {
        parse_error(self.pos, message)
    }

    fn expect(&mut self, expected: TokenKind, label: &str) -> Result<(), DentakuError> {
        if self.peek_kind() == Some(&expected) {
            self.pos += 1;
            Ok(())
        } else {
            Err(self.error_at_current(format!("expected {label}")))
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, DentakuError> {
        self.parse_combinator()
    }

    fn parse_combinator(&mut self) -> Result<Expr, DentakuError> {
        let mut left = self.parse_not()?;
        loop {
            let op = match self.peek_kind() {
                Some(TokenKind::And) => BinaryOp::And,
                Some(TokenKind::Or) => BinaryOp::Or,
                Some(TokenKind::Xor) => BinaryOp::Xor,
                Some(TokenKind::BitOr) => BinaryOp::BitOr,
                Some(TokenKind::BitAnd) => BinaryOp::BitAnd,
                Some(TokenKind::ShiftLeft) => BinaryOp::ShiftLeft,
                Some(TokenKind::ShiftRight) => BinaryOp::ShiftRight,
                _ => break,
            };
            self.pos += 1;
            let right = self.parse_not()?;
            if matches!(op, BinaryOp::And | BinaryOp::Or | BinaryOp::Xor) {
                self.require_logical_operand(&left, op.symbol())?;
                self.require_logical_operand(&right, op.symbol())?;
            }
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// NOT binds looser than comparisons and tighter than AND/OR/XOR.
    fn parse_not(&mut self) -> Result<Expr, DentakuError> {
        if matches!(self.peek_kind(), Some(TokenKind::Not)) {
            self.pos += 1;
            let expr = self.parse_not()?;
            self.require_logical_operand(&expr, "NOT")?;
            return Ok(Expr::Unary {
                op: UnaryOp::Not,
                expr: Box::new(expr),
            });
        }
        self.parse_comparison()
    }

    fn parse_comparison(&mut self) -> Result<Expr, DentakuError> {
        let mut left = self.parse_additive()?;
        loop {
            let op = match self.peek_kind() {
                Some(TokenKind::Eq) => BinaryOp::Eq,
                Some(TokenKind::Ne) => BinaryOp::Ne,
                Some(TokenKind::Lt) => BinaryOp::Lt,
                Some(TokenKind::Le) => BinaryOp::Le,
                Some(TokenKind::Gt) => BinaryOp::Gt,
                Some(TokenKind::Ge) => BinaryOp::Ge,
                _ => break,
            };
            self.pos += 1;
            let right = if matches!(self.peek_kind(), Some(TokenKind::Not)) {
                self.parse_not()?
            } else {
                self.parse_additive()?
            };
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expr, DentakuError> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let op = match self.peek_kind() {
                Some(TokenKind::Plus) => BinaryOp::Add,
                Some(TokenKind::Minus) => BinaryOp::Sub,
                _ => break,
            };
            self.pos += 1;
            let right = self.parse_multiplicative()?;
            self.validate_arithmetic(op, &left, &right)?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, DentakuError> {
        let mut left = self.parse_power()?;
        loop {
            let op = match self.peek_kind() {
                Some(TokenKind::Star) => BinaryOp::Mul,
                Some(TokenKind::Slash) => BinaryOp::Div,
                Some(TokenKind::Percent) => BinaryOp::Mod,
                _ => break,
            };
            self.pos += 1;
            let right = self.parse_power()?;
            self.validate_arithmetic(op, &left, &right)?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_power(&mut self) -> Result<Expr, DentakuError> {
        let mut left = self.parse_unary()?;
        while matches!(self.peek_kind(), Some(TokenKind::Caret)) {
            self.pos += 1;
            let right = self.parse_unary()?;
            self.validate_arithmetic(BinaryOp::Pow, &left, &right)?;
            left = Expr::Binary {
                op: BinaryOp::Pow,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, DentakuError> {
        if matches!(self.peek_kind(), Some(TokenKind::Minus)) {
            self.pos += 1;
            let expr = self.parse_unary()?;
            self.require_numeric_operand(&expr, "negation")?;
            return Ok(Expr::Unary {
                op: UnaryOp::Negate,
                expr: Box::new(expr),
            });
        }
        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> Result<Expr, DentakuError> {
        let mut expr = self.parse_primary()?;
        loop {
            match self.peek_kind() {
                Some(TokenKind::LBracket) => {
                    self.pos += 1;
                    let index = self.parse_expr()?;
                    self.expect(TokenKind::RBracket, "']'")?;
                    expr = Expr::Access {
                        target: Box::new(expr),
                        index: Box::new(index),
                    };
                }
                Some(TokenKind::Member(name)) => {
                    let name = name.clone();
                    self.pos += 1;
                    expr = Expr::Member {
                        target: Box::new(expr),
                        member: name,
                    };
                }
                Some(TokenKind::Percent) if self.percent_is_postfix() => {
                    self.pos += 1;
                    self.require_numeric_operand(&expr, "percentage")?;
                    expr = Expr::Unary {
                        op: UnaryOp::Percentage,
                        expr: Box::new(expr),
                    };
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn percent_is_postfix(&self) -> bool {
        let Some(next) = self.peek_next() else {
            return true;
        };
        match &next.kind {
            TokenKind::RParen
            | TokenKind::RBracket
            | TokenKind::RBrace
            | TokenKind::Comma
            | TokenKind::Eq
            | TokenKind::Ne
            | TokenKind::Lt
            | TokenKind::Le
            | TokenKind::Gt
            | TokenKind::Ge
            | TokenKind::And
            | TokenKind::Or
            | TokenKind::Xor
            | TokenKind::Plus
            | TokenKind::Star
            | TokenKind::Slash
            | TokenKind::Caret
            | TokenKind::BitOr
            | TokenKind::BitAnd
            | TokenKind::ShiftLeft
            | TokenKind::ShiftRight
            | TokenKind::When
            | TokenKind::Then
            | TokenKind::Else
            | TokenKind::End
            | TokenKind::Case => true,
            TokenKind::Minus => !self.tokens[self.pos].space_before || next.space_after,
            _ => false,
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, DentakuError> {
        let Some(token) = self.next() else {
            return Err(self.error_at_current("unexpected end of expression"));
        };
        match &token.kind {
            TokenKind::Number(value) => Ok(Expr::Literal(Value::Number(*value))),
            TokenKind::String(text) => Ok(Expr::Literal(Value::String(text.clone()))),
            TokenKind::Bool(flag) => Ok(Expr::Literal(Value::Bool(*flag))),
            TokenKind::Null => Ok(Expr::Literal(Value::Null)),
            TokenKind::DateTime(datetime) => Ok(Expr::Literal(Value::DateTime(datetime.clone()))),
            TokenKind::Identifier(name) => {
                let name = if self.case_sensitive {
                    name.clone()
                } else {
                    lowercase_ruby(name)
                };
                Ok(Expr::Identifier(name))
            }
            TokenKind::LParen => {
                let expr = self.parse_expr()?;
                self.expect(TokenKind::RParen, "')'")?;
                Ok(expr)
            }
            TokenKind::LBrace => self.parse_array(),
            TokenKind::Case => self.parse_case(),
            TokenKind::Function(name) => self.parse_function(name.clone()),
            TokenKind::RParen => Err(self.error_at_current("unexpected ')'")),
            TokenKind::Comma => Err(self.error_at_current("unexpected ','")),
            TokenKind::When | TokenKind::Then | TokenKind::Else | TokenKind::End => {
                Err(self.error_at_current("unexpected CASE keyword"))
            }
            TokenKind::RBracket => Err(self.error_at_current("unbalanced bracket")),
            TokenKind::RBrace => Err(self.error_at_current("unbalanced bracket")),
            other => Err(self.error_at_current(format!("unexpected token {other:?}"))),
        }
    }

    fn parse_array(&mut self) -> Result<Expr, DentakuError> {
        let mut elements = Vec::new();
        if matches!(self.peek_kind(), Some(TokenKind::RBrace)) {
            self.pos += 1;
            return Ok(Expr::Array(elements));
        }
        loop {
            elements.push(self.parse_expr()?);
            match self.peek_kind() {
                Some(TokenKind::Comma) => {
                    self.pos += 1;
                    if matches!(self.peek_kind(), Some(TokenKind::RBrace)) {
                        return Err(self.error_at_current("trailing comma in array"));
                    }
                }
                Some(TokenKind::RBrace) => {
                    self.pos += 1;
                    break;
                }
                _ => return Err(self.error_at_current("expected ',' or '}'")),
            }
        }
        Ok(Expr::Array(elements))
    }

    fn parse_case(&mut self) -> Result<Expr, DentakuError> {
        let switch = self.parse_expr()?;
        let mut branches = Vec::new();
        while matches!(self.peek_kind(), Some(TokenKind::When)) {
            self.pos += 1;
            let when = self.parse_expr()?;
            self.expect(TokenKind::Then, "'THEN'")?;
            let then = self.parse_expr()?;
            branches.push((when, then));
        }
        if branches.is_empty() {
            return Err(self.error_at_current("CASE requires at least one WHEN"));
        }
        let else_expr = if matches!(self.peek_kind(), Some(TokenKind::Else)) {
            self.pos += 1;
            Some(Box::new(self.parse_expr()?))
        } else {
            None
        };
        self.expect(TokenKind::End, "'END'")?;
        Ok(Expr::Case {
            switch: Box::new(switch),
            branches,
            else_expr,
        })
    }

    fn parse_function(&mut self, name: String) -> Result<Expr, DentakuError> {
        // The tokenizer emits the opening parenthesis right after a function.
        let had_paren = matches!(self.peek_kind(), Some(TokenKind::LParen));
        if !had_paren {
            return Err(self.error_at_current("expected '(' after function name"));
        }
        self.pos += 1;
        let mut args = Vec::new();
        if matches!(self.peek_kind(), Some(TokenKind::RParen)) {
            self.pos += 1;
        } else {
            loop {
                args.push(self.parse_expr()?);
                match self.peek_kind() {
                    Some(TokenKind::Comma) => {
                        self.pos += 1;
                        if matches!(self.peek_kind(), Some(TokenKind::RParen)) {
                            return Err(self.error_at_current("trailing comma in arguments"));
                        }
                    }
                    Some(TokenKind::RParen) => {
                        self.pos += 1;
                        break;
                    }
                    _ => return Err(self.error_at_current("expected ',' or ')'")),
                }
            }
        }
        self.validate_function(&name, &args)?;
        Ok(Expr::Function { name, args })
    }

    fn validate_function(&self, name: &str, args: &[Expr]) -> Result<(), DentakuError> {
        let (min_args, max_args, expected_label) = if let Some(function) = self.custom.get(name) {
            let label = if function.max_args == Some(function.min_args) {
                function.min_args.to_string()
            } else if function.max_args.is_none() {
                format!("at least {}", function.min_args)
            } else {
                format!(
                    "{}..{}",
                    function.min_args,
                    function.max_args.unwrap_or(function.min_args)
                )
            };
            (function.min_args, function.max_args, label)
        } else if let Some(info) = builtin_info(name) {
            let label = if info.max_args == Some(info.min_args) {
                info.min_args.to_string()
            } else if info.max_args.is_none() {
                format!("at least {}", info.min_args)
            } else {
                format!(
                    "{}..{}",
                    info.min_args,
                    info.max_args.unwrap_or(info.min_args)
                )
            };
            (info.min_args, info.max_args, label)
        } else {
            return Err(DentakuError::UnknownFunction(name.to_string()));
        };
        let got = args.len();
        if got < min_args || max_args.is_some_and(|max| got > max) {
            return Err(DentakuError::Arity {
                name: name.to_string(),
                expected: expected_label,
                got,
            });
        }
        match name {
            "all" | "any" | "filter" | "map" => {
                self.require_identifier_arg(name, args, 1, "second")?;
            }
            "pluck" => {
                self.require_identifier_arg(name, args, 1, "second")?;
            }
            "reduce" => {
                self.require_identifier_arg(name, args, 1, "second")?;
                self.require_identifier_arg(name, args, 2, "third")?;
            }
            _ => {}
        }
        Ok(())
    }

    fn require_identifier_arg(
        &self,
        name: &str,
        args: &[Expr],
        index: usize,
        position: &str,
    ) -> Result<(), DentakuError> {
        if !matches!(args.get(index), Some(Expr::Identifier(_))) {
            return Err(parse_error(
                0,
                format!(
                    "{}() requires {position} argument to be an identifier",
                    name.to_uppercase()
                ),
            ));
        }
        Ok(())
    }

    fn static_type(&self, expr: &Expr) -> StaticType {
        match expr {
            Expr::Literal(value) => match value {
                Value::Number(_) => StaticType::Number,
                Value::Bool(_) => StaticType::Logical,
                Value::String(_) => StaticType::String,
                Value::DateTime(_) => StaticType::DateTime,
                Value::Duration(_) => StaticType::Duration,
                Value::Null | Value::Array(_) | Value::Object(_) | Value::Undefined => {
                    StaticType::Unknown
                }
            },
            Expr::Identifier(_) | Expr::Access { .. } | Expr::Member { .. } | Expr::Case { .. } => {
                StaticType::Unknown
            }
            Expr::Array(_) => StaticType::Unknown,
            Expr::Unary { op, .. } => match op {
                UnaryOp::Negate | UnaryOp::Percentage => StaticType::Number,
                UnaryOp::Not => StaticType::Logical,
            },
            Expr::Binary { op, .. } => match op {
                BinaryOp::Add
                | BinaryOp::Sub
                | BinaryOp::Mul
                | BinaryOp::Div
                | BinaryOp::Mod
                | BinaryOp::Pow => StaticType::Number,
                BinaryOp::Eq
                | BinaryOp::Ne
                | BinaryOp::Lt
                | BinaryOp::Le
                | BinaryOp::Gt
                | BinaryOp::Ge
                | BinaryOp::And
                | BinaryOp::Or
                | BinaryOp::Xor => StaticType::Logical,
                BinaryOp::BitOr | BinaryOp::BitAnd | BinaryOp::ShiftLeft | BinaryOp::ShiftRight => {
                    StaticType::Unknown
                }
            },
            Expr::Function { name, args } => {
                if let Some(function) = self.custom.get(name) {
                    StaticType::from(function.return_type)
                } else if name == "if" {
                    args.get(1)
                        .map(|branch| self.static_type(branch))
                        .unwrap_or(StaticType::Unknown)
                } else if name == "switch" || name == "reduce" {
                    StaticType::Unknown
                } else if let Some(info) = builtin_info(name) {
                    StaticType::from(info.return_type)
                } else {
                    StaticType::Unknown
                }
            }
        }
    }

    fn type_label(&self, expr: &Expr) -> &'static str {
        match self.static_type(expr) {
            StaticType::Unknown => "unknown",
            StaticType::Number | StaticType::Integer => "numeric",
            StaticType::Logical => "logical",
            StaticType::String => "string",
            StaticType::Array => "array",
            StaticType::List => "list",
            StaticType::Duration => "duration",
            StaticType::DateTime => "datetime",
        }
    }

    fn validate_arithmetic(
        &self,
        op: BinaryOp,
        left: &Expr,
        right: &Expr,
    ) -> Result<(), DentakuError> {
        let left_type = self.static_type(left);
        let right_type = self.static_type(right);
        let left_ok = expr_has_dependencies(left)
            || match op {
                BinaryOp::Add | BinaryOp::Sub => matches!(
                    left_type,
                    StaticType::Unknown
                        | StaticType::Number
                        | StaticType::Integer
                        | StaticType::Array
                        | StaticType::DateTime
                ),
                _ => matches!(
                    left_type,
                    StaticType::Unknown
                        | StaticType::Number
                        | StaticType::Integer
                        | StaticType::Array
                ),
            };
        let right_ok = expr_has_dependencies(right)
            || match op {
                BinaryOp::Add | BinaryOp::Sub => matches!(
                    right_type,
                    StaticType::Unknown
                        | StaticType::Number
                        | StaticType::Integer
                        | StaticType::Array
                        | StaticType::Duration
                        | StaticType::DateTime
                ),
                _ => matches!(
                    right_type,
                    StaticType::Unknown
                        | StaticType::Number
                        | StaticType::Integer
                        | StaticType::Array
                ),
            };
        if !left_ok || !right_ok {
            let actual = if !left_ok {
                self.type_label(left)
            } else {
                self.type_label(right)
            };
            return Err(parse_error(
                0,
                format!(
                    "Dentaku::AST::Operation requires operands that are numeric or compatible types, not {actual}"
                ),
            ));
        }
        Ok(())
    }

    fn require_numeric_operand(&self, expr: &Expr, operation: &str) -> Result<(), DentakuError> {
        match self.static_type(expr) {
            StaticType::Unknown | StaticType::Number | StaticType::Integer | StaticType::Array => {
                Ok(())
            }
            _ => Err(parse_error(
                0,
                format!("{operation} requires numeric operands"),
            )),
        }
    }

    fn require_logical_operand(&self, expr: &Expr, _operation: &str) -> Result<(), DentakuError> {
        match self.static_type(expr) {
            StaticType::Unknown | StaticType::Logical => Ok(()),
            _ if expr_has_dependencies(expr) => Ok(()),
            _ => Err(parse_error(0, "requires logical operands")),
        }
    }
}

/// Ruby's static combinators accept an operand when its static dependency walk
/// finds any identifier, even if its inferred type is numeric.
fn expr_has_dependencies(expr: &Expr) -> bool {
    match expr {
        Expr::Identifier(_) => true,
        Expr::Literal(_) => false,
        Expr::Unary { expr, .. } => expr_has_dependencies(expr),
        Expr::Binary { left, right, .. } => {
            expr_has_dependencies(left) || expr_has_dependencies(right)
        }
        Expr::Array(items) => items.iter().any(expr_has_dependencies),
        Expr::Access { target, index } => {
            expr_has_dependencies(target) || expr_has_dependencies(index)
        }
        Expr::Member { target, .. } => expr_has_dependencies(target),
        Expr::Case {
            switch,
            branches,
            else_expr,
        } => {
            expr_has_dependencies(switch)
                || branches
                    .iter()
                    .any(|(when, then)| expr_has_dependencies(when) || expr_has_dependencies(then))
                || else_expr.as_deref().is_some_and(expr_has_dependencies)
        }
        Expr::Function { name, args } => {
            if name == "duration" {
                args.first().is_some_and(expr_has_dependencies)
            } else {
                args.iter().any(expr_has_dependencies)
            }
        }
    }
}
