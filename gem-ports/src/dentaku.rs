//! Clean-room Rust port of the Dentaku formula parser and evaluator.
//!
//! Supports numbers, strings, booleans, null, arrays, objects, dates and
//! durations, arithmetic/comparison/logical/bitwise operators, CASE and IF,
//! loops and collection functions, custom functions, calculator memory,
//! dependency analysis and bulk solving. Operator and function names are
//! case-insensitive; identifiers are case-insensitive unless a case-sensitive
//! calculator is requested.

mod calculator;
mod eval;
mod eval_functions;
mod format;
mod functions;
mod lexer;
mod parser;
mod types;

use std::collections::HashMap;

pub use calculator::{is_builtin_function, Calculator, CalculatorOptions};
pub use functions::{CustomFunction, FunctionCallback};
pub use lexer::{Token, TokenCategory, TokenKind, TokenizeOptions};
pub use parser::{Ast, BinaryOp, Expr, ParseOptions, UnaryOp};
pub use types::{DateTimeValue, DentakuError, DurationUnit, DurationValue, FunctionType, Value};

/// Tokenize an expression with the given options.
pub fn tokenize(expression: &str, options: &TokenizeOptions) -> Result<Vec<Token>, DentakuError> {
    lexer::tokenize(expression, options)
}

/// Parse an expression with default options.
pub fn parse(expression: &str) -> Result<Ast, DentakuError> {
    let tokens = tokenize(expression, &TokenizeOptions::default())?;
    parser::parse_tokens(&tokens, false, &HashMap::new())
}

/// Parse an expression with custom tokenizer/parser options.
pub fn parse_with_options(
    expression: &str,
    options: &ParseOptions,
    custom_functions: &HashMap<String, CustomFunction>,
) -> Result<Ast, DentakuError> {
    let tokens = tokenize(expression, &options.tokenize)?;
    parser::parse_tokens(&tokens, options.case_sensitive, custom_functions)
}

/// Parse an already tokenized expression with default options.
pub fn parse_tokens(tokens: &[Token], case_sensitive: bool) -> Result<Ast, DentakuError> {
    parser::parse_tokens(tokens, case_sensitive, &HashMap::new())
}

/// Evaluate a formula strictly with a default calculator.
pub fn evaluate(
    expression: &str,
    variables: &HashMap<String, Value>,
) -> Result<Value, DentakuError> {
    Calculator::new().evaluate(expression, variables)
}

/// Evaluate a formula and require a numeric result.
pub fn evaluate_number(
    expression: &str,
    variables: &HashMap<String, Value>,
) -> Result<f64, DentakuError> {
    Calculator::new().evaluate_number(expression, variables)
}

/// Return the identifiers a formula still needs given a context.
pub fn dependencies(
    expression: &str,
    context: &HashMap<String, Value>,
) -> Result<Vec<String>, DentakuError> {
    Calculator::new().dependencies(expression, context)
}

/// Return every identifier a formula can reference.
pub fn identifiers(expression: &str) -> Result<Vec<String>, DentakuError> {
    Calculator::new().identifiers(expression)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, Value)]) -> HashMap<String, Value> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_string(), value.clone()))
            .collect()
    }

    fn object(pairs: &[(&str, Value)]) -> Value {
        Value::Object(
            pairs
                .iter()
                .map(|(key, value)| ((*key).to_string(), value.clone()))
                .collect(),
        )
    }

    #[test]
    fn arithmetic_precedence_and_associativity() {
        let none = HashMap::new();
        assert_eq!(evaluate_number("2 + 3 * 4", &none).unwrap(), 14.0);
        assert_eq!(evaluate_number("(2 + 3) * 4", &none).unwrap(), 20.0);
        // Upstream Dentaku parses both power and negation this way.
        assert_eq!(evaluate_number("2 ^ 3 ^ 2", &none).unwrap(), 64.0);
        assert_eq!(evaluate_number("-2 ^ 2", &none).unwrap(), 4.0);
        assert_eq!(evaluate_number("2 ^ -1", &none).unwrap(), 0.5);
        assert_eq!(evaluate_number("7 % 4", &none).unwrap(), 3.0);
        assert_eq!(evaluate_number("1.5e2 / 3", &none).unwrap(), 50.0);
        assert_eq!(evaluate_number("10 / 4", &none).unwrap(), 2.5);
        assert_eq!(evaluate_number("2 | 3 * 9", &none).unwrap(), 27.0);
        assert_eq!(evaluate_number("0xFF >> 6", &none).unwrap(), 3.0);
    }

    #[test]
    fn percentage_and_modulo_disambiguation() {
        let none = HashMap::new();
        assert_eq!(evaluate_number("15 % 8", &none).unwrap(), 7.0);
        assert_eq!(evaluate_number("15 % (4 * 2)", &none).unwrap(), 7.0);
        assert_eq!(evaluate_number("5%", &none).unwrap(), 0.05);
        assert!((evaluate_number("400 / 60%", &none).unwrap() - 666.666_666_7).abs() < 1e-6);
        assert_eq!(evaluate_number("50% + 50%", &none).unwrap(), 1.0);
        assert!((evaluate_number("1% - 1", &none).unwrap() + 0.99).abs() < 1e-9);
        assert_eq!(evaluate_number("5 % -2", &none).unwrap(), -1.0);
    }

    #[test]
    fn variables_unary_operators_and_case_sensitivity() {
        let env = vars(&[("price", Value::Number(12.5)), ("tax", Value::Number(0.2))]);
        assert_eq!(evaluate_number("price * (1 + tax)", &env).unwrap(), 15.0);
        assert_eq!(evaluate("--2", &HashMap::new()), Ok(Value::Number(2.0)));
        assert_eq!(
            evaluate("missing + 1", &env),
            Err(DentakuError::UnknownVariable("missing".into()))
        );
        assert_eq!(
            evaluate_number(
                "Kiwi + 5",
                &vars(&[("Kiwi", Value::Number(-2.0)), ("kiwi", Value::Number(2.0)),])
            )
            .unwrap(),
            7.0
        );
        let options = CalculatorOptions {
            case_sensitive: true,
            ..CalculatorOptions::default()
        };
        let calculator = Calculator::with_options(options);
        assert_eq!(
            calculator
                .evaluate(
                    "Kiwi + 5",
                    &vars(&[("Kiwi", Value::Number(-2.0)), ("kiwi", Value::Number(2.0)),])
                )
                .unwrap(),
            Value::Number(3.0)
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
        assert_eq!(evaluate("1 = 1.0", &HashMap::new()), Ok(Value::Bool(true)));
        assert_eq!(
            evaluate("1 = 1.0000000001", &HashMap::new()),
            Ok(Value::Bool(false))
        );
        assert_eq!(evaluate("1 = '1'", &HashMap::new()), Ok(Value::Bool(true)));
        assert_eq!(evaluate("1 = 'x'", &HashMap::new()), Ok(Value::Bool(false)));
        assert_eq!(
            evaluate("'a' < 'b'", &HashMap::new()),
            Ok(Value::Bool(true))
        );
        assert_eq!(
            evaluate(
                "x = NOT flag",
                &vars(&[("x", Value::Bool(false)), ("flag", Value::Bool(true))])
            ),
            Ok(Value::Bool(true))
        );
        assert_eq!(
            evaluate("true XOR false", &HashMap::new()),
            Ok(Value::Bool(true))
        );
        assert_eq!(
            evaluate("a XOR true", &vars(&[("a", Value::Null)])),
            Ok(Value::Bool(true))
        );
        assert_eq!(
            evaluate(
                "AND(a, b)",
                &vars(&[("a", Value::Null), ("b", Value::Null)])
            ),
            Ok(Value::Bool(false))
        );
    }

    #[test]
    fn short_circuit_and_parse_validation() {
        let env = vars(&[("a", Value::Bool(true))]);
        assert_eq!(evaluate("a OR b", &env), Ok(Value::Bool(true)));
        let env = vars(&[("a", Value::Bool(false))]);
        assert_eq!(evaluate("a AND b", &env), Ok(Value::Bool(false)));
        assert_eq!(
            evaluate("IF(true, 1, missing)", &HashMap::new()),
            Ok(Value::Number(1.0))
        );
        assert!(matches!(
            evaluate("1 and true", &HashMap::new()),
            Err(DentakuError::Parse { .. })
        ));
        assert!(matches!(
            evaluate("NOT 1", &HashMap::new()),
            Err(DentakuError::Parse { .. })
        ));
        assert!(matches!(
            evaluate("'abc' + 1", &HashMap::new()),
            Err(DentakuError::Parse { .. })
        ));
        assert_eq!(
            evaluate("NOT a > 5", &vars(&[("a", Value::Number(3.0))])),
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
        assert_eq!(
            evaluate_number("sqrt(9) + rounddown(2.9)", &env).unwrap(),
            5.0
        );
        assert_eq!(evaluate_number("sum(1, {2, 3})", &env).unwrap(), 6.0);
        assert_eq!(evaluate_number("avg(1, 2)", &env).unwrap(), 1.5);
        assert_eq!(evaluate_number("mul(2, {3, 4})", &env).unwrap(), 24.0);
        assert_eq!(evaluate_number("count(1, 2, 3)", &env).unwrap(), 3.0);
        assert_eq!(evaluate_number("round(-1.5)", &env).unwrap(), -2.0);
        assert_eq!(evaluate_number("roundup(-1.5)", &env).unwrap(), -1.0);
        assert_eq!(evaluate_number("rounddown(-1.5)", &env).unwrap(), -2.0);
        assert_eq!(evaluate_number("round(8.75, 1)", &env).unwrap(), 8.8);
        assert_eq!(evaluate_number("roundup(0.07, 2)", &env).unwrap(), 0.07);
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
            evaluate("1 + + 1", &env),
            Err(DentakuError::Parse { .. })
        ));
        assert!(matches!(
            evaluate("(1 + 2", &env),
            Err(DentakuError::Tokenizer { .. })
        ));
        assert!(matches!(
            evaluate("1 @ 2", &env),
            Err(DentakuError::Tokenizer { .. })
        ));
        assert!(matches!(
            evaluate("sqrt(-1)", &env),
            Err(DentakuError::TypeError(_))
        ));
        assert_eq!(
            evaluate("1e308 * 10", &env),
            Ok(Value::Number(f64::INFINITY))
        );
        assert_eq!(
            evaluate("1e308 + 1e308", &env),
            Ok(Value::Number(f64::INFINITY))
        );
        assert!(matches!(
            evaluate("round(1, 400)", &env),
            Err(DentakuError::TypeError(_))
        ));
    }

    #[test]
    fn strings_and_string_functions() {
        let none = HashMap::new();
        assert_eq!(
            evaluate("CONCAT('ab', 'cd', 2)", &none),
            Ok(Value::String("abcd2".into()))
        );
        assert_eq!(
            evaluate("LEFT('ABCDEFG', 4)", &none),
            Ok(Value::String("ABCD".into()))
        );
        assert_eq!(
            evaluate("RIGHT('ABCDEFG', 4)", &none),
            Ok(Value::String("DEFG".into()))
        );
        assert_eq!(
            evaluate("MID('ABCDEFG', 4, 2)", &none),
            Ok(Value::String("DE".into()))
        );
        assert_eq!(evaluate("LEN('日本語')", &none), Ok(Value::Number(3.0)));
        assert_eq!(
            evaluate("FIND('DE', 'ABCDEFG')", &none),
            Ok(Value::Number(4.0))
        );
        assert_eq!(evaluate("FIND('X', 'ABCDEFG')", &none), Ok(Value::Null));
        assert_eq!(
            evaluate("SUBSTITUTE('ABCDEFG', 'ABC', 'x')", &none),
            Ok(Value::String("xDEFG".into()))
        );
        assert_eq!(
            evaluate("CONTAINS('app', 'apple')", &none),
            Ok(Value::Bool(true))
        );
        assert!(matches!(
            evaluate("LEFT('abc', -1)", &none),
            Err(DentakuError::TypeError(_))
        ));
    }

    #[test]
    fn arrays_objects_indexing_and_member_access() {
        let none = HashMap::new();
        assert_eq!(
            evaluate("{10, 20, 30}", &none),
            Ok(Value::Array(vec![
                Value::Number(10.0),
                Value::Number(20.0),
                Value::Number(30.0)
            ]))
        );
        assert_eq!(evaluate("{10, 20, 30}[0]", &none), Ok(Value::Number(10.0)));
        assert_eq!(evaluate("{10, 20, 30}[-1]", &none), Ok(Value::Number(30.0)));
        assert_eq!(
            evaluate("{1} + {2}", &none),
            Ok(Value::Array(vec![Value::Number(1.0), Value::Number(2.0)]))
        );
        let env = vars(&[
            (
                "users",
                Value::Array(vec![
                    object(&[
                        ("name", Value::String("Ann".into())),
                        ("age", Value::Number(20.0)),
                    ]),
                    object(&[
                        ("name", Value::String("Bob".into())),
                        ("age", Value::Number(21.0)),
                    ]),
                ]),
            ),
            (
                "h",
                Value::Array(vec![object(&[
                    ("a.b", Value::Number(1.0)),
                    ("age", Value::Number(30.0)),
                ])]),
            ),
        ]);
        assert_eq!(
            evaluate("users[0].name", &env),
            Ok(Value::String("Ann".into()))
        );
        assert_eq!(
            evaluate("FILTER(users, u, u.age > 20)[0].age", &env),
            Ok(Value::Number(21.0))
        );
        assert_eq!(evaluate("h[0].age", &env), Ok(Value::Number(30.0)));
        assert_eq!(evaluate("h[0]['a.b']", &env), Ok(Value::Number(1.0)));
        assert_eq!(
            evaluate("FILTER(users, u, u.age > 99)[0].name", &env),
            Ok(Value::Null)
        );
        assert!(matches!(
            evaluate("users[0].missing", &env),
            Err(DentakuError::TypeError(_))
        ));
        assert!(matches!(
            evaluate("users[0].name.x", &env),
            Err(DentakuError::TypeError(_))
        ));
    }

    #[test]
    fn collection_functions_and_case() {
        let none = HashMap::new();
        assert_eq!(
            evaluate("MAP({1, 2, 3}, x, x ^ 3)", &none),
            Ok(Value::Array(vec![
                Value::Number(1.0),
                Value::Number(8.0),
                Value::Number(27.0)
            ]))
        );
        assert_eq!(
            evaluate("FILTER({1, 2, 3, 4}, x, x % 2 = 0)", &none),
            Ok(Value::Array(vec![Value::Number(2.0), Value::Number(4.0)]))
        );
        assert_eq!(
            evaluate("ALL({1, 2, 3}, x, x > 0)", &none),
            Ok(Value::Bool(true))
        );
        assert_eq!(
            evaluate("ANY({1, 2, 3}, x, x > 2)", &none),
            Ok(Value::Bool(true))
        );
        assert_eq!(
            evaluate("REDUCE({1, 2, 3, 4}, acc, x, acc + x, 0)", &none),
            Ok(Value::Number(10.0))
        );
        assert_eq!(
            evaluate(
                "REDUCE({1, 2, 3}, acc, x, IF(acc = null, x, acc + x))",
                &none
            ),
            Ok(Value::Number(6.0))
        );
        assert_eq!(
            evaluate("REDUCE({1, 2, 3}, acc, x, acc + x, 10)", &none),
            Ok(Value::Number(16.0))
        );
        assert_eq!(
            evaluate("REDUCE({}, acc, x, acc + x)", &none),
            Ok(Value::Null)
        );
        assert!(matches!(
            evaluate("REDUCE({1, 2, 3}, acc, x, acc + x)", &none),
            Err(DentakuError::TypeError(_))
        ));
        let env = vars(&[(
            "users",
            Value::Array(vec![
                object(&[
                    ("name", Value::String("Bob".into())),
                    ("age", Value::Number(44.0)),
                ]),
                object(&[
                    ("name", Value::String("Jane".into())),
                    ("age", Value::Number(27.0)),
                ]),
            ]),
        )]);
        assert_eq!(
            evaluate("PLUCK(users, age)", &env),
            Ok(Value::Array(vec![Value::Number(44.0), Value::Number(27.0)]))
        );
        assert_eq!(
            evaluate("PLUCK(users, missing, -1)", &env),
            Ok(Value::Array(vec![Value::Number(-1.0), Value::Number(-1.0)]))
        );
        assert_eq!(
            evaluate(
                "CASE 'banana' WHEN 'apple' THEN 1 WHEN 'banana' THEN 2 ELSE 3 END",
                &none
            ),
            Ok(Value::Number(2.0))
        );
        assert_eq!(
            evaluate("CASE 4 WHEN 1 THEN 'a' WHEN 2 THEN 'b' ELSE 'c' END", &none),
            Ok(Value::String("c".into()))
        );
        assert!(matches!(
            evaluate("CASE 4 WHEN 1 THEN 'a' END", &none),
            Err(DentakuError::TypeError(_))
        ));
        assert_eq!(
            evaluate("SWITCH('banana', 'apple', 1, 'banana', 2, 3)", &none),
            Ok(Value::Number(2.0))
        );
        assert_eq!(
            evaluate("SWITCH(4, 1, 'a', 2, 'b', 'c')", &none),
            Ok(Value::String("c".into()))
        );
    }

    #[test]
    fn dates_durations_and_comments() {
        let none = HashMap::new();
        assert_eq!(
            evaluate("2020-01-01 + 3", &none),
            Ok(Value::DateTime(DateTimeValue::new(2020, 1, 4).unwrap()))
        );
        assert_eq!(
            evaluate("2020-01-01 + DURATION(1, month)", &none),
            Ok(Value::DateTime(DateTimeValue::new(2020, 2, 1).unwrap()))
        );
        assert_eq!(
            evaluate("2020-01-31 + DURATION(1, month)", &none),
            Ok(Value::DateTime(DateTimeValue::new(2020, 2, 29).unwrap()))
        );
        assert_eq!(
            evaluate("2020-03-01 - 2020-02-01", &none),
            Ok(Value::Number(29.0))
        );
        assert!(matches!(
            evaluate("DURATION(1, foo)", &none),
            Err(DentakuError::TypeError(_))
        ));
        assert_eq!(
            evaluate_number(
                "kiwi + 5 /* comment */",
                &vars(&[("kiwi", Value::Number(2.0))])
            )
            .unwrap(),
            7.0
        );
        assert_eq!(
            evaluate("20-1-1", &none),
            Ok(Value::DateTime(DateTimeValue::new(2020, 1, 1).unwrap()))
        );
    }

    #[test]
    fn math_functions() {
        let none = HashMap::new();
        assert_eq!(evaluate_number("cbrt(8)", &none).unwrap(), 2.0);
        assert!((evaluate_number("log(81, 3)", &none).unwrap() - 4.0).abs() < 1e-12);
        assert!((evaluate_number("log10(1000)", &none).unwrap() - 3.0).abs() < 1e-12);
        assert!((evaluate_number("hypot(3, 4)", &none).unwrap() - 5.0).abs() < 1e-12);
        assert!((evaluate_number("gamma(5)", &none).unwrap() - 24.0).abs() < 1e-9);
        assert_eq!(
            evaluate("frexp(8)", &none),
            Ok(Value::Array(vec![Value::Number(0.5), Value::Number(4.0)]))
        );
        assert_eq!(evaluate_number("ldexp(0.5, 4)", &none).unwrap(), 8.0);
        assert!((evaluate_number("erf(0)", &none).unwrap()).abs() < 1e-12);
        assert!((evaluate_number("erf(1)", &none).unwrap() - 0.842_700_79).abs() < 1e-6);
        assert_eq!(
            evaluate("lgamma(1)", &none),
            Ok(Value::Array(vec![Value::Number(0.0), Value::Number(1.0)]))
        );
        assert_eq!(
            evaluate_number("intercept({1,2,3,4,5}, {3,4,6,7,9})", &none).unwrap(),
            1.3
        );
    }

    #[test]
    fn calculator_memory_formulas_and_identifiers() {
        let mut calculator = Calculator::new();
        calculator.store("peaches", Value::Number(15.0));
        assert_eq!(
            calculator
                .evaluate_number("peaches - 5", &HashMap::new())
                .unwrap(),
            10.0
        );
        calculator.store_formula("area", "length * width").unwrap();
        assert_eq!(
            calculator
                .evaluate_number(
                    "area",
                    &vars(&[
                        ("length", Value::Number(5.0)),
                        ("width", Value::Number(5.0))
                    ])
                )
                .unwrap(),
            25.0
        );
        assert_eq!(
            calculator.identifiers("IF(x > 5, y, z)").unwrap(),
            vec!["x", "y", "z"]
        );
        assert_eq!(
            calculator
                .dependencies("IF(x > 5, y, z)", &vars(&[("x", Value::Number(7.0))]))
                .unwrap(),
            vec!["y"]
        );
        assert_eq!(
            calculator
                .dependencies("MAP(users, u, u.age + bonus)", &HashMap::new())
                .unwrap(),
            vec!["users", "bonus"]
        );
        assert_eq!(
            calculator
                .dependencies("a OR b", &vars(&[("a", Value::Bool(true))]))
                .unwrap(),
            Vec::<String>::new()
        );
        assert_eq!(
            calculator
                .dependencies("a AND false", &HashMap::new())
                .unwrap(),
            Vec::<String>::new()
        );
        assert_eq!(
            calculator
                .dependencies("a OR true", &HashMap::new())
                .unwrap(),
            Vec::<String>::new()
        );
        assert_eq!(
            calculator.evaluate("a AND false", &HashMap::new()).unwrap(),
            Value::Bool(false)
        );
        assert_eq!(
            calculator.evaluate("a OR true", &HashMap::new()).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(calculator.identifiers("a + a * a").unwrap(), vec!["a"]);
    }

    #[test]
    fn calculator_custom_functions_and_solve() {
        let mut calculator = Calculator::new();
        calculator.add_function_with_arity("pow", FunctionType::Numeric, 2, Some(2), |args| {
            let base = args[0].as_number().unwrap_or(0.0);
            let exponent = args[1].as_number().unwrap_or(0.0);
            Ok(Value::Number(base.powf(exponent)))
        });
        assert_eq!(
            calculator
                .evaluate_number("POW(2, 3)", &HashMap::new())
                .unwrap(),
            8.0
        );
        let mut formulas = HashMap::new();
        formulas.insert("income_taxes".to_string(), "annual_income / 5".to_string());
        formulas.insert(
            "annual_income".to_string(),
            "monthly_income * 12".to_string(),
        );
        calculator.store("monthly_income", Value::Number(50.0));
        let solved = calculator.solve(&formulas).unwrap();
        let map: HashMap<String, Value> = solved.into_iter().collect();
        assert_eq!(map.get("annual_income"), Some(&Value::Number(600.0)));
        assert_eq!(map.get("income_taxes"), Some(&Value::Number(120.0)));

        let mut cycle = HashMap::new();
        cycle.insert("a".to_string(), "b".to_string());
        cycle.insert("b".to_string(), "a".to_string());
        assert!(matches!(
            calculator.solve(&cycle),
            Err(DentakuError::CyclicDependency(_))
        ));
    }

    #[test]
    fn tokenizer_and_parser_public_api() {
        let tokens = tokenize("Kiwi + 5", &TokenizeOptions::default()).unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Identifier("Kiwi".into()));
        assert_eq!(tokens[1].kind, TokenKind::Plus);
        assert_eq!(tokens[2].kind, TokenKind::Number(5.0));
        let tokens = tokenize("rrround(8.2)", &{
            let mut options = TokenizeOptions::default();
            options
                .aliases
                .insert("round".to_string(), vec!["rrround".to_string()]);
            options
        })
        .unwrap();
        assert!(matches!(&tokens[0].kind, TokenKind::Function(name) if name == "round"));
        let mut calculator_options = CalculatorOptions::default();
        calculator_options
            .aliases
            .insert("round".to_string(), vec!["rrround".to_string()]);
        let alias_calculator = Calculator::with_options(calculator_options);
        assert_eq!(
            alias_calculator
                .evaluate_number("rrround(8.2)", &HashMap::new())
                .unwrap(),
            8.0
        );
        let ast = parse("x + y").unwrap();
        assert_eq!(ast.identifiers(), vec!["x", "y"]);
        assert_eq!(
            ast.evaluate(&vars(&[
                ("x", Value::Number(1.0)),
                ("y", Value::Number(2.0))
            ]))
            .unwrap(),
            Value::Number(3.0)
        );
        assert!(matches!(
            parse("CASE a WHEN 'one' THEN 1"),
            Err(DentakuError::Parse { .. })
        ));
        assert!(matches!(
            parse("CASE a when 'one' then end"),
            Err(DentakuError::Parse { .. })
        ));
        assert!(tokenize("(5+3", &TokenizeOptions::default()).is_err());
        assert!(tokenize(")", &TokenizeOptions::default()).is_err());
        assert_eq!(
            evaluate("count() + count()", &HashMap::new()).unwrap(),
            Value::Number(0.0)
        );
        assert_eq!(
            evaluate(
                "CASE a % 5 WHEN 0 THEN a ELSE b END",
                &vars(&[("a", Value::Number(10.0)), ("b", Value::Number(1.0))])
            )
            .unwrap(),
            Value::Number(10.0)
        );
        let nested = "CASE x WHEN 1 THEN CASE Y WHEN 'A' THEN 2 WHEN 'B' THEN 3 END END";
        let options = CalculatorOptions {
            case_sensitive: true,
            ..CalculatorOptions::default()
        };
        let calculator = Calculator::with_options(options);
        assert_eq!(
            calculator
                .evaluate(
                    nested,
                    &vars(&[
                        ("x", Value::Number(1.0)),
                        ("Y", Value::String("B".into())),
                        ("y", Value::String("A".into())),
                    ])
                )
                .unwrap(),
            Value::Number(3.0)
        );
        let nested_lower =
            "CASE fruit WHEN 'banana' THEN CASE quantity WHEN 1 THEN 2 WHEN 2 THEN 3 END END";
        assert_eq!(
            evaluate(
                nested_lower,
                &vars(&[
                    ("fruit", Value::String("banana".into())),
                    ("quantity", Value::Number(2.0))
                ])
            )
            .unwrap(),
            Value::Number(3.0)
        );
    }

    #[test]
    fn solve_orders_dependencies_and_uses_memory_seeds() {
        let mut calculator = Calculator::new();
        calculator.store("monthly_income", Value::Number(50.0));
        let mut formulas = HashMap::new();
        formulas.insert("income_taxes".into(), "annual_income / 5".into());
        formulas.insert("annual_income".into(), "monthly_income * 12".into());
        let solved: HashMap<String, Value> =
            calculator.solve(&formulas).unwrap().into_iter().collect();
        assert_eq!(solved["annual_income"], Value::Number(600.0));
        assert_eq!(solved["income_taxes"], Value::Number(120.0));

        // A stored value breaks a cycle, while unrelated hidden edges still
        // determine evaluation order.
        let mut calculator = Calculator::new();
        calculator.store("x", Value::Number(5.0));
        let mut formulas = HashMap::new();
        formulas.insert("x".into(), "y + 3".into());
        formulas.insert("y".into(), "x * 2".into());
        let solved: HashMap<String, Value> =
            calculator.solve(&formulas).unwrap().into_iter().collect();
        assert_eq!(solved["y"], Value::Number(10.0));
        assert_eq!(solved["x"], Value::Number(13.0));

        let mut calculator = Calculator::new();
        calculator.store("y", Value::Number(3.0));
        let solved: HashMap<String, Value> =
            calculator.solve(&formulas).unwrap().into_iter().collect();
        assert_eq!(solved["x"], Value::Number(6.0));
        assert_eq!(solved["y"], Value::Number(12.0));

        let mut calculator = Calculator::new();
        calculator.store("discount", Value::Number(20.0));
        calculator.store("foo", Value::Number(20.0));
        let mut formulas = HashMap::new();
        formulas.insert("discount".into(), "foo + 30".into());
        formulas.insert(
            "discount_not_applicable".into(),
            "IF(discount > 30, true, false)".into(),
        );
        let solved: HashMap<String, Value> =
            calculator.solve(&formulas).unwrap().into_iter().collect();
        assert_eq!(solved["discount"], Value::Number(50.0));
        assert_eq!(solved["discount_not_applicable"], Value::Bool(true));

        // A hidden cycle is dropped as a whole, while unrelated hidden edges
        // still order d before z.
        let mut calculator = Calculator::new();
        calculator.store("x", Value::Number(5.0));
        calculator.store("y", Value::Number(3.0));
        calculator.store("d", Value::Number(20.0));
        calculator.store("foo", Value::Number(1.0));
        let mut formulas = HashMap::new();
        for (key, expression) in [
            ("z", "d + 1"),
            ("x", "y + 3"),
            ("y", "x * 2"),
            ("d", "foo + 1"),
        ] {
            formulas.insert(key.into(), expression.into());
        }
        let solved: HashMap<String, Value> =
            calculator.solve(&formulas).unwrap().into_iter().collect();
        assert_eq!(solved["z"], Value::Number(3.0));
        assert_eq!(solved["x"], Value::Number(6.0));
        assert_eq!(solved["y"], Value::Number(12.0));
        assert_eq!(solved["d"], Value::Number(2.0));
    }

    #[test]
    fn volatile_functions_and_identifiers() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Arc;
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let mut calculator = Calculator::new();
        calculator.add_volatile_function("tick", FunctionType::Numeric, 0, Some(0), move |_| {
            counter.fetch_add(1, Ordering::SeqCst);
            Ok(Value::Number(1.0))
        });
        assert_eq!(
            calculator.identifiers("IF(tick() > 0, a, b)").unwrap(),
            vec!["a", "b"]
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert_eq!(
            calculator
                .dependencies("IF(tick() > 0, a, b)", &vars(&[("a", Value::Number(1.0))]))
                .unwrap(),
            vec!["b"]
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert!(calculator
            .evaluate("IF(tick() > 0, a, b)", &vars(&[("a", Value::Number(1.0))]))
            .is_err());
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert_eq!(
            calculator
                .evaluate(
                    "IF(tick() > 0, a, b)",
                    &vars(&[("a", Value::Number(1.0)), ("b", Value::Number(2.0))])
                )
                .unwrap(),
            Value::Number(1.0)
        );
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn custom_return_type_affects_arithmetic_validation() {
        let mut calculator = Calculator::new();
        calculator.add_function_with_arity("label", FunctionType::String, 1, Some(1), |_| {
            Ok(Value::String("item1".into()))
        });
        assert_eq!(
            calculator.evaluate("label(1)", &HashMap::new()).unwrap(),
            Value::String("item1".into())
        );
        assert_eq!(
            calculator
                .evaluate("label(1) = 'item1'", &HashMap::new())
                .unwrap(),
            Value::Bool(true)
        );
        assert!(matches!(
            calculator.evaluate("label(1) + 1", &HashMap::new()),
            Err(DentakuError::Parse { .. })
        ));
        let mut calculator = Calculator::new();
        calculator.add_function_with_arity("mislabeled", FunctionType::Numeric, 1, Some(1), |_| {
            Ok(Value::String("item1".into()))
        });
        assert!(matches!(
            calculator.evaluate("mislabeled(1) + 1", &HashMap::new()),
            Err(DentakuError::TypeError(_))
        ));
    }

    #[test]
    fn identifiers_digits_quotes_and_nested_data() {
        let mut calculator = Calculator::new();
        assert_eq!(
            calculator
                .evaluate_number("1foo * 2", &vars(&[("1foo", Value::Number(2.0))]))
                .unwrap(),
            4.0
        );
        assert_eq!(
            calculator
                .evaluate_number("fo1o * 2", &vars(&[("fo1o", Value::Number(4.0))]))
                .unwrap(),
            8.0
        );
        assert_eq!(
            calculator
                .evaluate_number("`foo1 bar` * 2", &vars(&[("foo1 bar", Value::Number(2.0))]))
                .unwrap(),
            4.0
        );
        calculator.store(
            "a",
            object(&[("basket", object(&[("of", Value::String("apples".into()))]))]),
        );
        assert_eq!(
            calculator.evaluate("a.basket.of", &HashMap::new()).unwrap(),
            Value::String("apples".into())
        );
        assert_eq!(
            calculator
                .evaluate("`a.basket.of`", &HashMap::new())
                .unwrap(),
            Value::String("apples".into())
        );
        assert_eq!(
            calculator.evaluate("`a.basket`", &HashMap::new()).unwrap(),
            object(&[("of", Value::String("apples".into()))])
        );
    }

    #[test]
    fn lenient_evaluation_and_optional_nil_access() {
        let calculator = Calculator::new();
        assert_eq!(
            calculator.evaluate_lenient("foo * 1.5", &HashMap::new()),
            None
        );
        assert_eq!(
            calculator.evaluate_lenient("IF(foo, 1, 2)", &vars(&[("foo", Value::Null)])),
            Some(Value::Number(2.0))
        );
        assert_eq!(
            calculator.evaluate_lenient("MAP({1, 2}, x, x + missing)", &HashMap::new()),
            Some(Value::Array(vec![Value::Null, Value::Null]))
        );
        assert_eq!(
            calculator
                .evaluate("a[0]", &vars(&[("a", Value::Null)]))
                .unwrap(),
            Value::Null
        );
        assert_eq!(
            calculator.evaluate_lenient("a[missing]", &vars(&[("a", Value::Null)])),
            Some(Value::Null)
        );
        assert!(calculator
            .evaluate("a[0]", &vars(&[("a", Value::Number(5.0))]))
            .is_err());
        assert!(calculator
            .evaluate(
                "a['one']",
                &vars(&[("a", Value::Array(vec![Value::Number(1.0)]))])
            )
            .is_err());
    }

    #[test]
    fn rounding_modes_and_negative_precision() {
        let none = HashMap::new();
        assert_eq!(
            evaluate_number("rounddown(1234.5, -1)", &none).unwrap(),
            1230.0
        );
        assert_eq!(
            evaluate_number("roundup(1234.5, -1)", &none).unwrap(),
            1240.0
        );
        assert_eq!(evaluate_number("round(1234.5, -1)", &none).unwrap(), 1230.0);
        assert_eq!(evaluate_number("roundup(7, -2)", &none).unwrap(), 100.0);
        assert_eq!(evaluate_number("roundup(-7, -2)", &none).unwrap(), 0.0);
        assert_eq!(evaluate_number("rounddown(7, -2)", &none).unwrap(), 0.0);
        assert_eq!(evaluate_number("rounddown(-7, -2)", &none).unwrap(), -100.0);
        assert_eq!(
            evaluate_number("rounddown(-7.5, -3)", &none).unwrap(),
            -1000.0
        );
        assert_eq!(evaluate_number("roundup(0.9999, 3)", &none).unwrap(), 1.0);
        assert_eq!(
            evaluate_number("rounddown(0.9999, 3)", &none).unwrap(),
            0.999
        );
    }

    #[test]
    fn raw_date_literals_can_be_disabled() {
        let options = CalculatorOptions {
            raw_date_literals: false,
            ..CalculatorOptions::default()
        };
        let calculator = Calculator::with_options(options);
        assert_eq!(
            calculator
                .evaluate_number("2020-01-01", &HashMap::new())
                .unwrap(),
            2018.0
        );
    }

    #[test]
    fn print_and_humanize_visitors() {
        let calculator = Calculator::new();
        let none = HashMap::new();
        assert_eq!(calculator.print("5+4").unwrap(), "5 + 4");
        assert_eq!(calculator.print("10 - (0 - 10)").unwrap(), "10 - (0 - 10)");
        assert_eq!(calculator.print("a XOR b").unwrap(), "a xor b");
        assert_eq!(calculator.print("!a AND NOT b").unwrap(), "not a and not b");
        assert_eq!(calculator.print("NOT NOT a").unwrap(), "not (not a)");
        assert_eq!(calculator.print("a[0].b.c + 1").unwrap(), "a[0].b.c + 1");
        assert_eq!(
            calculator.humanize("a >= 5", &none).unwrap(),
            "a is greater than or equal to 5"
        );
        assert_eq!(
            calculator.humanize("2 ^ 3", &none).unwrap(),
            "2 to the power of 3"
        );
        assert_eq!(
            calculator
                .humanize("IF(a > 0, \"yes\", \"no\")", &none)
                .unwrap(),
            "if a is greater than 0 then \"yes\" else \"no\""
        );
        assert_eq!(
            calculator
                .humanize(
                    "days >= min and days <= max",
                    &vars(&[("min", Value::Number(5.0)), ("max", Value::Number(20.0))])
                )
                .unwrap(),
            "days is greater than or equal to 5 and days is less than or equal to 20"
        );
        assert_eq!(
            calculator
                .humanize(
                    "CASE x WHEN 1 THEN \"one\" WHEN 2 THEN \"two\" ELSE \"other\" END",
                    &none
                )
                .unwrap(),
            "x case: when 1 then \"one\" when 2 then \"two\"; otherwise \"other\""
        );
        assert_eq!(
            calculator.humanize("MAP(items, x, x * 2)", &none).unwrap(),
            "for each x in items: x times 2"
        );
    }

    #[test]
    fn dependency_rules_errors_and_dotted_identifiers_match_dentaku() {
        let none = HashMap::new();
        assert_eq!(
            dependencies("NOT(z) / (foo % foo)", &none).unwrap(),
            vec!["z", "foo"]
        );
        assert_eq!(
            dependencies("(foo / 0) ^ (bar_1 = bar_1)", &none).unwrap(),
            vec!["foo", "bar_1"]
        );
        assert_eq!(
            dependencies("MAX(foo, (foo - 0))", &none).unwrap(),
            vec!["foo", "foo"]
        );
        assert_eq!(
            dependencies("((1.5 = foo) > SUM(z, foo))", &none).unwrap(),
            vec!["foo", "z"]
        );
        assert_eq!(
            dependencies("(NOT(a.b) > a.b)", &none).unwrap(),
            vec!["a.b"]
        );
        assert_eq!(identifiers("MAX(foo, (foo - 0))").unwrap(), vec!["foo"]);
        assert_eq!(identifiers(".leading + 1").unwrap(), vec![".leading"]);
        assert_eq!(identifiers("a..b").unwrap(), vec!["a..b"]);
        assert!(matches!(
            dependencies("DURATION(2, foo) + 2020-01-01", &none),
            Err(DentakuError::Parse { .. })
        ));
        assert_eq!(
            dependencies("DURATION(2, 3)", &none).unwrap(),
            Vec::<String>::new()
        );
        assert_eq!(identifiers("DURATION(2, 3)").unwrap(), Vec::<String>::new());
        assert!(matches!(
            evaluate("DURATION(2, 3)", &none),
            Err(DentakuError::NoMethod { .. })
        ));
        assert!(matches!(
            evaluate("\"abc", &none),
            Err(DentakuError::Tokenizer { .. })
        ));
    }
}
