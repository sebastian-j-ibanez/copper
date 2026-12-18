// Copyright (c) 2025 Sebastian Ibanez
// Author: Sebastian Ibanez
// Created: 2025-07-11

//! Unit test module.
//!
//! The conformance cases target Copper's full R7RS-small profile, including the
//! standard optional libraries, exact rationals, complex numbers, and NaNs/infinities.
//! Tests named test_copper_* exercise Copper-specific diagnostics or extensions.

#![cfg(test)]

use crate::types::Expr;

fn evaluate(expression: &str) -> Expr {
    crate::parser::parse_and_eval(expression.to_string(), crate::env::Env::standard_env())
        .unwrap_or_else(|error| panic!("{expression}: {error}"))
}

// These fixtures use exact integers/fractions or exactly representable decimal
// floats. Check the value and exactness independently of Scheme's eqv? and printer.
fn assert_scheme_number(expression: &str, expected: &str) {
    use crate::types::{Number, number::IntVariant};
    use num_rational::BigRational;

    let result = evaluate(expression);
    let exact = match result {
        Expr::Number(Number::Int(IntVariant::Small(n))) => BigRational::from_integer(n.into()),
        Expr::Number(Number::Int(IntVariant::Big(n))) => BigRational::from_integer(n),
        Expr::Number(Number::Rational(r)) => BigRational::new((*r.numer()).into(), (*r.denom()).into()),
        Expr::Number(Number::Float(n)) if expected.contains('.') => {
            assert_eq!(n, expected.parse::<f64>().unwrap(), "{expression}");
            return;
        }
        _ => panic!("{expression}: expected {expected}, got {result:?}"),
    };
    assert!(!expected.contains('.'), "{expression}: expected inexact {expected}, got {exact}");
    assert_eq!(exact, expected.parse::<BigRational>().unwrap(), "{expression}");
}

fn assert_scheme_boolean(expression: &str, expected: bool) {
    let result = evaluate(expression);
    assert!(matches!(result, Expr::Boolean(b) if b == expected),
            "{expression}: expected {expected}, got {result:?}");
}

fn assert_scheme_string(expression: &str, expected: &str) {
    let result = evaluate(expression);
    assert!(matches!(&result, Expr::String(s) if s == expected),
            "{expression}: expected string {expected:?}, got {result:?}");
}

fn assert_scheme_symbol(expression: &str, expected: &str) {
    let result = evaluate(expression);
    assert!(matches!(&result, Expr::Symbol(s) if s == expected),
            "{expression}: expected symbol {expected}, got {result:?}");
}

fn assert_copper_rendering(expression: &str, expected: &str) {
    assert_eq!(evaluate(expression).to_string(), expected, "{expression}");
}

fn r7rs_check(expression: &str, expected: &str) -> String {
    format!("(equal? {}\n (quote {}))", expression, expected)
}

fn eval_test_program(source: &str, env: crate::env::EnvRef) -> crate::types::Result {
    use crate::parser::{eval, parse, tokenize};
    use crate::types::Expr;

    // Drive the production reader and evaluator through every top-level form.
    let tokens = tokenize(source.to_string());
    let mut remaining = tokens.as_slice();
    let mut result = Expr::Void();
    while !remaining.is_empty() {
        let (datum, next) = parse(remaining)?;
        assert!(next.len() < remaining.len(), "the reader did not consume a datum");
        result = eval(&datum, env.clone())?;
        remaining = next;
    }
    Ok(result)
}

fn assert_copper_r7rs(libraries: &str, expression: &str, expected: &str) {
    use crate::{env::Env, types::Expr};

    let (check, expected_boolean) = match expected {
        "#t" => (expression.to_string(), true),
        "#f" => (expression.to_string(), false),
        _ => (r7rs_check(expression, expected), true),
    };
    let program = format!("(import (scheme base) {})\n{}", libraries, check);
    let result = eval_test_program(&program, Env::new())
        .unwrap_or_else(|error| panic!("Scheme error in {}: {:?}", expression, error));
    assert!(
        matches!(result, Expr::Boolean(value) if value == expected_boolean),
        "{} should produce {}",
        expression,
        expected
    );
}

macro_rules! r7rs_cases {
    ($group:ident, $libraries:literal {
        $($name:ident: $expression:literal => $expected:literal),+ $(,)?
    }) => {
        mod $group {
            $(
                #[test]
                fn $name() {
                    super::assert_copper_r7rs($libraries, $expression, $expected);
                }
            )+
        }
    };
}

macro_rules! copper_cases {
    ($($name:ident => $check:ident { $($expression:expr => $expected:expr),+ $(,)? })+) => {
        $(
            #[test]
            fn $name() {
                $($check($expression, $expected);)+
            }
        )+
    };
}

#[test]
fn test_define_binding() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define thing 10)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("thing".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "10");
}

#[test]
fn test_define_lambda_implicit_multiple_body_expressions() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval(
        "(define (do-stuff x) (set! x (+ x 1)) (set! x (* x 2)) x)".to_string(),
        env.clone(),
    )
    .unwrap();
    let result = parse_and_eval("(do-stuff 10)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "22");
}

#[test]
fn test_define_lambda_explicit_multiple_body_expressions() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval(
        "(define do-stuff (lambda (x) (set! x (+ x 1)) (set! x (* x 2)) x))".to_string(),
        env.clone(),
    )
    .unwrap();
    let result = parse_and_eval("(do-stuff 10)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "22");
}

#[test]
fn test_define_with_internal_define() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval(
        "(define (my-reverse ls) \
           (define (my-reverse-inner ls acc) \
             (if (null? ls) acc \
                 (my-reverse-inner (cdr ls) (cons (car ls) acc)))) \
           (my-reverse-inner ls '()))"
            .to_string(),
        env.clone(),
    )
    .unwrap();
    let result = parse_and_eval("(my-reverse '(1 2 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(3 2 1)");
}

// Let bindings

#[test]
fn test_let_shadows_outer_binding() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 100)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(let ((x 1)) x)".to_string(), env.clone()).unwrap();
    assert_eq!(result.to_string(), "1");
    // outer binding unchanged
    let outer = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(outer.to_string(), "100");
}

#[test]
fn test_copper_let_missing_body_errors() {
    r7rs_diagnostics::assert_diagnosed("(let ((x 5)) x)", "(let ((x 5)))");
}

#[test]
fn test_copper_let_ill_formed_binding_errors() {
    r7rs_diagnostics::assert_diagnosed("(let ((x 5)) 5)", "(let (x) 5)");
}

// Let* bindings

#[test]
fn test_let_star_shadows_outer_binding() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 100)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(let* ((x 1)) x)".to_string(), env.clone()).unwrap();
    assert_eq!(result.to_string(), "1");
    let outer = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(outer.to_string(), "100");
}

#[test]
fn test_let_star_uses_outer_env() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define a 10)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(let* ((x a) (y (+ x 5))) y)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "15");
}

#[test]
fn test_copper_let_star_missing_body_errors() {
    r7rs_diagnostics::assert_diagnosed("(let* ((x 5)) x)", "(let* ((x 5)))");
}

#[test]
fn test_copper_let_star_ill_formed_binding_errors() {
    r7rs_diagnostics::assert_diagnosed("(let* ((x 5)) 5)", "(let* (x) 5)");
}

// Letrec bindings

#[test]
fn test_letrec_shadows_outer_binding() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 100)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(letrec ((x 1)) x)".to_string(), env.clone()).unwrap();
    assert_eq!(result.to_string(), "1");
    let outer = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(outer.to_string(), "100");
}

#[test]
fn test_copper_letrec_missing_body_errors() {
    r7rs_diagnostics::assert_diagnosed("(letrec ((x 5)) x)", "(letrec ((x 5)))");
}

#[test]
fn test_copper_letrec_ill_formed_binding_errors() {
    r7rs_diagnostics::assert_diagnosed("(letrec ((x 5)) 5)", "(letrec (x) 5)");
}

// Letrec* bindings

#[test]
fn test_letrec_star_shadows_outer_binding() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 100)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(letrec* ((x 1)) x)".to_string(), env.clone()).unwrap();
    assert_eq!(result.to_string(), "1");
    let outer = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(outer.to_string(), "100");
}

#[test]
fn test_copper_letrec_star_missing_body_errors() {
    r7rs_diagnostics::assert_diagnosed("(letrec* ((x 5)) x)", "(letrec* ((x 5)))");
}

#[test]
fn test_copper_letrec_star_ill_formed_binding_errors() {
    r7rs_diagnostics::assert_diagnosed("(letrec* ((x 5)) 5)", "(letrec* (x) 5)");
}

#[test]
fn test_new_list_empty() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    let result = parse_and_eval("(list)".to_string(), env).unwrap();
    assert!(matches!(result, Expr::Null));
}

// I/O Functions

#[test]
fn test_display_writes_unquoted_string() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    parse_and_eval(r#"(define p (open-output-string))"#.to_string(), env.clone()).unwrap();
    parse_and_eval(r#"(display "hello" p)"#.to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(get-output-string p)".to_string(), env).unwrap();
    assert!(matches!(result, Expr::String(_)));
    assert_eq!(result.formatted(), "hello");
}

#[test]
fn test_newline_writes_end_of_line() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let source = r#"(let ((out (open-output-string)))
                       (write-char #\a out)
                       (newline out)
                       (write-char #\b out)
                       (let* ((in (open-input-string (get-output-string out)))
                              (first (read-line in))
                              (second (read-line in)))
                         (equal? (list first second) '("a" "b"))))"#;
    let result = parse_and_eval(source.to_string(), Env::standard_env()).unwrap();
    assert!(matches!(result, Expr::Boolean(true)));
}

#[test]
fn test_string_constructor_returns_a_string_at_each_arity() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};

    for (source, expected) in [("(string)", ""), (r#"(string #\a)"#, "a"),
        (r#"(string #\a #\b #\c)"#, "abc")] {
        let result = parse_and_eval(source.to_string(), Env::standard_env()).unwrap();
        assert!(
            matches!(result, Expr::String(ref actual) if actual == expected),
            "{} should return the string {:?}, got {:?}",
            source,
            expected,
            result
        );
    }
}

// Conversion Functions

#[test]
fn test_number_to_string() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};

    for (number, radix) in [(13, 2), (15, 8), (42, 10), (26, 16)] {
        let source = format!("(number->string {} {})", number, radix);
        let result = parse_and_eval(source.clone(), Env::standard_env()).unwrap();
        let Expr::String(text) = result else {
            panic!("{} should return a string", source);
        };
        let lowercase = text.to_ascii_lowercase();
        for prefix in ["#b", "#o", "#d", "#x"] {
            assert!(!lowercase.contains(prefix), "{} emitted a radix prefix: {}", source, text);
        }
        assert_scheme_number(
            &format!("(string->number {:?} {})", text, radix),
            &number.to_string(),
        );
    }
}

#[test]
fn test_symbol_to_string() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    let result = parse_and_eval("(symbol->string 'foo)".to_string(), env).unwrap();
    assert!(matches!(result, Expr::String(_)));
    assert_eq!(result.formatted(), "foo");
}

#[test]
fn test_string_to_list_empty() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    let result = parse_and_eval("(string->list \"\")".to_string(), env).unwrap();
    assert!(matches!(result, Expr::Null));
}

#[test]
fn test_list_to_string() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    let result = parse_and_eval("(list->string (list #\\h #\\i))".to_string(), env).unwrap();
    assert!(matches!(result, Expr::String(_)));
    assert_eq!(result.formatted(), "hi");
}

// NOTE: R7RS 6.7/6.8 define list->string and list->vector with a *single* list
// argument — they take no start/end. Copper's start/end variants are non-standard, so
// the tests for them were removed (see docs/test-audit.md, "Blocked / flagged").

#[test]
fn test_vector_to_string() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result =
        parse_and_eval("(vector->string (vector #\\a #\\b #\\c))".to_string(), env).unwrap();
    assert_eq!(result.formatted(), "abc");
}

// Predicate Functions

#[test]
fn test_char_alphabetic() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(char-alphabetic? #\\a)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_char_numeric() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(char-numeric? #\\5)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_char_whitespace() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(char-whitespace? #\\space)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_char_uppercase() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(char-upper-case? #\\A)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_char_lowercase() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(char-lower-case? #\\a)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_pair_get_element() {
    use crate::types::{Expr, Pair};
    let pair = Pair::cons((Expr::Boolean(true), Expr::Boolean(false)));
    let result = pair.get(0).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_list_get_first_element() {
    use crate::types::{Expr, Number, Pair};
    let pair = Pair::cons((
        Expr::Number(Number::from_i64(0)),
        Expr::Pair(Pair::cons((Expr::Number(Number::from_i64(1)), Expr::Null))),
    ));
    // get(0) returns the car
    let result = pair.get(0).unwrap();
    assert_eq!(result.to_string(), "0");
}

#[test]
fn test_create_list() {
    use crate::types::{Expr, Number, Pair};
    let expr = [
        Expr::Number(Number::from_i64(0)),
        Expr::Number(Number::from_i64(1)),
        Expr::Number(Number::from_i64(2)),
    ];
    let list = Pair::list(&expr);
    assert!(matches!(list, Expr::Pair(_)));
}

#[test]
fn test_empty_list_format() {
    use crate::types::{Expr, Pair};
    let empty = Pair::list(&[]);
    assert_eq!(format!("{}", empty), "()");
    assert!(matches!(empty, Expr::Null));
}

#[test]
fn test_make_parameter_with_list() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"((make-parameter (list 1 2 3)))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(1 2 3)");
}

#[test]
fn test_copper_parameter_predicate_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(parameter? (make-parameter 5))".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "#t");
}

#[test]
fn test_copper_parameter_predicate_false_number() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(parameter? 42)".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "#f");
}

#[test]
fn test_copper_parameter_predicate_false_procedure() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(parameter? +)".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "#f");
}

#[test]
fn test_parameter_get_value() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p (make-parameter 42))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(p)".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "42");
}

#[test]
fn test_parameter_get_string_value() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval(
        "(define p (make-parameter \"hello\"))".to_string(),
        env.clone(),
    )
    .unwrap();
    let result = parse_and_eval("(p)".to_string(), env);
    assert_eq!(result.unwrap().formatted(), "hello");
}

#[test]
fn test_copper_parameter_set_value() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p (make-parameter 10))".to_string(), env.clone()).unwrap();
    parse_and_eval("(p 20)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(p)".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "20");
}

#[test]
fn test_copper_parameter_set_different_type() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p (make-parameter 10))".to_string(), env.clone()).unwrap();
    parse_and_eval("(p \"now a string\")".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(p)".to_string(), env);
    assert_eq!(result.unwrap().formatted(), "now a string");
}

#[test]
fn test_make_parameter_with_converter() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // Converter doubles the value
    parse_and_eval(
        "(define p (make-parameter 5 (lambda (x) (* x 2))))".to_string(),
        env.clone(),
    )
    .unwrap();
    let result = parse_and_eval("(p)".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "10");
}

#[test]
fn test_copper_parameter_converter_on_set() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval(
        "(define p (make-parameter 5 (lambda (x) (* x 2))))".to_string(),
        env.clone(),
    )
    .unwrap();
    parse_and_eval("(p 10)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(p)".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "20");
}

#[test]
fn test_parameter_converter_string_to_upper() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval(
        "(define p (make-parameter \"hello\" string-upcase))".to_string(),
        env.clone(),
    )
    .unwrap();
    let result = parse_and_eval("(p)".to_string(), env);
    assert_eq!(result.unwrap().formatted(), "HELLO");
}

#[test]
fn test_parameterize_basic() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p (make-parameter 10))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(parameterize ((p 20)) (p))".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "20");
}

#[test]
fn test_parameterize_restores_value() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p (make-parameter 10))".to_string(), env.clone()).unwrap();
    parse_and_eval("(parameterize ((p 20)) (p))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(p)".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "10");
}

#[test]
fn test_parameterize_multiple_bindings() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval(r#"(define p1 (make-parameter 1))"#.to_string(), env.clone()).unwrap();
    parse_and_eval(r#"(define p2 (make-parameter 2))"#.to_string(), env.clone()).unwrap();
    let result = parse_and_eval(
        r#"(parameterize ((p1 10) (p2 20)) (list (p1) (p2)))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(10 20)");
}

#[test]
fn test_parameterize_multiple_bindings_restore() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval(r#"(define p1 (make-parameter 1))"#.to_string(), env.clone()).unwrap();
    parse_and_eval(r#"(define p2 (make-parameter 2))"#.to_string(), env.clone()).unwrap();
    parse_and_eval(r#"(parameterize ((p1 10) (p2 20)) (list (p1) (p2)))"#.to_string(), env.clone()).unwrap();
    let result = parse_and_eval(
        r#"(list (p1) (p2))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(1 2)");
}

#[test]
fn test_parameterize_nested_restore_inner() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p (make-parameter 1))".to_string(), env.clone()).unwrap();

    let inner_result = parse_and_eval(
        "(parameterize ((p 10)) (parameterize ((p 100)) (p)))".to_string(),
        env.clone(),
    );
    assert_eq!(inner_result.unwrap().to_string(), "100");

    let outer_result = parse_and_eval(
        "(parameterize ((p 10)) (parameterize ((p 100)) (+ 0 0)) (p))".to_string(),
        env.clone(),
    );
    assert_eq!(outer_result.unwrap().to_string(), "10");

    let original_result = parse_and_eval("(p)".to_string(), env);
    assert_eq!(original_result.unwrap().to_string(), "1");
}

#[test]
fn test_parameterize_with_converter() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval(
        "(define p (make-parameter 5 (lambda (x) (* x 2))))".to_string(),
        env.clone(),
    )
    .unwrap();
    let result = parse_and_eval("(parameterize ((p 10)) (p))".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "20");
}

#[test]
fn test_parameterize_empty_bindings() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(parameterize () (+ 1 2))".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "3");
}

#[test]
fn test_parameterize_multiple_body_exprs() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval(r#"(define p (make-parameter 0))"#.to_string(), env.clone()).unwrap();
    let result = parse_and_eval(
        r#"(let ((observed 0)) (parameterize ((p 10)) (set! observed (p)) (+ observed 5)))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "15");
}

#[test]
fn test_copper_parameter_set_in_lambda() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p (make-parameter 10))".to_string(), env.clone()).unwrap();
    parse_and_eval("(define set-p (lambda (v) (p v)))".to_string(), env.clone()).unwrap();
    parse_and_eval("(set-p 99)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(p)".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "99");
}

#[test]
fn test_copper_make_parameter_wrong_args() {
    r7rs_diagnostics::assert_diagnosed("(make-parameter 1)", "(make-parameter)");
}

#[test]
fn test_copper_make_parameter_too_many_args() {
    r7rs_diagnostics::assert_diagnosed("(make-parameter 1 +)", "(make-parameter 1 + 2)");
}

#[test]
fn test_copper_make_parameter_invalid_converter() {
    r7rs_diagnostics::assert_diagnosed(
        "(make-parameter 10 (lambda (x) x))",
        "(make-parameter 10 42)",
    );
}

#[test]
fn test_copper_parameter_predicate_wrong_args() {
    r7rs_diagnostics::assert_diagnosed("(parameter? 1)", "(parameter?)");
}

#[test]
fn test_copper_parameter_predicate_too_many_args() {
    r7rs_diagnostics::assert_diagnosed("(parameter? 1)", "(parameter? 1 2)");
}

#[test]
fn test_copper_parameterize_non_parameter() {
    r7rs_diagnostics::assert_diagnosed(
        "(parameterize (((make-parameter 1) 10)) (+ 1 1))",
        "(parameterize ((42 10)) (+ 1 1))",
    );
}

#[test]
fn test_copper_parameterize_malformed_binding() {
    r7rs_diagnostics::assert_diagnosed(
        "(let ((p (make-parameter 1))) (parameterize ((p 10)) (p)))",
        "(let ((p (make-parameter 1))) (parameterize ((p)) (p)))",
    );
}

#[test]
fn test_copper_parameterize_no_body() {
    r7rs_diagnostics::assert_diagnosed(
        "(let ((p (make-parameter 1))) (parameterize ((p 10)) (p)))",
        "(let ((p (make-parameter 1))) (parameterize ((p 10))))",
    );
}

#[test]
fn test_copper_parameter_with_boolean() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p (make-parameter #f))".to_string(), env.clone()).unwrap();
    parse_and_eval("(p #t)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(p)".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "#t");
}

#[test]
fn test_parameter_with_null() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval(
        "(define p (make-parameter (list)))".to_string(),
        env.clone(),
    )
    .unwrap();
    let result = parse_and_eval("(p)".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "()");
}

#[test]
fn test_copper_multiple_parameters_independent() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p1 (make-parameter 1))".to_string(), env.clone()).unwrap();
    parse_and_eval("(define p2 (make-parameter 2))".to_string(), env.clone()).unwrap();
    parse_and_eval("(p1 10)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(list (p1) (p2))".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "(10 2)");
}

#[test]
fn test_parameter_closure_converter() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define multiplier 3)".to_string(), env.clone()).unwrap();
    parse_and_eval(
        "(define p (make-parameter 5 (lambda (x) (* x multiplier))))".to_string(),
        env.clone(),
    )
    .unwrap();
    let result = parse_and_eval("(p)".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "15");
}

#[test]
fn test_parameter_procedure_converter() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval(
        "(define p (make-parameter -5 abs))".to_string(),
        env.clone(),
    )
    .unwrap();
    let result = parse_and_eval("(p)".to_string(), env);
    assert_eq!(result.unwrap().to_string(), "5");
}

#[test]
fn test_write_shared_omits_labels_without_sharing() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    parse_and_eval(r#"(define p (open-output-string))"#.to_string(), env.clone()).unwrap();
    parse_and_eval(r#"(write-shared '(1 2 3) p)"#.to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(get-output-string p)".to_string(), env.clone()).unwrap();
    assert!(matches!(result, Expr::String(_)));
    let output = result.formatted();
    assert!(!output.contains('='));
    parse_and_eval(format!("(define actual '{}\n)", output), env.clone()).unwrap();
    let result = parse_and_eval(r#"(equal? actual '(1 2 3))"#.to_string(), env).unwrap();
    assert!(matches!(result, Expr::Boolean(true)));
}

#[test]
fn test_write_shared_preserves_pair_identity() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    parse_and_eval(r#"(define p (open-output-string))"#.to_string(), env.clone()).unwrap();
    parse_and_eval(r#"(define x (list 1 2))"#.to_string(), env.clone()).unwrap();
    parse_and_eval(r#"(write-shared (list x x) p)"#.to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(get-output-string p)".to_string(), env.clone()).unwrap();
    assert!(matches!(result, Expr::String(_)));
    let output = result.formatted();
    assert!(output.contains('=') && output.contains('#'));
    parse_and_eval(format!("(define actual '{}\n)", output), env.clone()).unwrap();
    let result = parse_and_eval(r#"(and (equal? actual '((1 2) (1 2))) (eqv? (car actual) (cadr actual)))"#.to_string(), env).unwrap();
    assert!(matches!(result, Expr::Boolean(true)));
}

#[test]
fn test_write_shared_cyclic() {
    assert_writer_round_trips_cycle("write-shared");
}

#[test]
fn test_write_omits_labels_for_acyclic_sharing() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    parse_and_eval(r#"(define p (open-output-string))"#.to_string(), env.clone()).unwrap();
    parse_and_eval(r#"(define x (list 1 2))"#.to_string(), env.clone()).unwrap();
    parse_and_eval(r#"(write (list x x) p)"#.to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(get-output-string p)".to_string(), env.clone()).unwrap();
    assert!(matches!(result, Expr::String(_)));
    let output = result.formatted();
    assert!(!output.contains('='));
    parse_and_eval(format!("(define actual '{}\n)", output), env.clone()).unwrap();
    let result = parse_and_eval(r#"(equal? actual '((1 2) (1 2)))"#.to_string(), env).unwrap();
    assert!(matches!(result, Expr::Boolean(true)));
}

fn assert_writer_round_trips_cycle(writer: &str) {
    let program = format!(
        r#"(import (scheme base) (scheme read) (scheme write))
           (let ((port (open-output-string)) (cycle (list 1 2 3)))
             (set-cdr! (cddr cycle) cycle)
             ({writer} cycle port)
             (let* ((printed (get-output-string port))
                    (read-back (read (open-input-string printed))))
               (and (memv #\= (string->list printed))
                    (equal? (list (car read-back) (cadr read-back) (car (cddr read-back))) '(1 2 3))
                    (eq? (cdr (cddr read-back)) read-back))))"#
    );
    r7rs_processes::assert_isolated_boolean(&program, true);
}

#[test]
fn test_write_cyclic() {
    assert_writer_round_trips_cycle("write");
}

#[test]
fn test_write_string_with_quotes() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    parse_and_eval("(define p (open-output-string))".to_string(), env.clone()).unwrap();
    // A string's written representation includes quotation marks.
    parse_and_eval(r#"(write "hello" p)"#.to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(get-output-string p)".to_string(), env.clone()).unwrap();
    assert!(matches!(result, Expr::String(_)));
    let output = result.formatted();
    let written = output.trim();
    assert!(written.starts_with('"') && written.ends_with('"'));
    let source = format!(r#"(equal? {} "hello")"#, written);
    let result = parse_and_eval(source, env).unwrap();
    assert!(matches!(result, Expr::Boolean(true)));
}

// cxr functions (2-deep)

// cxr functions (3-deep)

#[test]
fn test_caaar() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(((a b) c) d) -> caaar = a
    let result = parse_and_eval("(caaar '(((a b) c) d))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "a");
}

#[test]
fn test_caadr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(a (b c) d) -> caadr = b
    let result = parse_and_eval("(caadr '(a (b c) d))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "b");
}

#[test]
fn test_cadar() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '((a b c) d) -> cadar = b
    let result = parse_and_eval("(cadar '((a b c) d))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "b");
}

#[test]
fn test_caddr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(a b c d) -> caddr = c
    let result = parse_and_eval("(caddr '(a b c d))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "c");
}

#[test]
fn test_cdaar() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(((a b c) d) e) -> cdaar = (b c)
    let result = parse_and_eval("(cdaar '(((a b c) d) e))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(b c)");
}

#[test]
fn test_cdadr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(a (b c d) e) -> cdadr = (c d)
    let result = parse_and_eval("(cdadr '(a (b c d) e))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(c d)");
}

#[test]
fn test_cddar() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '((a b c) d) -> cddar = (c)
    let result = parse_and_eval("(cddar '((a b c) d))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(c)");
}

#[test]
fn test_cdddr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(a b c d) -> cdddr = (d)
    let result = parse_and_eval("(cdddr '(a b c d))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(d)");
}

// cxr functions (4-deep)

#[test]
fn test_caaaar() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '((((a b) c) d) e) -> caaaar = a
    let result = parse_and_eval("(caaaar '((((a b) c) d) e))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "a");
}

#[test]
fn test_caaadr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(a ((b c) d) e) -> caaadr = b
    let result = parse_and_eval("(caaadr '(a ((b c) d) e))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "b");
}

#[test]
fn test_caadar() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(((a b) (c d)) e) -> caadar = c
    // car -> ((a b) (c d)), cdr -> ((c d)), car -> (c d), car -> c
    // Wait, let me think more carefully.
    // caadar = car(car(cdr(car(x))))
    // car(x) = ((a b) (c d))
    // cdr(car(x)) = ((c d))
    // car(cdr(car(x))) = (c d)
    // car(car(cdr(car(x)))) = c
    let result = parse_and_eval("(caadar '(((a b) (c d)) e))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "c");
}

#[test]
fn test_caaddr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(a b (c d) e) -> caaddr = c
    let result = parse_and_eval("(caaddr '(a b (c d) e))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "c");
}

#[test]
fn test_cadaar() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(((a b c) d) e) -> cadaar = b
    // car(x) = ((a b c) d), car(car(x)) = (a b c), cdr(car(car(x))) = (b c), car(cdr(car(car(x)))) = b
    let result = parse_and_eval("(cadaar '(((a b c) d) e))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "b");
}

#[test]
fn test_cadadr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(a (b c d) e) -> cadadr = c
    // cdr(x) = ((b c d) e), car(cdr(x)) = (b c d), cdr(car(cdr(x))) = (c d), car = c
    let result = parse_and_eval("(cadadr '(a (b c d) e))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "c");
}

#[test]
fn test_caddar() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '((a b c d) e) -> caddar = c
    // car(x) = (a b c d), cdr = (b c d), cdr = (c d), car = c
    let result = parse_and_eval("(caddar '((a b c d) e))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "c");
}

#[test]
fn test_cadddr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(a b c d e) -> cadddr = d
    let result = parse_and_eval("(cadddr '(a b c d e))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "d");
}

#[test]
fn test_cdaaar() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '((((a b c) d) e) f) -> cdaaar = (b c)
    // car = (((a b c) d) e), car = ((a b c) d), car = (a b c), cdr = (b c)
    let result = parse_and_eval("(cdaaar '((((a b c) d) e) f))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(b c)");
}

#[test]
fn test_cdaadr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(a ((b c d) e) f) -> cdaadr = (c d)
    // cdr = (((b c d) e) f), car = ((b c d) e), car = (b c d), cdr = (c d)
    let result = parse_and_eval("(cdaadr '(a ((b c d) e) f))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(c d)");
}

#[test]
fn test_cdadar() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '((a (b c d) e) f) -> cdadar = (c d)
    // car = (a (b c d) e), cdr = ((b c d) e), car = (b c d), cdr = (c d)
    let result = parse_and_eval("(cdadar '((a (b c d) e) f))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(c d)");
}

#[test]
fn test_cdaddr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(a b (c d e) f) -> cdaddr = (d e)
    // cdr = (b (c d e) f), cdr = ((c d e) f), car = (c d e), cdr = (d e)
    let result = parse_and_eval("(cdaddr '(a b (c d e) f))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(d e)");
}

#[test]
fn test_cddaar() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(((a b c d) e) f) -> cddaar = (c d)
    // car = ((a b c d) e), car = (a b c d), cdr = (b c d), cdr = (c d)
    let result = parse_and_eval("(cddaar '(((a b c d) e) f))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(c d)");
}

#[test]
fn test_cddadr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(a (b c d e) f) -> cddadr = (d e)
    // cdr = ((b c d e) f), car = (b c d e), cdr = (c d e), cdr = (d e)
    let result = parse_and_eval("(cddadr '(a (b c d e) f))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(d e)");
}

#[test]
fn test_cdddar() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '((a b c d e) f) -> cdddar = (d e)
    // car = (a b c d e), cdr = (b c d e), cdr = (c d e), cdr = (d e)
    let result = parse_and_eval("(cdddar '((a b c d e) f))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(d e)");
}

#[test]
fn test_cddddr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(a b c d e) -> cddddr = (e)
    let result = parse_and_eval("(cddddr '(a b c d e))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(e)");
}

// Quasiquote

#[test]
fn test_quasiquote_atoms_unchanged() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("`(a b c)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(a b c)");
}

#[test]
fn test_quasiquote_unquote_number() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 42)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("`(a ,x c)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(a 42 c)");
}

#[test]
fn test_quasiquote_unquote_string() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define s \"hello\")".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("`(a ,s c)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(a \"hello\" c)");
}

#[test]
fn test_quasiquote_all_unquoted() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define a 1)".to_string(), env.clone()).unwrap();
    parse_and_eval("(define b 2)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("`(,a ,b)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(1 2)");
}

#[test]
fn test_quasiquote_nested_list() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 99)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("`(a (b ,x) c)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(a (b 99) c)");
}

#[test]
fn test_quasiquote_empty_list() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    let result = parse_and_eval("`()".to_string(), env).unwrap();
    assert!(matches!(result, Expr::Null));
}

#[test]
fn test_quasiquote_preserves_boolean() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("`(#t #f)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(#t #f)");
}

#[test]
fn test_quasiquote_unquote_list_value() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define xs (list 1 2))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("`(a ,xs c)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(a (1 2) c)");
}

#[test]
fn test_copper_quasiquote_wrong_arg_count() {
    r7rs_diagnostics::assert_diagnosed("(quasiquote a)", "(quasiquote a b)");
}

#[test]
fn test_copper_quasiquote_unquote_unbound_variable() {
    r7rs_diagnostics::assert_diagnosed(
        "(quasiquote (a (unquote (+ 1 2))))",
        "(quasiquote (a (unquote unbound-var)))",
    );
}

// eqv? Predicate

#[test]
fn test_eqv_booleans() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    assert_eq!(
        parse_and_eval("(eqv? #t #t)".to_string(), env.clone())
            .unwrap()
            .to_string(),
        "#t"
    );
    assert_eq!(
        parse_and_eval("(eqv? #t #f)".to_string(), env)
            .unwrap()
            .to_string(),
        "#f"
    );
}

#[test]
fn test_eqv_symbols() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    assert_eq!(
        parse_and_eval("(eqv? 'a 'a)".to_string(), env.clone())
            .unwrap()
            .to_string(),
        "#t"
    );
    assert_eq!(
        parse_and_eval("(eqv? 'a 'b)".to_string(), env)
            .unwrap()
            .to_string(),
        "#f"
    );
}

#[test]
fn test_eqv_chars() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    assert_eq!(
        parse_and_eval("(eqv? #\\a #\\a)".to_string(), env.clone())
            .unwrap()
            .to_string(),
        "#t"
    );
    assert_eq!(
        parse_and_eval("(eqv? #\\a #\\b)".to_string(), env)
            .unwrap()
            .to_string(),
        "#f"
    );
}

#[test]
fn test_eqv_same_pair() {
    use crate::{env::Env, parser::parse_and_eval};
    // Two references to the same allocation are eqv?.
    let env = Env::standard_env();
    parse_and_eval("(define x (cons 1 2))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(eqv? x x)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_eqv_same_vector() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define v (vector 1 2))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(eqv? v v)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_eqv_same_bytevector() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define b (bytevector 1 2 3))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(eqv? b b)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_eqv_same_closure() {
    use crate::{env::Env, parser::parse_and_eval};
    // A closure bound to a variable is eqv? to itself: clones share the Rc.
    let env = Env::standard_env();
    parse_and_eval("(define p (lambda (x) x))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(eqv? p p)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_copper_eqv_wrong_arg_count() {
    r7rs_diagnostics::assert_diagnosed("(eqv? 1 2)", "(eqv? 1)");
    r7rs_diagnostics::assert_diagnosed("(eqv? 1 2)", "(eqv? 1 2 3)");
}

// equal? Predicate

#[test]
fn test_equal_booleans() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    assert_eq!(
        parse_and_eval("(equal? #t #t)".to_string(), env.clone())
            .unwrap()
            .to_string(),
        "#t"
    );
    assert_eq!(
        parse_and_eval("(equal? #t #f)".to_string(), env)
            .unwrap()
            .to_string(),
        "#f"
    );
}

#[test]
fn test_equal_symbols() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    assert_eq!(
        parse_and_eval("(equal? 'a 'a)".to_string(), env.clone())
            .unwrap()
            .to_string(),
        "#t"
    );
    assert_eq!(
        parse_and_eval("(equal? 'a 'b)".to_string(), env)
            .unwrap()
            .to_string(),
        "#f"
    );
}

#[test]
fn test_equal_numbers() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    assert_eq!(
        parse_and_eval("(equal? 2 2)".to_string(), env.clone())
            .unwrap()
            .to_string(),
        "#t"
    );
    assert_eq!(
        parse_and_eval("(equal? 2 3)".to_string(), env)
            .unwrap()
            .to_string(),
        "#f"
    );
}

#[test]
fn test_equal_chars() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    assert_eq!(
        parse_and_eval("(equal? #\\a #\\a)".to_string(), env.clone())
            .unwrap()
            .to_string(),
        "#t"
    );
    assert_eq!(
        parse_and_eval("(equal? #\\a #\\b)".to_string(), env)
            .unwrap()
            .to_string(),
        "#f"
    );
}

#[test]
fn test_equal_nested_lists() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let same = parse_and_eval(
        "(equal? (list 1 (list 2 3)) (list 1 (list 2 3)))".to_string(),
        env.clone(),
    )
    .unwrap();
    assert_eq!(same.to_string(), "#t");
    let diff = parse_and_eval(
        "(equal? (list 1 (list 2 3)) (list 1 (list 2 4)))".to_string(),
        env,
    )
    .unwrap();
    assert_eq!(diff.to_string(), "#f");
}

#[test]
fn test_equal_dotted_pairs() {
    use crate::{env::Env, parser::parse_and_eval};
    // The cdr of a dotted pair participates in the comparison.
    let env = Env::standard_env();
    let same = parse_and_eval("(equal? (cons 1 2) (cons 1 2))".to_string(), env.clone()).unwrap();
    assert_eq!(same.to_string(), "#t");
    let diff = parse_and_eval("(equal? (cons 1 2) (cons 1 3))".to_string(), env).unwrap();
    assert_eq!(diff.to_string(), "#f");
}

#[test]
fn test_equal_different_types() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // A number and a string are never equal?.
    let num_str = parse_and_eval("(equal? 1 \"1\")".to_string(), env.clone()).unwrap();
    assert_eq!(num_str.to_string(), "#f");
    // A list and a vector with the same contents are not equal?.
    let list_vec = parse_and_eval("(equal? (list 1 2) (vector 1 2))".to_string(), env).unwrap();
    assert_eq!(list_vec.to_string(), "#f");
}

#[test]
fn test_copper_equal_wrong_arg_count() {
    r7rs_diagnostics::assert_diagnosed("(equal? 1 2)", "(equal? 1)");
    r7rs_diagnostics::assert_diagnosed("(equal? 1 2)", "(equal? 1 2 3)");
}

// equal? Edge Cases

#[test]
fn test_equal_shared_substructure() {
    use crate::{env::Env, parser::parse_and_eval};
    // Pair whose car and cdr point at the same allocation, compared against
    // a pair with two distinct but content-equal sub-lists. equal? should
    // succeed structurally regardless of sharing.
    let env = Env::standard_env();
    parse_and_eval("(define x (list 1 2))".to_string(), env.clone()).unwrap();
    parse_and_eval("(define a (cons x x))".to_string(), env.clone()).unwrap();
    parse_and_eval(
        "(define b (cons (list 1 2) (list 1 2)))".to_string(),
        env.clone(),
    )
    .unwrap();
    let result = parse_and_eval("(equal? a b)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_equal_distinct_cyclic_pairs_same_shape() {
    r7rs_processes::assert_isolated_base_boolean(
        r#"(let ((a (list 1 2 3)) (b (list 1 2 3)))
             (set-cdr! (cddr a) a)
             (set-cdr! (cddr b) b)
             (equal? a b))"#,
        true,
    );
}

#[test]
fn test_equal_distinct_cyclic_pairs_differ_inside_cycle() {
    r7rs_processes::assert_isolated_base_boolean(
        r#"(let ((a (list 1)) (b (list 1 2)))
             (set-cdr! a a)
             (set-cdr! (cdr b) b)
             (equal? a b))"#,
        false,
    );
}

#[test]
fn test_equal_cyclic_pairs_different_periods_same_unfolding() {
    r7rs_processes::assert_isolated_base_boolean(
        r#"(let ((a (list 1)) (b (list 1 1)))
             (set-cdr! a a)
             (set-cdr! (cdr b) b)
             (equal? a b))"#,
        true,
    );
}

#[test]
fn test_equal_distinct_cyclic_vectors() {
    r7rs_processes::assert_isolated_base_boolean(
        r#"(let ((a (vector #f 'same)) (b (vector #f 'same)))
             (vector-set! a 0 a)
             (vector-set! b 0 b)
             (let ((before (equal? a b)))
               (vector-set! b 1 'different)
               (and before (not (equal? a b)))))"#,
        true,
    );
}

#[test]
fn test_equal_mixed_pair_vector_cycles_and_finite_objects() {
    r7rs_processes::assert_isolated_base_boolean(
        r#"(let ((a (list #f)) (b (list #f)))
             (set-car! a (vector a 'same))
             (set-car! b (vector b 'same))
             (and (equal? a b)
                  (not (equal? a (list (vector '(#f) 'same))))))"#,
        true,
    );
}

#[test]
fn test_set_car_mutates_list() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x (list 1 2 3))".to_string(), env.clone()).unwrap();
    parse_and_eval("(set-car! x 99)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.formatted(), "(99 2 3)");
}

#[test]
fn test_set_car_mutates_tail_via_cdr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x (list 1 2 3))".to_string(), env.clone()).unwrap();
    parse_and_eval("(set-car! (cdr x) 99)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.formatted(), "(1 99 3)");
}

#[test]
fn test_set_car_evaluates_value_argument() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x (list 1 2 3))".to_string(), env.clone()).unwrap();
    parse_and_eval("(set-car! x (+ 10 20))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.formatted(), "(30 2 3)");
}

#[test]
fn test_copper_set_car_non_pair_first_arg_errors() {
    r7rs_diagnostics::assert_diagnosed("(set-car! (list 5) 1)", "(set-car! 5 1)");
}

#[test]
fn test_copper_set_car_wrong_arg_count_errors() {
    r7rs_diagnostics::assert_diagnosed("(set-car! (list 1 2 3) 4)", "(set-car! (list 1 2 3))");
}

#[test]
fn test_set_cdr_mutates_list() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x (list 1 2 3))".to_string(), env.clone()).unwrap();
    parse_and_eval("(set-cdr! x (list 99))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.formatted(), "(1 99)");
}

#[test]
fn test_set_cdr_mutates_tail_via_cdr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x (list 1 2 3))".to_string(), env.clone()).unwrap();
    parse_and_eval("(set-cdr! (cdr x) (list 99))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.formatted(), "(1 2 99)");
}

#[test]
fn test_set_cdr_creates_dotted_pair() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x (list 1 2))".to_string(), env.clone()).unwrap();
    parse_and_eval("(set-cdr! (cdr x) 3)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.formatted(), "(1 2 . 3)");
}

#[test]
fn test_set_cdr_evaluates_value_argument() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x (list 1 2 3))".to_string(), env.clone()).unwrap();
    parse_and_eval("(set-cdr! x (list (+ 10 20)))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.formatted(), "(1 30)");
}

#[test]
fn test_copper_set_cdr_non_pair_first_arg_errors() {
    r7rs_diagnostics::assert_diagnosed("(set-cdr! (list 5) 1)", "(set-cdr! 5 1)");
}

#[test]
fn test_copper_set_cdr_wrong_arg_count_errors() {
    r7rs_diagnostics::assert_diagnosed("(set-cdr! (list 1 2 3) 4)", "(set-cdr! (list 1 2 3))");
}

// File I/O Functions

struct TestDirectory(std::path::PathBuf);

impl TestDirectory {
    fn new() -> Self {
        use std::io::ErrorKind;
        use std::sync::atomic::{AtomicUsize, Ordering};

        static NEXT_DIRECTORY: AtomicUsize = AtomicUsize::new(0);
        loop {
            let index = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("copper-{}-{}", std::process::id(), index));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot create test directory {}: {}", path.display(), error),
            }
        }
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scheme_file_name(path: &std::path::Path) -> String {
    use std::fmt::Write;

    let mut literal = String::from("\"");
    for character in path.to_str().expect("test fixture path must be Unicode").chars() {
        match character {
            '\\' | '"' => {
                literal.push('\\');
                literal.push(character);
            }
            character if character.is_control() => {
                write!(&mut literal, "\\x{:x};", u32::from(character)).unwrap();
            }
            character => literal.push(character),
        }
    }
    literal.push('"');
    literal
}

#[test]
fn test_file_exists_existing_file() {
    use crate::{env::Env, parser::parse_and_eval};
    use std::fs;
    let directory = TestDirectory::new();
    let path = directory.0.join("test.txt");
    let filename = scheme_file_name(&path);
    fs::write(&path, "test").unwrap();
    let env = Env::standard_env();
    let result = parse_and_eval(
        format!("(file-exists? {})", filename),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_file_exists_nonexistent_file() {
    use crate::{env::Env, parser::parse_and_eval};
    let directory = TestDirectory::new();
    let path = directory.0.join("test.txt");
    let filename = scheme_file_name(&path);
    let env = Env::standard_env();
    let result = parse_and_eval(
        format!("(file-exists? {})", filename),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_copper_file_exists_wrong_arg_type() {
    let directory = TestDirectory::new();
    let name = scheme_file_name(&directory.0.join("absent"));
    r7rs_diagnostics::assert_diagnosed(&format!("(file-exists? {})", name), "(file-exists? 42)");
}

#[test]
fn test_copper_file_exists_wrong_arg_count() {
    let directory = TestDirectory::new();
    let name = scheme_file_name(&directory.0.join("absent"));
    r7rs_diagnostics::assert_diagnosed(&format!("(file-exists? {})", name), "(file-exists?)");
}

#[test]
fn test_delete_file_removes_file() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    use std::fs;
    let directory = TestDirectory::new();
    let path = directory.0.join("test.txt");
    let filename = scheme_file_name(&path);
    fs::write(&path, "test").unwrap();
    let env = Env::standard_env();
    parse_and_eval(format!("(delete-file {})", filename), env.clone()).unwrap();
    let result = parse_and_eval(format!("(file-exists? {})", filename), env).unwrap();
    assert!(matches!(result, Expr::Boolean(false)));
    assert!(!path.exists());
}

#[test]
fn test_delete_file_missing_signals_file_error() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let directory = TestDirectory::new();
    let path = directory.0.join("test.txt");
    let filename = scheme_file_name(&path);
    let env = Env::standard_env();
    let source = format!(
        "(guard (condition ((file-error? condition) #t) (else #f)) (delete-file {}) #f)",
        filename
    );
    let result = parse_and_eval(source, env).unwrap();
    assert!(matches!(result, Expr::Boolean(true)));
}

#[test]
fn test_copper_delete_file_wrong_arg_type() {
    let directory = TestDirectory::new();
    let path = directory.0.join("disposable");
    std::fs::write(&path, b"").unwrap();
    let valid = format!("(delete-file {})", scheme_file_name(&path));
    r7rs_diagnostics::assert_diagnosed(&valid, "(delete-file 42)");
}

#[test]
fn test_copper_delete_file_wrong_arg_count() {
    let directory = TestDirectory::new();
    let path = directory.0.join("disposable");
    std::fs::write(&path, b"").unwrap();
    let valid = format!("(delete-file {})", scheme_file_name(&path));
    r7rs_diagnostics::assert_diagnosed(&valid, "(delete-file)");
}

// with-input-from-file

#[test]
fn test_with_input_from_file_reads_line() {
    let directory = TestDirectory::new();
    let path = directory.0.join("test.txt");
    let filename = scheme_file_name(&path);
    std::fs::write(&path, "hello\n").unwrap();
    r7rs_processes::assert_isolated_boolean(
        &format!(
            "(import (scheme base) (scheme file))
             (string=? (with-input-from-file {} (lambda () (read-line))) \"hello\")",
            filename
        ),
        true,
    );
}

#[test]
fn test_with_input_from_file_missing_signals_file_error() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let directory = TestDirectory::new();
    let path = directory.0.join("test.txt");
    let filename = scheme_file_name(&path);
    let env = Env::standard_env();
    let source = format!(
        "(guard (condition ((file-error? condition) #t) (else #f)) \
           (with-input-from-file {} (lambda () #f)) #f)",
        filename
    );
    let result = parse_and_eval(source, env).unwrap();
    assert!(matches!(result, Expr::Boolean(true)));
}

#[test]
fn test_copper_with_input_from_file_wrong_arg_type() {
    let directory = TestDirectory::new();
    let path = directory.0.join("input");
    std::fs::write(&path, b"").unwrap();
    let valid = format!("(with-input-from-file {} (lambda () #t))", scheme_file_name(&path));
    r7rs_diagnostics::assert_diagnosed(&valid, "(with-input-from-file 42 (lambda () #t))");
}

#[test]
fn test_copper_with_input_from_file_wrong_arg_count() {
    let directory = TestDirectory::new();
    let path = directory.0.join("input");
    std::fs::write(&path, b"").unwrap();
    let name = scheme_file_name(&path);
    r7rs_diagnostics::assert_diagnosed(
        &format!("(with-input-from-file {} (lambda () #t))", name),
        &format!("(with-input-from-file {})", name),
    );
}

// with-output-to-file

#[test]
fn test_copper_with_output_to_file_wrong_arg_type() {
    let directory = TestDirectory::new();
    let name = scheme_file_name(&directory.0.join("output"));
    let valid = format!("(with-output-to-file {} (lambda () #t))", name);
    r7rs_diagnostics::assert_diagnosed(&valid, "(with-output-to-file 42 (lambda () #t))");
}

#[test]
fn test_copper_with_output_to_file_wrong_arg_count() {
    let directory = TestDirectory::new();
    // Reusing the control's file could cause a file error instead of an arity error.
    let control = scheme_file_name(&directory.0.join("control"));
    let output = scheme_file_name(&directory.0.join("output"));
    r7rs_diagnostics::assert_diagnosed(
        &format!("(with-output-to-file {} (lambda () #t))", control),
        &format!("(with-output-to-file {})", output),
    );
}

// set! mutation

#[test]
fn test_set_mutates_nearest_binding() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval(r#"(define x 10)"#.to_string(), env.clone()).unwrap();
    let result = parse_and_eval(
        r#"(let ((local (let ((x 1)) (set! x 99) x))) (list local x))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(99 10)");
}

#[test]
fn test_set_inside_lambda_mutates_closed_over_binding() {
    use crate::{env::Env, parser::parse_and_eval};
    // set! inside a lambda should mutate the binding visible to the lambda.
    let env = Env::standard_env();
    parse_and_eval("(define x 0)".to_string(), env.clone()).unwrap();
    parse_and_eval(
        "(define (bump!) (set! x (+ x 1)) x)".to_string(),
        env.clone(),
    )
    .unwrap();
    let _bump1 = parse_and_eval("(bump!)".to_string(), env.clone()).unwrap();
    let _bump2 = parse_and_eval("(bump!)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "2");
}

#[test]
fn test_copper_set_unbound_variable_errors() {
    r7rs_diagnostics::assert_diagnosed(
        "(let ((x 0)) (set! x 1))",
        "(let ((x 0)) (set! undefined-var 1))",
    );
}

#[test]
fn test_copper_set_ill_formed_errors() {
    r7rs_diagnostics::assert_diagnosed("(let ((x 0)) (set! x 1))", "(let ((x 0)) (set! x))");
}

// when

#[test]
fn test_when_truthy_non_boolean() {
    // In Scheme, any value other than #f is truthy.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 0)".to_string(), env.clone()).unwrap();
    parse_and_eval("(when 1 (set! x 7))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "7");
}

#[test]
fn test_when_with_computed_condition_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 0)".to_string(), env.clone()).unwrap();
    parse_and_eval("(when (even? 6) (set! x 1))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "1");
}

#[test]
fn test_when_with_computed_condition_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 0)".to_string(), env.clone()).unwrap();
    parse_and_eval("(when (even? 5) (set! x 1))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "0");
}

#[test]
fn test_copper_when_no_args_errors() {
    r7rs_diagnostics::assert_diagnosed("(when #t 1)", "(when)");
}

// unless

#[test]
fn test_unless_truthy_non_boolean_skips_body() {
    // Any value other than #f is truthy, so unless skips the body.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 0)".to_string(), env.clone()).unwrap();
    parse_and_eval("(unless 1 (set! x 7))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "0");
}

#[test]
fn test_unless_with_computed_condition_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 0)".to_string(), env.clone()).unwrap();
    parse_and_eval("(unless (even? 5) (set! x 1))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "1");
}

#[test]
fn test_unless_with_computed_condition_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 0)".to_string(), env.clone()).unwrap();
    parse_and_eval("(unless (even? 6) (set! x 1))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "0");
}

#[test]
fn test_copper_unless_no_args_errors() {
    r7rs_diagnostics::assert_diagnosed("(unless #f 1)", "(unless)");
}

// Numeric comparison: =

// Numeric comparison: <

// Numeric comparison: >

// Numeric comparison: <=

// Numeric comparison: >=

// zero? positive? negative?

// boolean=?

#[test]
fn test_copper_boolean_eq_non_boolean_argument() {
    r7rs_diagnostics::assert_diagnosed("(boolean=? #t #f)", "(boolean=? #t 42)");
}

// --- if (R7RS 4.1.5) ---

// --- cond (R7RS 4.2.1) ---

#[test]
fn test_copper_sub_no_args_errors() {
    r7rs_diagnostics::assert_diagnosed("(- 1)", "(-)");
}

#[test]
fn test_copper_div_no_args_errors() {
    r7rs_diagnostics::assert_diagnosed("(/ 1)", "(/)");
}

// --- variadic ops with identity elements ---

#[test]
fn test_string_append_empty() {
    // R7RS 6.7: (string-append) ⇒ "".
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(string-append)".to_string(), env).unwrap();
    assert_eq!(result.formatted(), "");
}

#[test]
fn test_string_append_three() {
    // string-append is variadic.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(string-append \"a\" \"b\" \"c\")".to_string(), env).unwrap();
    assert_eq!(result.formatted(), "abc");
}

#[test]
fn test_append_empty() {
    // R7RS 6.4: (append) ⇒ ().
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    let result = parse_and_eval("(append)".to_string(), env).unwrap();
    assert!(matches!(result, Expr::Null));
}

// --- min / max (R7RS 6.2.6) ---

#[test]
fn test_copper_max_no_args_errors() {
    r7rs_diagnostics::assert_diagnosed("(max 1)", "(max)");
}

// --- modulo sign semantics (R7RS 6.2.6: result takes the sign of the divisor) ---

// --- predicate negatives & numeric tower (R7RS 6.2, 6.3) ---

#[test]
fn test_char_alphabetic_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(char-alphabetic? #\\5)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

// --- conversion edge cases (R7RS 6.2.6) ---

// --- vector operations, direct (R7RS 6.8) ---

#[test]
fn test_vector_set_mutates() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define v (vector 1 2 3))".to_string(), env.clone()).unwrap();
    parse_and_eval("(vector-set! v 0 99)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("v".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#(99 2 3)");
}

#[test]
fn test_vector_fill_mutates() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define v (vector 1 2 3))".to_string(), env.clone()).unwrap();
    parse_and_eval("(vector-fill! v 7)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("v".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#(7 7 7)");
}

// --- string operations, direct (R7RS 6.7) ---

#[test]
fn test_string_upcase_direct() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(string-upcase \"abc\")".to_string(), env).unwrap();
    assert_eq!(result.formatted(), "ABC");
}

#[test]
fn test_string_downcase_direct() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(string-downcase \"ABC\")".to_string(), env).unwrap();
    assert_eq!(result.formatted(), "abc");
}

// --- apply (R7RS 6.10) ---

#[test]
fn test_copper_apply_last_arg_not_list_errors() {
    r7rs_diagnostics::assert_diagnosed("(apply + 1 2 '(3))", "(apply + 1 2 3)");
}

#[test]
fn test_copper_apply_non_procedure_errors() {
    r7rs_diagnostics::assert_diagnosed("(apply + (list 1 2))", "(apply 5 (list 1 2))");
}

#[test]
fn test_copper_apply_missing_args_errors() {
    r7rs_diagnostics::assert_diagnosed("(apply + '())", "(apply +)");
}

#[test]
fn test_copper_apply_improper_list_errors() {
    r7rs_diagnostics::assert_diagnosed("(apply + 1 '(2 3))", "(apply + 1 '(2 . 3))");
}

#[test]
fn test_string_map_returns_string() {
    // R7RS 6.10: string-map applies proc to the characters and returns a string.
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(string-map (lambda (c) (if (eqv? c #\a) #\z c)) "abc")"#.to_string(),
        env,
    )
    .unwrap();
    assert!(matches!(result, Expr::String(_)));
    assert_eq!(result.to_string(), "\"zbc\"");
}

#[test]
fn test_vector_map_returns_vector() {
    // R7RS 6.10: vector-map applies proc to the elements and returns a vector.
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    let result =
        parse_and_eval("(vector-map (lambda (x) (* x x)) (vector 1 2 3))".to_string(), env).unwrap();
    assert!(matches!(result, Expr::Vector(_)));
    assert_eq!(result.to_string(), "#(1 4 9)");
}

copper_cases! {
    // Arithmetic and exactness
    test_add => assert_scheme_number {
        r#"(+ 1 2)"# => "3",
    }
    test_sub => assert_scheme_number {
        r#"(- 5 2)"# => "3",
    }
    test_mult => assert_scheme_number {
        r#"(* 2 3)"# => "6",
    }
    test_div => assert_scheme_number {
        r#"(/ 4 2)"# => "2",
    }
    test_multiline_nested_arithmetic => assert_scheme_number {
        "(+ 1\n  (* 2\n     2)\n)" => "5",
    }
    test_expt => assert_scheme_number {
        r#"(expt 2 3)"# => "8",
    }
    test_expt_zero_exponent => assert_scheme_number {
        r#"(expt 5 0)"# => "1",
    }
    test_expt_rational_base => assert_scheme_number {
        r#"(expt 1/2 2)"# => "1/4",
    }
    test_abs_positive_number => assert_scheme_number {
        r#"(abs 5)"# => "5",
    }
    test_abs_negative_number => assert_scheme_number {
        r#"(abs -7)"# => "7",
    }
    test_abs_zero => assert_scheme_number {
        r#"(abs 0)"# => "0",
    }
    test_abs_rational => assert_scheme_number {
        r#"(abs -3/4)"# => "3/4",
    }
    test_ceil => assert_scheme_number {
        r#"(ceiling 3.2)"# => "4.0",
    }
    test_floor => assert_scheme_number {
        r#"(floor 3.8)"# => "3.0",
    }
    test_add_identity => assert_scheme_number {
        "(+)" => "0",
    }
    test_mult_identity => assert_scheme_number {
        "(*)" => "1",
    }
    test_sub_unary_negation => assert_scheme_number {
        "(- 5)" => "-5",
    }
    test_div_unary_reciprocal => assert_scheme_number {
        r#"(/ 2)"# => "1/2",
    }
    test_max_inexact_result => assert_scheme_number {
        r#"(max 3 4.0)"# => "4.0",
    }

    // Bindings and control
    test_let_multiple_body_expressions => assert_scheme_number {
        r#"(let ((x 5)) (set! x (+ x 1)) (* x 2))"# => "12",
    }
    test_let_bindings_use_outer_env => assert_copper_rendering {
        r#"(let ((x 10)) (let ((x 1) (y x)) (list x y)))"# => "(1 10)",
    }
    test_let_star_sequential_binding => assert_scheme_number {
        "(let* ((x 1) (y (+ x 1))) y)" => "2",
    }
    test_let_star_rebinds_same_name => assert_scheme_number {
        "(let* ((x 1) (x (+ x 1))) x)" => "2",
    }
    test_letrec_mutual_recursion => assert_copper_rendering {
        "(letrec ((my-even? (lambda (n) (if (eqv? n 0) #t (my-odd? (- n 1))))) \
                  (my-odd?  (lambda (n) (if (eqv? n 0) #f (my-even? (- n 1)))))) \
           (list (my-even? 10) (my-even? 7) (my-odd? 7) (my-odd? 10)))"
            => "(#t #f #t #f)",
    }
    test_letrec_star_sequential_binding => assert_scheme_number {
        "(letrec* ((x 1) (y (+ x 1))) y)" => "2",
    }
    test_lambda_immediate_invocation_multiple_body_expressions => assert_scheme_number {
        r#"((lambda (x) (set! x (+ x 1)) (set! x (* x 2)) x) 5)"# => "12",
    }
    test_parameterize_affects_lambda_call => assert_copper_rendering {
        r#"(let ((p (make-parameter 10)))
             (let ((get-p (lambda () (p))))
               (let ((during (parameterize ((p 50)) (get-p))))
                 (list during (get-p)))))"#
            => "(50 10)",
    }
    test_if_true_branch => assert_copper_rendering {
        r#"(let ((skipped #t)) (let ((value (if #t 1 (begin (set! skipped #f) 2)))) (list value skipped)))"#
            => "(1 #t)",
    }
    test_if_false_branch => assert_copper_rendering {
        r#"(let ((skipped #t)) (let ((value (if #f (begin (set! skipped #f) 1) 2))) (list value skipped)))"#
            => "(2 #t)",
    }
    test_cond_first_match => assert_copper_rendering {
        r#"(let ((skipped #t)) (let ((value (cond (#t 1) ((begin (set! skipped #f) #t) 2)))) (list value skipped)))"#
            => "(1 #t)",
    }
    test_and_short_circuits_on_false => assert_copper_rendering {
        r#"(let ((touched #f)) (let ((value (and #f (begin (set! touched #t) #t)))) (list value touched)))"#
            => "(#f #f)",
    }
    test_or_short_circuits_on_truthy => assert_copper_rendering {
        r#"(let ((touched #f)) (let ((value (or 1 (begin (set! touched #t) 2)))) (list value touched)))"#
            => "(1 #f)",
    }
    test_begin_sequences_side_effects => assert_scheme_number {
        r#"(let ((x 0)) (begin (set! x 10) (set! x (+ x 5)) x))"# => "15",
    }

    // Lists and strings
    test_string_append => assert_scheme_string {
        "(string-append \"hello \" \" world!\")" => "hello  world!",
    }
    test_list_append => assert_copper_rendering {
        "(append (list 1 2) (list 3 4))" => "(1 2 3 4)",
    }
    test_list_length => assert_scheme_number {
        "(length (list 1 2 3))" => "3",
    }
    test_reverse => assert_copper_rendering {
        "(reverse (list 1 2 3))" => "(3 2 1)",
    }
    test_quote_empty_list => assert_copper_rendering {
        "(cons 1 '())" => "(1)",
    }
    test_string_length => assert_scheme_number {
        "(string-length \"hello\")" => "5",
    }
    test_append_three_lists => assert_copper_rendering {
        "(append (list 1) (list 2) (list 3))" => "(1 2 3)",
    }
    test_vector_append_empty => assert_copper_rendering {
        "(vector-append)" => "#()",
    }
    test_bytevector_append_empty => assert_copper_rendering {
        "(bytevector-append)" => "#u8()",
    }

    // Application and traversal
    test_apply_empty_list => assert_scheme_number {
        "(apply + '())" => "0",
    }
    test_apply_leading_args_with_empty_list => assert_scheme_number {
        "(apply + 1 2 '())" => "3",
    }
    test_apply_user_lambda => assert_scheme_number {
        "(apply (lambda (x y) (* x y)) (list 3 4))" => "12",
    }
    test_apply_preserves_argument_order => assert_copper_rendering {
        "(apply list '(10 3 2))" => "(10 3 2)",
        "(apply list 10 '(3 2))" => "(10 3 2)",
    }
    test_map_single_list => assert_copper_rendering {
        "(map (lambda (x) (* x x)) '(1 2 3))" => "(1 4 9)",
    }
    test_map_empty_list => assert_copper_rendering {
        r#"(let ((count 0))
             (let ((result (map (lambda (x) (set! count (+ count 1)) x) '())))
               (list result count)))"#
            => "(() 0)",
    }
    test_map_multiple_lists => assert_copper_rendering {
        r#"(map list '(1 2 3) '(4 5 6))"# => "((1 4) (2 5) (3 6))",
    }
    test_map_stops_at_shortest_list => assert_copper_rendering {
        r#"(list (map list '(1 2 3) '(10 20)) (map list '(1 2) '(10 20 30)))"#
            => "(((1 10) (2 20)) ((1 10) (2 20)))",
    }
    test_for_each_calls_in_order => assert_copper_rendering {
        r#"(let ((seen '()))
             (for-each (lambda (x) (set! seen (cons x seen)))
               '(1 2 3))
             seen)"#
            => "(3 2 1)",
    }
    test_for_each_multiple_lists => assert_copper_rendering {
        r#"(let ((seen '()))
             (for-each (lambda (a b) (set! seen (cons (list a b) seen)))
               '(1 2 3) '(4 5 6))
             seen)"#
            => "((3 6) (2 5) (1 4))",
    }
    test_for_each_empty_list => assert_copper_rendering {
        r#"(let ((seen '()))
             (for-each (lambda (x) (set! seen (cons x seen)))
               '())
             seen)"#
            => "()",
    }
    test_for_each_stops_at_shortest_list => assert_copper_rendering {
        r#"(let ((seen '()))
             (for-each (lambda (a b) (set! seen (cons (list a b) seen)))
               '(1 2 3) '(10 20))
             seen)"#
            => "((2 20) (1 10))",
    }
    test_string_for_each_applies_proc_to_each_char => assert_scheme_string {
        r#"(let ((s ""))
             (string-for-each (lambda (c) (set! s (string-append s (string c)))) "abc")
             s)"#
            => "abc",
    }
    test_string_for_each_multiple_strings => assert_scheme_string {
        r#"(let ((s ""))
             (string-for-each (lambda (a b) (set! s (string-append s (string a) (string b))))
               "ad" "be")
             s)"#
            => "abde",
    }
    test_string_for_each_empty_string => assert_copper_rendering {
        r#"(let ((seen '()))
             (string-for-each (lambda (c) (set! seen (cons c seen)))
               "")
             seen)"#
            => "()",
    }
    test_string_for_each_stops_at_shortest_string => assert_copper_rendering {
        r#"(let ((seen '()))
             (string-for-each (lambda (a b) (set! seen (cons (list a b) seen)))
               "ad" "bef")
             seen)"#
            => "((#\\d #\\e) (#\\a #\\b))",
    }
    test_vector_for_each_calls_in_order => assert_copper_rendering {
        r#"(let ((seen '()))
             (vector-for-each (lambda (x) (set! seen (cons x seen)))
               (vector 1 2 3))
             seen)"#
            => "(3 2 1)",
    }
    test_vector_for_each_multiple_vectors => assert_copper_rendering {
        r#"(let ((seen '()))
             (vector-for-each (lambda (a b) (set! seen (cons (list a b) seen)))
               (vector 1 2 3) (vector 4 5 6))
             seen)"#
            => "((3 6) (2 5) (1 4))",
    }
    test_vector_for_each_empty_vector => assert_copper_rendering {
        r#"(let ((seen '()))
             (vector-for-each (lambda (x) (set! seen (cons x seen)))
               (vector))
             seen)"#
            => "()",
    }
    test_vector_for_each_stops_at_shortest_vector => assert_copper_rendering {
        r#"(let ((seen '()))
             (vector-for-each (lambda (a b) (set! seen (cons (list a b) seen)))
               (vector 1 2 3) (vector 10 20))
             seen)"#
            => "((2 20) (1 10))",
    }
    test_string_map_multiple_strings => assert_scheme_string {
        r#"(string-map (lambda (a b) (if (eqv? a #\a) b a)) "ad" "be")"# => "bd",
    }
    test_string_map_empty_string => assert_scheme_string {
        "(string-map (lambda (c) c) \"\")" => "",
    }
    test_string_map_stops_at_shortest_string => assert_copper_rendering {
        r#"(list (string-map (lambda (a b) (if (eqv? a #\a) b a)) "ad" "bef")
               (string-map (lambda (a b) (if (eqv? a #\a) b a)) "adf" "be"))"#
            => "(\"bd\" \"bd\")",
    }
    test_vector_map_multiple_vectors => assert_copper_rendering {
        r#"(vector-map list (vector 1 2 3) (vector 4 5 6))"# => "#((1 4) (2 5) (3 6))",
    }
    test_vector_map_empty_vector => assert_copper_rendering {
        "(vector-map (lambda (x) x) (vector))" => "#()",
    }
    test_vector_map_stops_at_shortest_vector => assert_copper_rendering {
        r#"(list (vector-map list (vector 1 2 3) (vector 10 20))
               (vector-map list (vector 1 2) (vector 10 20 30)))"#
            => "(#((1 10) (2 20)) #((1 10) (2 20)))",
    }

    // Existing standalone base-library cases.
    test_let_basic => assert_scheme_number {
        "(let ((x 5)) x)" => "5",
    }
    test_let_multiple_bindings => assert_scheme_number {
        "(let ((x 3) (y 4)) (+ x y))" => "7",
    }
    test_let_evaluated_binding_value => assert_scheme_number {
        "(let ((x (+ 1 2))) x)" => "3",
    }
    test_let_body_uses_lambda => assert_scheme_number {
        "(let ((f (lambda (x) (* x x)))) (f 6))" => "36",
    }
    test_let_nested => assert_scheme_number {
        "(let ((x 1)) (let ((y 2)) (+ x y)))" => "3",
    }
    test_let_empty_bindings => assert_scheme_number {
        "(let () (+ 1 2))" => "3",
    }
    test_let_star_basic => assert_scheme_number {
        "(let* ((x 5)) x)" => "5",
    }
    test_let_star_multiple_body_expressions => assert_scheme_number {
        r#"(let* ((x 5)) (set! x (+ x 1)) (* x 2))"# => "12",
    }
    test_let_star_nested => assert_scheme_number {
        "(let* ((x 1)) (let* ((y 2)) (+ x y)))" => "3",
    }
    test_let_star_body_uses_lambda => assert_scheme_number {
        "(let* ((f (lambda (x) (* x x)))) (f 6))" => "36",
    }
    test_letrec_basic => assert_scheme_number {
        "(letrec ((x 5)) x)" => "5",
    }
    test_letrec_multiple_bindings => assert_scheme_number {
        "(letrec ((x 3) (y 4)) (+ x y))" => "7",
    }
    test_letrec_multiple_body_expressions => assert_scheme_number {
        r#"(letrec ((x 5)) (set! x (+ x 1)) (* x 2))"# => "12",
    }
    test_letrec_lambda_binding => assert_scheme_number {
        "(letrec ((f (lambda (x) (* x x)))) (f 6))" => "36",
    }
    test_letrec_self_recursion => assert_scheme_number {
        "(letrec ((fact (lambda (n) (if (eqv? n 0) 1 (* n (fact (- n 1))))))) (fact 5))" => "120",
    }
    test_letrec_nested => assert_scheme_number {
        "(letrec ((x 1)) (letrec ((y 2)) (+ x y)))" => "3",
    }
    test_letrec_star_basic => assert_scheme_number {
        "(letrec* ((x 5)) x)" => "5",
    }
    test_letrec_star_multiple_bindings => assert_scheme_number {
        "(letrec* ((x 3) (y 4)) (+ x y))" => "7",
    }
    test_letrec_star_multiple_body_expressions => assert_scheme_number {
        r#"(letrec* ((x 5)) (set! x (+ x 1)) (* x 2))"# => "12",
    }
    test_letrec_star_lambda_binding => assert_scheme_number {
        "(letrec* ((f (lambda (x) (* x x)))) (f 6))" => "36",
    }
    test_letrec_star_self_recursion => assert_scheme_number {
        "(letrec* ((fact (lambda (n) (if (eqv? n 0) 1 (* n (fact (- n 1))))))) (fact 5))" => "120",
    }
    test_letrec_star_later_binding_uses_lambda => assert_scheme_number {
        "(letrec* ((double (lambda (x) (* x 2))) (y (double 5))) y)" => "10",
    }
    test_letrec_star_nested => assert_scheme_number {
        "(letrec* ((x 1)) (letrec* ((y 2)) (+ x y)))" => "3",
    }
    test_letrec_star_mutual_recursion => assert_scheme_boolean {
        "(letrec* ((my-even? (lambda (n) (if (eqv? n 0) #t (my-odd? (- n 1))))) \
                   (my-odd?  (lambda (n) (if (eqv? n 0) #f (my-even? (- n 1)))))) \
           (my-even? 10))" => true,
    }
    test_new_list => assert_copper_rendering {
        "(list 1 2 3)" => "(1 2 3)",
    }
    test_cons => assert_copper_rendering {
        "(cons 1 (list 2 3))" => "(1 2 3)",
    }
    test_car => assert_scheme_number {
        "(car (list 1 2 3))" => "1",
    }
    test_cdr => assert_copper_rendering {
        "(cdr (list 1 2 3))" => "(2 3)",
    }
    test_modulo => assert_scheme_number {
        "(modulo 10 3)" => "1",
    }
    test_min => assert_scheme_number {
        "(min 3 1 4 1 5)" => "1",
    }
    test_max => assert_scheme_number {
        "(max 3 1 4 1 5)" => "5",
    }
    test_not_true => assert_scheme_boolean {
        "(not #t)" => false,
    }
    test_not_false => assert_scheme_boolean {
        "(not #f)" => true,
    }
    test_and_all_true => assert_scheme_boolean {
        "(and #t #t #t)" => true,
    }
    test_and_one_false => assert_scheme_boolean {
        "(and #t #f #t)" => false,
    }
    test_or_all_false => assert_scheme_boolean {
        "(or #f #f #f)" => false,
    }
    test_or_one_true => assert_scheme_boolean {
        "(or #f #t #f)" => true,
    }
    test_and_empty => assert_scheme_boolean {
        "(and)" => true,
    }
    test_and_returns_last_value => assert_scheme_number {
        "(and 1 2 3)" => "3",
    }
    test_or_empty => assert_scheme_boolean {
        "(or)" => false,
    }
    test_or_returns_first_truthy_value => assert_scheme_number {
        r#"(or #f 5 7)"# => "5",
    }
    test_cadr => assert_scheme_number {
        "(cadr (list 1 2 3))" => "2",
    }
    test_cons_pair => assert_copper_rendering {
        "(cons 1 2)" => "(1 . 2)",
    }
    test_car_pair => assert_scheme_number {
        "(car (cons 1 2))" => "1",
    }
    test_cdr_pair => assert_scheme_number {
        "(cdr (cons 1 2))" => "2",
    }
    test_string_to_number => assert_scheme_number {
        "(string->number \"42\")" => "42",
    }
    test_string_to_symbol => assert_scheme_symbol {
        "(string->symbol \"foo\")" => "foo",
    }
    test_string_to_list => assert_copper_rendering {
        "(string->list \"hello\")" => "(#\\h #\\e #\\l #\\l #\\o)",
    }
    test_string_to_vector => assert_copper_rendering {
        "(string->vector \"abc\")" => "#(#\\a #\\b #\\c)",
    }
    test_list_to_vector => assert_copper_rendering {
        "(list->vector (list 1 2 3))" => "#(1 2 3)",
    }
    test_vector_to_list => assert_copper_rendering {
        "(vector->list (vector 1 2 3))" => "(1 2 3)",
    }
    test_vector_to_list_with_start => assert_copper_rendering {
        "(vector->list (vector 1 2 3 4) 2)" => "(3 4)",
    }
    test_vector_to_list_with_start_and_end => assert_copper_rendering {
        "(vector->list (vector 1 2 3 4 5) 1 3)" => "(2 3)",
    }
    test_symbol_predicate => assert_scheme_boolean {
        "(symbol? 'foo)" => true,
    }
    test_string_predicate => assert_scheme_boolean {
        "(string? \"hello\")" => true,
    }
    test_char_predicate => assert_scheme_boolean {
        "(char? #\\a)" => true,
    }
    test_boolean_predicate => assert_scheme_boolean {
        "(boolean? #t)" => true,
    }
    test_list_predicate => assert_scheme_boolean {
        "(list? (list 1 2 3))" => true,
    }
    test_pair_predicate => assert_scheme_boolean {
        "(pair? (cons 1 2))" => true,
    }
    test_procedure_predicate => assert_scheme_boolean {
        "(procedure? +)" => true,
    }
    test_number_predicate => assert_scheme_boolean {
        "(number? 42)" => true,
    }
    test_real_predicate => assert_scheme_boolean {
        "(real? 3.14)" => true,
    }
    test_rational_predicate => assert_scheme_boolean {
        "(rational? 1/2)" => true,
    }
    test_complex_predicate => assert_scheme_boolean {
        "(complex? 1+2i)" => true,
    }
    test_integer_predicate => assert_scheme_boolean {
        "(integer? 42)" => true,
    }
    test_even_predicate => assert_scheme_boolean {
        "(even? 4)" => true,
    }
    test_odd_predicate => assert_scheme_boolean {
        "(odd? 3)" => true,
    }
    test_parameter_is_procedure => assert_scheme_boolean {
        r#"(procedure? (make-parameter 10))"# => true,
    }
    test_caar => assert_scheme_symbol {
        "(caar '((a b) c d))" => "a",
    }
    test_cdar => assert_copper_rendering {
        "(cdar '((a b) c d))" => "(b)",
    }
    test_cddr => assert_copper_rendering {
        "(cddr '(a b c))" => "(c)",
    }
    test_eqv_exact_numbers_equal => assert_scheme_boolean {
        "(eqv? 2 2)" => true,
    }
    test_eqv_exact_and_inexact_differ => assert_scheme_boolean {
        "(eqv? 2 2.0)" => false,
    }
    test_eqv_empty_lists => assert_scheme_boolean {
        "(eqv? '() '())" => true,
    }
    test_eqv_different_types => assert_scheme_boolean {
        "(eqv? #f 'nil)" => false,
    }
    test_eqv_distinct_pairs_same_contents => assert_scheme_boolean {
        "(eqv? (cons 1 2) (cons 1 2))" => false,
    }
    test_eqv_distinct_vectors_same_contents => assert_scheme_boolean {
        "(eqv? (vector 1 2) (vector 1 2))" => false,
    }
    test_eqv_distinct_bytevectors_same_contents => assert_scheme_boolean {
        "(eqv? (bytevector 1 2 3) (bytevector 1 2 3))" => false,
    }
    test_eqv_same_procedure => assert_scheme_boolean {
        "(eqv? car car)" => true,
    }
    test_eqv_distinct_procedures => assert_scheme_boolean {
        "(eqv? car cdr)" => false,
    }
    test_equal_empty_lists => assert_scheme_boolean {
        "(equal? '() '())" => true,
    }
    test_equal_strings_same_contents => assert_scheme_boolean {
        r#"(let ((a (string #\a #\b #\c)) (b (string #\a #\b #\c)))
             (and (equal? a b) (not (eqv? a b))))"# => true,
    }
    test_equal_strings_different_contents => assert_scheme_boolean {
        "(equal? \"abc\" \"abd\")" => false,
    }
    test_equal_lists_same_contents => assert_scheme_boolean {
        "(equal? (list 1 2 3) (list 1 2 3))" => true,
    }
    test_equal_lists_different_contents => assert_scheme_boolean {
        "(equal? (list 1 2 3) (list 1 2 4))" => false,
    }
    test_equal_lists_different_lengths => assert_scheme_boolean {
        "(equal? (list 1 2) (list 1 2 3))" => false,
    }
    test_equal_vectors_same_contents => assert_scheme_boolean {
        "(equal? (vector 1 2 3) (vector 1 2 3))" => true,
    }
    test_equal_vectors_different_contents => assert_scheme_boolean {
        "(equal? (vector 1 2) (vector 1 3))" => false,
    }
    test_equal_nested_vectors => assert_scheme_boolean {
        "(equal? (vector 1 (vector 2 3)) (vector 1 (vector 2 3)))" => true,
    }
    test_equal_bytevectors_same_contents => assert_scheme_boolean {
        "(equal? (bytevector 1 2 3) (bytevector 1 2 3))" => true,
    }
    test_equal_bytevectors_different_contents => assert_scheme_boolean {
        "(equal? (bytevector 1 2) (bytevector 1 3))" => false,
    }
    test_equal_mixed_nested => assert_scheme_boolean {
        "(equal? (list 1 \"a\" (vector 2 3)) (list 1 \"a\" (vector 2 3)))" => true,
    }
    test_equal_falls_back_to_eqv_on_atoms => assert_scheme_boolean {
        "(equal? car car)" => true,
    }
    test_equal_improper_vs_proper_list => assert_scheme_boolean {
        "(equal? '(1 . 2) '(1 2))" => false,
    }
    test_set_basic => assert_scheme_number {
        r#"(let ((x 1)) (set! x 42) x)"# => "42",
    }
    test_when_multiple_body_expressions => assert_scheme_number {
        r#"(let ((x 0)) (when #t (set! x 10) (set! x (+ x 5))) x)"# => "15",
    }
    test_unless_multiple_body_expressions => assert_scheme_number {
        r#"(let ((x 0)) (unless #f (set! x 10) (set! x (+ x 5))) x)"# => "15",
    }
    test_num_eq_equal_integers => assert_scheme_boolean {
        "(= 1 1)" => true,
    }
    test_num_eq_unequal_integers => assert_scheme_boolean {
        "(= 1 2)" => false,
    }
    test_num_eq_multiple_equal => assert_scheme_boolean {
        "(= 5 5 5)" => true,
    }
    test_num_eq_multiple_one_differs => assert_scheme_boolean {
        "(= 5 5 6)" => false,
    }
    test_num_eq_integer_and_float => assert_scheme_boolean {
        "(= 1 1.0)" => true,
    }
    test_num_eq_rational => assert_scheme_boolean {
        "(= 1/2 1/2)" => true,
    }
    test_num_eq_rational_unequal => assert_scheme_boolean {
        "(= 1/2 1/3)" => false,
    }
    test_lt_true => assert_scheme_boolean {
        "(< 1 2)" => true,
    }
    test_lt_equal_false => assert_scheme_boolean {
        "(< 2 2)" => false,
    }
    test_lt_greater_false => assert_scheme_boolean {
        "(< 3 2)" => false,
    }
    test_lt_chained_true => assert_scheme_boolean {
        "(< 1 2 3 4)" => true,
    }
    test_lt_chained_false => assert_scheme_boolean {
        "(< 1 2 2 4)" => false,
    }
    test_lt_negative => assert_scheme_boolean {
        "(< -5 0)" => true,
    }
    test_lt_rational => assert_scheme_boolean {
        "(< 1/3 1/2)" => true,
    }
    test_gt_true => assert_scheme_boolean {
        "(> 3 2)" => true,
    }
    test_gt_equal_false => assert_scheme_boolean {
        "(> 2 2)" => false,
    }
    test_gt_less_false => assert_scheme_boolean {
        "(> 1 2)" => false,
    }
    test_gt_chained_true => assert_scheme_boolean {
        "(> 4 3 2 1)" => true,
    }
    test_gt_chained_false => assert_scheme_boolean {
        "(> 4 3 3 1)" => false,
    }
    test_gt_negative => assert_scheme_boolean {
        "(> 0 -5)" => true,
    }
    test_gt_rational => assert_scheme_boolean {
        "(> 1/2 1/3)" => true,
    }
    test_lte_less_true => assert_scheme_boolean {
        "(<= 1 2)" => true,
    }
    test_lte_equal_true => assert_scheme_boolean {
        "(<= 2 2)" => true,
    }
    test_lte_greater_false => assert_scheme_boolean {
        "(<= 3 2)" => false,
    }
    test_lte_chained_true => assert_scheme_boolean {
        "(<= 1 2 2 3)" => true,
    }
    test_lte_chained_false => assert_scheme_boolean {
        "(<= 1 2 1 3)" => false,
    }
    test_lte_negative => assert_scheme_boolean {
        "(<= -5 -5)" => true,
    }
    test_lte_rational => assert_scheme_boolean {
        "(<= 1/3 1/2)" => true,
    }
    test_gte_greater_true => assert_scheme_boolean {
        "(>= 3 2)" => true,
    }
    test_gte_equal_true => assert_scheme_boolean {
        "(>= 2 2)" => true,
    }
    test_gte_less_false => assert_scheme_boolean {
        "(>= 1 2)" => false,
    }
    test_gte_chained_true => assert_scheme_boolean {
        "(>= 3 2 2 1)" => true,
    }
    test_gte_chained_false => assert_scheme_boolean {
        "(>= 3 2 3 1)" => false,
    }
    test_gte_negative => assert_scheme_boolean {
        "(>= -5 -5)" => true,
    }
    test_gte_rational => assert_scheme_boolean {
        "(>= 1/2 1/3)" => true,
    }
    test_zero_true => assert_scheme_boolean {
        "(zero? 0)" => true,
    }
    test_zero_false => assert_scheme_boolean {
        "(zero? 1)" => false,
    }
    test_zero_float => assert_scheme_boolean {
        "(zero? 0.0)" => true,
    }
    test_positive_true => assert_scheme_boolean {
        "(positive? 1)" => true,
    }
    test_positive_zero_false => assert_scheme_boolean {
        "(positive? 0)" => false,
    }
    test_positive_negative_false => assert_scheme_boolean {
        "(positive? -1)" => false,
    }
    test_negative_true => assert_scheme_boolean {
        "(negative? -1)" => true,
    }
    test_negative_zero_false => assert_scheme_boolean {
        "(negative? 0)" => false,
    }
    test_negative_positive_false => assert_scheme_boolean {
        "(negative? 1)" => false,
    }
    test_boolean_eq_both_true => assert_scheme_boolean {
        "(boolean=? #t #t)" => true,
    }
    test_boolean_eq_both_false => assert_scheme_boolean {
        "(boolean=? #f #f)" => true,
    }
    test_boolean_eq_mixed => assert_scheme_boolean {
        "(boolean=? #t #f)" => false,
    }
    test_boolean_eq_three_same => assert_scheme_boolean {
        "(boolean=? #t #t #t)" => true,
    }
    test_boolean_eq_three_mixed => assert_scheme_boolean {
        "(boolean=? #t #t #f)" => false,
    }
    test_if_truthy_non_boolean => assert_scheme_symbol {
        "(if 0 'yes 'no)" => "yes",
    }
    test_if_one_armed_true => assert_scheme_symbol {
        "(if #t 'yes)" => "yes",
    }
    test_cond_later_match => assert_scheme_number {
        "(cond (#f 1) (#t 2))" => "2",
    }
    test_cond_computed_test => assert_scheme_symbol {
        "(cond ((> 3 2) 'yes))" => "yes",
    }
    test_cond_truthy_non_boolean => assert_scheme_symbol {
        "(cond (1 'yes))" => "yes",
    }
    test_cond_else_clause => assert_scheme_number {
        "(cond (#f 1) (else 2))" => "2",
    }
    test_min_single_arg => assert_scheme_number {
        "(min 5)" => "5",
    }
    test_modulo_negative_dividend => assert_scheme_number {
        "(modulo -7 3)" => "2",
    }
    test_modulo_negative_divisor => assert_scheme_number {
        "(modulo 7 -3)" => "-2",
    }
    test_integer_predicate_on_float => assert_scheme_boolean {
        "(integer? 3.0)" => true,
    }
    test_list_predicate_improper => assert_scheme_boolean {
        "(list? (cons 1 2))" => false,
    }
    test_list_predicate_empty => assert_scheme_boolean {
        "(list? '())" => true,
    }
    test_pair_predicate_empty_list => assert_scheme_boolean {
        "(pair? '())" => false,
    }
    test_symbol_predicate_false => assert_scheme_boolean {
        "(symbol? 42)" => false,
    }
    test_string_predicate_false => assert_scheme_boolean {
        "(string? 42)" => false,
    }
    test_number_predicate_false => assert_scheme_boolean {
        "(number? \"x\")" => false,
    }
    test_procedure_predicate_false => assert_scheme_boolean {
        "(procedure? 42)" => false,
    }
    test_string_to_number_failure_returns_false => assert_scheme_boolean {
        "(string->number \"abc\")" => false,
    }
    test_vector_ref_direct => assert_scheme_number {
        "(vector-ref (vector 10 20 30) 1)" => "20",
    }
    test_vector_length_direct => assert_scheme_number {
        "(vector-length (vector 1 2 3))" => "3",
    }
    test_make_vector_with_fill => assert_copper_rendering {
        "(make-vector 3 0)" => "#(0 0 0)",
    }
    test_vector_copy_direct => assert_copper_rendering {
        "(vector-copy (vector 1 2 3))" => "#(1 2 3)",
    }
}

#[test]
fn test_write_bytevector_basic() {
    // R7RS 6.13: write-bytevector writes the bytes of the bytevector to a binary output port.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p (open-output-bytevector))".to_string(), env.clone()).unwrap();
    parse_and_eval("(write-bytevector (bytevector 1 2 3) p)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(get-output-bytevector p)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#u8(1 2 3)");
}

#[test]
fn test_write_bytevector_with_start() {
    // R7RS 6.13: the optional start argument selects the first byte written.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p (open-output-bytevector))".to_string(), env.clone()).unwrap();
    parse_and_eval(
        "(write-bytevector (bytevector 1 2 3 4 5) p 2)".to_string(),
        env.clone(),
    )
    .unwrap();
    let result = parse_and_eval("(get-output-bytevector p)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#u8(3 4 5)");
}

#[test]
fn test_write_bytevector_with_start_and_end() {
    // R7RS 6.13: start and end bound the written range as [start, end).
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p (open-output-bytevector))".to_string(), env.clone()).unwrap();
    parse_and_eval(
        "(write-bytevector (bytevector 1 2 3 4 5) p 1 3)".to_string(),
        env.clone(),
    )
    .unwrap();
    let result = parse_and_eval("(get-output-bytevector p)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#u8(2 3)");
}

#[test]
fn test_write_bytevector_empty() {
    // R7RS 6.13: writing an empty bytevector leaves the existing output intact.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p (open-output-bytevector))".to_string(), env.clone()).unwrap();
    parse_and_eval("(write-bytevector (bytevector 42) p)".to_string(), env.clone()).unwrap();
    parse_and_eval("(write-bytevector (bytevector) p)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(get-output-bytevector p)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#u8(42)");
}

#[test]
fn test_write_string_with_start_and_end() {
    // R7RS 6.13: start and end are character indices bounding the half-open range [start, end).
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p (open-output-string))".to_string(), env.clone()).unwrap();
    parse_and_eval("(write-string \"hello\" p 1 3)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(get-output-string p)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "\"el\"");
}

#[test]
fn test_write_string_multibyte_chars() {
    // R7RS 6.13: start/end index by character, not byte, so multi-byte UTF-8 must be respected.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p (open-output-string))".to_string(), env.clone()).unwrap();
    // "áéíóú" is multi-byte per char; characters [1, 3) are "éí".
    parse_and_eval("(write-string \"áéíóú\" p 1 3)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(get-output-string p)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "\"éí\"");
}

r7rs_cases!(base_language, "" {
    quote_long_form:
        r#"(quote (+ 1 2))"# => r#"(+ 1 2)"#,

    boolean_long_literals:
        r#"(list #true #false)"# => r#"(#t #f)"#,

    literal_vectors_and_bytevectors:
        r#"(let ((v #(1 "a")) (b #u8(0 255)))
             (and (vector? v) (bytevector? b)
                  (= (vector-length v) 2) (= (bytevector-length b) 2)
                  (= (vector-ref v 0) 1) (string=? (vector-ref v 1) "a")
                  (= (bytevector-u8-ref b 0) 0) (= (bytevector-u8-ref b 1) 255)))"#
            => "#t",

    comments_are_intertoken_space:
        r#"(list 1 ; ignore this line
          #| outer #| inner |# comment |#
          #; (ignored datum) 2)"#
            => r#"(1 2)"#,

    hexadecimal_character_and_string_escapes:
        r#"(list (char->integer #\x41)
                 (char->integer (string-ref "\x41;" 0))
                 (char->integer (string-ref "\n" 0)))"#
            => "(65 65 10)",

    escaped_identifier:
        r#"(let ((|two words| 42)) |two words|)"# => r#"42"#,

    radix_prefixes:
        r#"(list #b101 #o17 #d22 #x2a #X2A)"# => r#"(5 15 22 42 42)"#,

    exactness_and_exponent_prefixes:
        r#"(list #e1.25 #x#e10 #e#x10 #i2 1e2)"# => r#"(5/4 16 16 2.0 100.0)"#,

    lambda_rest_and_dotted_arguments:
        r#"(list ((lambda args args) 1 2 3) ((lambda (a . tail) tail) 1 2 3) ((lambda (a . tail) tail) 1))"#
            => r#"((1 2 3) (2 3) ())"#,

    define_variadic_shorthand:
        r#"(let () (define (head-and-tail head . tail) (cons head tail)) (head-and-tail 'a 'b 'c))"#
            => r#"(a b c)"#,

    computed_operator_position:
        r#"((if #f + *) 6 7)"# => r#"42"#,

    closures_allocate_independent_bindings:
        r#"(let ((make-counter (lambda () (let ((n 0)) (lambda () (set! n (+ n 1)) n)))))
          (let* ((a (make-counter)) (b (make-counter)) (first (a)) (second (a)))
            (list first second (b))))"#
            => r#"(1 2 1)"#,

    let_star_rebinding_preserves_captured_location:
        r#"(let* ((x 1) (f (lambda () x)) (x 2)) (list (f) x))"# => r#"(1 2)"#,

    tail_recursive_named_let:
        r#"(let loop ((n 10) (sum 0)) (if (zero? n) sum (loop (- n 1) (+ n sum))))"# => r#"55"#,

    one_armed_false_if_skips_consequent:
        r#"(let ((changed #f)) (if #f (set! changed #t)) changed)"# => r#"#f"#,

    cond_test_only_and_arrow:
        r#"(let ((n 0))
          (let* ((test-only (cond ((begin (set! n (+ n 1)) '(a 7)))))
                 (arrow (cond ((begin (set! n (+ n 1)) '(b 8)) => cadr) (else 0))))
            (list test-only arrow n)))"#
            => r#"((a 7) 8 2)"#,

    case_key_once_and_arrow_clause:
        r#"(let ((n 0))
          (let ((value (case (begin (set! n (+ n 1)) 'b)
                         ((a) 0)
                         ((b c) => (lambda (key) (list key n)))
                         (else 1))))
            (list value n)))"#
            => r#"((b 1) 1)"#,

    case_else_arrow_receives_key:
        r#"(case 'missing ((a b) #f) (else => (lambda (key) key)))"# => r#"missing"#,

    do_steps_use_previous_bindings:
        r#"(do ((n 0 (+ n 1)) (x 1 y) (y 2 x)) ((= n 3) (list x y)))"# => r#"(2 1)"#,

    cond_expand_selects_base_and_boolean_requirements:
        r#"(cond-expand ((and r7rs (library (scheme base)) (not (or copper-fictional-feature))) 'yes) (else 'no))"#
            => r#"yes"#,

    features_contains_r7rs:
        r#"(if (memq 'r7rs (features)) #t #f)"# => r#"#t"#,

    quasiquote_splices_list_elements:
        r#"`(a ,@'(b c) d)"# => r#"(a b c d)"#,

    quasiquote_splices_empty_and_vector_elements:
        r#"`#(1 ,@'() ,@'(2 3) 4)"# => r#"#(1 2 3 4)"#,

    quasiquote_splices_into_dotted_tail:
        r#"`(a ,@'(b c) . ,(quote d))"# => r#"(a b c . d)"#,

    long_quasiquote_and_unquote:
        r#"(quasiquote (a (unquote (+ 1 2)) (unquote-splicing (list 4 5))))"# => r#"(a 3 4 5)"#,

    nested_quasiquote_tracks_depth:
        r#"(let ((x 7)) `(outer `(inner ,x ,,x) ,x))"#
            => r#"(outer (quasiquote (inner (unquote x) (unquote 7))) 7)"#,

    syntax_rules_repetition_and_wildcard:
        r#"(let-syntax ((collect (syntax-rules () ((_ _ _ value ...) (list value ...)))))
          (list (collect ignored 0) (collect distinct #f 1 2 3)))"#
            => r#"(() (1 2 3))"#,

    syntax_rules_preserves_use_site_binding:
        r#"(let ((temp 99))
          (let-syntax ((with-temp (syntax-rules () ((_ form) (let ((temp 1)) form)))))
            (with-temp temp)))"#
            => r#"99"#,

    syntax_rules_preserves_definition_site_binding:
        r#"(let ((x 7))
          (let-syntax ((get-x (syntax-rules () ((_) x))))
            (let ((x 99)) (get-x))))"#
            => r#"7"#,

    syntax_rules_matches_literals_by_binding:
        r#"(let-syntax ((check (syntax-rules (tag) ((_ tag) 'literal) ((_ _) 'other))))
          (list (check tag) (let ((tag 'bound)) (check tag))))"#
            => r#"(literal other)"#,

    letrec_syntax_allows_recursive_expansion:
        r#"(letrec-syntax ((count (syntax-rules () ((_) 0) ((_ a b ...) (+ 1 (count b ...))))))
          (count a b c))"#
            => r#"3"#,

    define_syntax_can_expand_to_internal_definition:
        r#"(let ()
          (define-syntax bind (syntax-rules () ((_ id value) (define id value))))
          (bind answer 42)
          answer)"#
            => r#"42"#,

    define_values_matches_dotted_formals:
        r#"(let () (define-values (first . rest) (values 1 2 3)) (list first rest))"#
            => r#"(1 (2 3))"#,

    let_values_initializers_see_outer_bindings:
        r#"(let ((x 10)) (let-values (((x) (values 1)) ((y z) (values x 2))) (list x y z)))"#
            => r#"(1 10 2)"#,

    let_star_values_initializers_see_prior_bindings:
        r#"(let*-values (((x y) (values 1 2)) ((z) (values (+ x y)))) (list x y z))"#
            => r#"(1 2 3)"#,

    call_with_values_accepts_zero_and_multiple_values:
        r#"(list (call-with-values (lambda () (values)) list)
          (call-with-values (lambda () (values 1 2 3)) list))"#
            => r#"(() (1 2 3))"#,

    tail_positions_propagate_multiple_values:
        r#"(call-with-values (lambda () (if #t (let ((x 1)) (begin x (values x 2))) #f)) list)"#
            => r#"(1 2)"#,

    apply_propagates_multiple_values:
        r#"(call-with-values (lambda () (apply values '(1 2 3))) list)"# => r#"(1 2 3)"#,

    call_with_current_continuation_escapes:
        r#"(+ 1 (call-with-current-continuation (lambda (exit) (+ 100 (exit 41)))))"# => r#"42"#,

    call_cc_continuation_can_be_invoked_more_than_once:
        r#"(let ((saved #f) (visits 0))
          (let ((value (call/cc (lambda (k) (set! saved k) 0))))
            (set! visits (+ visits 1))
            (if (< visits 3) (saved (+ value 1)) (list value visits))))"#
            => r#"(2 3)"#,

    dynamic_wind_runs_entry_and_exit_again_on_reentry:
        r#"(let ((events '()) (saved #f) (reentered #f))
          (let ((record (lambda (event) (set! events (cons event events)))))
            (dynamic-wind (lambda () (record 'before))
              (lambda () (call/cc (lambda (k) (set! saved k))) (record 'body))
              (lambda () (record 'after)))
            (if reentered
                (reverse events)
                (begin (set! reentered #t) (saved 'again)))))"#
            => r#"(before body after before body after)"#,

    parameterize_restores_value_on_continuation_exit:
        r#"(let ((p (make-parameter 'outer)))
          (let ((inside (call/cc (lambda (escape) (parameterize ((p 'inner)) (escape (p)))))))
            (list inside (p))))"#
            => r#"(inner outer)"#,

    parameterize_restores_without_reconverting:
        r#"(let ((p (make-parameter 1 (lambda (x) (+ x 1)))))
          (let ((inside (parameterize ((p 9)) (p)))) (list inside (p))))"#
            => r#"(10 2)"#,

    error_exposes_message_and_irritants:
        r#"(guard (raised ((error-object? raised)
                  (list (error-object-message raised) (error-object-irritants raised)))
                    (else #f))
          (error "problem" 'a 2))"#
            => r#"("problem" (a 2))"#,

    guard_re_raises_unmatched_exception:
        r#"(guard (raised ((eq? raised 'outer) 'caught))
          (guard (raised ((eq? raised 'inner) 'wrong)) (raise 'outer)))"#
            => r#"caught"#,

    with_exception_handler_can_escape_from_raise:
        r#"(call/cc (lambda (escape)
          (with-exception-handler (lambda (condition) (escape (list 'caught condition)))
            (lambda () (raise 'trouble) 'unreachable))))"#
            => r#"(caught trouble)"#,

    raise_continuable_resumes_with_handler_value:
        r#"(with-exception-handler (lambda (condition) (if (eq? condition 'retry) 7 0))
          (lambda () (+ 1 (raise-continuable 'retry))))"#
            => r#"8"#,

    record_constructor_predicate_accessors_and_mutator:
        r#"(let ()
          (define-record-type <point> (make-point x y) point?
            (x point-x set-point-x!)
            (y point-y))
          (define point (make-point 1 2))
          (define other (make-point 1 2))
          (set-point-x! point 9)
          (list (point? point) (point? '(9 2)) (point-x point)
                (point-y point) (point-x other) (eqv? point other)))"#
            => r#"(#t #f 9 2 1 #f)"#,
});

r7rs_cases!(base_numbers, "" {
    number_string_round_trips_preserve_value_and_exactness:
        r#"(let ((n (string->number (number->string -42 16) 16))
                  (r (string->number (number->string -3/4)))
                  (f (string->number (number->string -1.25)))
                  (z (string->number (number->string 2-3i))))
             (and (exact? n) (= n -42) (exact? r) (= r -3/4)
                  (inexact? f) (= f -1.25) (= z 2-3i)))"# => "#t",

    numeric_tower_and_exactness_are_separate:
        r#"(list (integer? 3.0) (exact-integer? 3.0) (exact-integer? 3)
          (rational? 3.5) (complex? 3) (real? 1+2i) (number? 'x))"#
            => r#"(#t #f #t #t #t #f #f)"#,

    exact_and_inexact_conversion:
        r#"(list (exact 4.0) (inexact 4) (exact? 4) (inexact? 4.0))"# => r#"(4 4.0 #t #t)"#,

    exact_integer_square_root_returns_two_values:
        r#"(list (call-with-values (lambda () (exact-integer-sqrt 0)) list)
          (call-with-values (lambda () (exact-integer-sqrt 25)) list)
          (call-with-values (lambda () (exact-integer-sqrt 32)) list))"#
            => r#"((0 0) (5 0) (5 7))"#,

    floor_and_truncate_division_signs:
        r#"(list (call-with-values (lambda () (floor/ -7 3)) list)
          (call-with-values (lambda () (floor/ 7 -3)) list)
          (call-with-values (lambda () (truncate/ -7 3)) list)
          (call-with-values (lambda () (truncate/ 7 -3)) list))"#
            => r#"((-3 2) (-3 -2) (-2 -1) (-2 1))"#,

    division_selectors_and_legacy_aliases:
        r#"(list (floor-quotient -7 3) (floor-remainder -7 3)
          (truncate-quotient -7 3) (truncate-remainder -7 3)
          (quotient -7 3) (remainder -7 3) (modulo -7 3))"#
            => r#"(-3 2 -2 -1 -2 -1 2)"#,

    division_of_inexact_integers_stays_inexact:
        r#"(call-with-values (lambda () (truncate/ -7.0 3)) list)"# => r#"(-2.0 -1.0)"#,

    gcd_and_lcm_identities_and_signs:
        r#"(list (gcd) (gcd -18 24 30) (gcd 0 -15) (lcm) (lcm -6 4 10) (lcm 0 7))"#
            => r#"(0 6 15 1 60 0)"#,

    rational_numerator_and_denominator_are_reduced:
        r#"(list (numerator -12/8) (denominator -12/8) (denominator 3) (numerator 1.5) (denominator 1.5))"#
            => r#"(-3 2 1 3.0 2.0)"#,

    rationalize_chooses_the_simplest_rational:
        r#"(rationalize 3/10 1/10)"# => r#"1/3"#,

    round_ties_use_even_integers:
        r#"(list (round 5/2) (round 7/2) (round -5/2) (round -7/2) (round 2.5))"#
            => r#"(2 4 -2 -4 2.0)"#,

    floor_ceiling_truncate_on_negative_fraction:
        r#"(list (floor -7/3) (ceiling -7/3) (truncate -7/3) (truncate -2.8))"#
            => r#"(-3 -2 -2 -2.0)"#,

    square_and_arity_neutral_arithmetic:
        r#"(list (square -3) (square 1/2) (+ 8) (* 8) (- 20 4 3) (/ 24 3 2))"#
            => r#"(9 1/4 8 8 13 4)"#,

    zero_base_exponent_and_negative_exponent:
        r#"(list (expt 0 0) (expt 0 3) (expt 2 -3) (expt -2 3))"# => r#"(1 0 1/8 -8)"#,

    mixed_exactness_extrema_with_exact_winner:
        r#"(and (= (max 3.5 4) 4) (= (min 3 3.5) 3))"# => "#t",

    string_to_number_radix_precedence_and_invalid_contents:
        r##"(list (string->number "100" 16) (string->number "#o17" 16)
                  (string->number "1e2") (string->number "1 2"))"##
            => "(256 15 100.0 #f)",
});

r7rs_cases!(base_data, "" {
    member_variants_distinguish_identity_from_structure:
        r#"(let* ((key (list 'x)) (xs (list (list 'x) key)))
             (and (eq? (memq key xs) (cdr xs))
                  (eq? (memv key xs) (cdr xs))
                  (eq? (member key xs) xs)
                  (not (memq (list 'x) xs)) (not (memv (list 'x) xs))))"# => "#t",

    association_variants_distinguish_identity_from_structure:
        r#"(let* ((key (list 'x)) (first (cons (list 'x) 1))
                  (second (cons key 2)) (xs (list first second)))
             (and (eq? (assq key xs) second) (eq? (assv key xs) second)
                  (eq? (assoc key xs) first)
                  (not (assq (list 'x) xs)) (not (assv (list 'x) xs))))"# => "#t",

    list_copy_allocates_the_entire_spine:
        r#"(let* ((xs (list 1 2 3)) (ys (list-copy xs)))
             (set-car! (cddr ys) 4)
             (and (not (eq? xs ys)) (not (eq? (cdr xs) (cdr ys)))
                  (= (car (cddr xs)) 3) (= (car (cddr ys)) 4)))"# => "#t",

    string_copy_left_overlap_and_empty_range:
        r#"(let* ((s (string-copy "abcde")) (original (string-copy s)))
             (string-copy! s 0 s 1)
             (string-copy! s 5 s 5 5)
             (and (string=? s "bcdee") (string=? original "abcde")
                  (string=? (string-copy s 5) "")))"# => "#t",

    vector_ref_preserves_identity_at_both_ends:
        r#"(let* ((first (list 1)) (last (vector 2)) (v (vector first 'middle last)))
             (and (eq? first (vector-ref v 0)) (eq? last (vector-ref v 2))
                  (eq? (vector-ref v 1) 'middle)))"# => "#t",

    vector_fill_shares_the_mutable_object:
        r#"(let* ((item (list 'old)) (v (make-vector 3 item)))
             (set-car! (vector-ref v 0) 'new)
             (and (eq? item (vector-ref v 1)) (eq? (car (vector-ref v 2)) 'new)))"# => "#t",

    vector_copy_left_overlap_and_empty_range:
        r#"(let ((v (vector 1 2 3 4)))
             (vector-copy! v 0 v 1)
             (vector-copy! v 4 v 4 4)
             (list v (vector-copy v 4)))"# => "(#(2 3 4 4) #())",

    bytevector_copy_left_overlap_and_empty_range:
        r#"(let ((v (bytevector 0 1 2 255)))
             (bytevector-copy! v 0 v 1)
             (bytevector-copy! v 4 v 4 4)
             (list v (bytevector-copy v 4)))"# => "(#u8(1 2 255 255) #u8())",

    eq_observes_pair_identity:
        r#"(let ((p (list 1))) (list (eq? p p) (eq? p (list 1)) (eq? 'a (string->symbol "a"))))"#
            => r#"(#t #f #t)"#,

    eqv_observes_nonempty_string_identity:
        r#"(let ((s (string #\a))) (list (eqv? s s) (eqv? s (string #\a)) (equal? s (string #\a))))"#
            => r#"(#t #f #t)"#,

    equal_distinguishes_exactness_in_compound_values:
        r#"(equal? (list 1) (list 1.0))"# => r#"#f"#,

    symbol_equality_and_case:
        r#"(list (symbol=? 'x (string->symbol "x") 'x) (symbol=? 'x (string->symbol "X")) (symbol->string (string->symbol "")))"#
            => r#"(#t #f "")"#,

    list_type_and_truth:
        r#"(list (null? '()) (null? '(1)) (pair? '(1)) (not '()) (boolean? #f) (boolean? 0))"#
            => r#"(#t #f #t #f #t #f)"#,

    make_list_fills_and_uses_exact_length:
        r#"(list (make-list 0 'x) (make-list 3 'x) (length (make-list 2)) (length '((a b) c)))"#
            => r#"(() (x x x) 2 2)"#,

    list_indices_and_tail_identity:
        r#"(let ((xs (list 'a 'b 'c)))
          (list (list-ref xs 0) (list-ref xs 2) (list-tail xs 3)
                (eq? (list-tail xs 1) (cdr xs)) (list-tail '(a b . c) 2)))"#
            => r#"(a c () #t c)"#,

    list_set_updates_alias:
        r#"(let* ((xs (list 'a 'b 'c)) (tail (cdr xs))) (list-set! xs 1 'changed) (list xs tail))"#
            => r#"((a changed c) (changed c))"#,

    list_copy_copies_spine_and_preserves_elements:
        r#"(let* ((element (list 1)) (xs (cons element 'tail)) (ys (list-copy xs)))
          (list (eq? xs ys) (eq? (car xs) (car ys)) (cdr ys)))"#
            => r#"(#f #t tail)"#,

    append_shares_final_argument_and_copies_prefixes:
        r#"(let* ((before (list 1 2)) (after (list 3 4)) (joined (append before after)))
          (list (eq? (append after) after) (eq? (list-tail joined 2) after)
                (eq? before joined) (append before 'tail)))"#
            => r#"(#t #t #f (1 2 . tail))"#,

    member_variants_return_original_tails:
        r#"(let ((xs (list 'a 2 (list 'nested))))
          (list (eq? (memq 'a xs) xs) (eq? (memv 2 xs) (cdr xs))
                (eq? (member '(nested) xs) (cddr xs)) (member 'missing xs)))"#
            => r#"(#t #t #t #f)"#,

    member_custom_comparator_returns_first_matching_tail:
        r#"(member 3 '(1 -3 3 4) (lambda (a b) (= (abs a) (abs b))))"# => r#"(-3 3 4)"#,

    association_variants_return_original_pairs:
        r#"(let ((xs (list (cons 'a 1) (cons 2 'b) (cons '(c) 3))))
          (list (eq? (assq 'a xs) (car xs)) (eq? (assv 2 xs) (cadr xs))
                (eq? (assoc '(c) xs) (car (cddr xs))) (assoc 'missing xs)))"#
            => r#"(#t #t #t #f)"#,

    assoc_custom_comparator_returns_first_matching_pair:
        r#"(assoc 3 '((1 . a) (-3 . b) (3 . c)) (lambda (a b) (= (abs a) (abs b))))"#
            => r#"(-3 . b)"#,

    character_codes_and_case_sensitive_comparisons:
        r#"(list (char->integer #\A) (integer->char 65)
          (char=? #\a #\a) (char<? #\A #\a #\z) (char<=? #\a #\a)
          (char>? #\z #\a) (char>=? #\a #\a) (char=? #\a #\A))"#
            => r#"(65 #\A #t #t #t #t #t #f)"#,

    mutable_string_fill_set_and_ref:
        r#"(let ((s (make-string 4 #\a)))
          (string-set! s 0 #\b)
          (string-fill! s #\c 1 3)
          (list s (string-ref s 2) (string-length (make-string 0))))"#
            => r#"("bcca" #\c 0)"#,

    string_copy_and_substring_allocate_independently:
        r#"(let* ((source (string #\a #\b #\c #\d))
                (copy (string-copy source 1))
                (slice (substring source 1 3)))
          (string-set! copy 0 #\X)
          (string-set! slice 0 #\Y)
          (list source copy slice (substring source 4 4)))"#
            => r#"("abcd" "Xcd" "Yc" "")"#,

    string_copy_bang_supports_self_overlap:
        r#"(let ((s (string #\a #\b #\c #\d #\e)))
          (string-copy! s 1 s 0 4)
          s)"#
            => r#""aabcd""#,

    string_comparisons_form_a_consistent_order:
        r#"(let* ((ascending (string<? "a" "b"))
                 (low (if ascending "a" "b"))
                 (high (if ascending "b" "a")))
          (and (string=? low low low) (not (string=? "a" "A"))
               (string<? low high) (not (string<? low high low))
               (string>? high low) (not (string>? high low high))
               (not (string<? high low)) (not (string>? low high))
               (not (string<? low low)) (not (string>? high high))
               (string<=? low low high) (not (string<=? high low))
               (string>=? high high low) (not (string>=? low high))))"#
            => "#t",

    string_and_vector_character_slices:
        r#"(list (string->list "abcd" 1 3) (string->vector "abcd" 2)
          (vector->string (vector 0 #\b #\c 4) 1 3)
          (string->list "abcd" 4))"#
            => r#"((#\b #\c) #(#\c #\d) "bc" ())"#,

    vector_copy_and_copy_bang_preserve_element_identity:
        r#"(let* ((item (list 'item))
               (source (vector 1 item 3 4))
               (copy (vector-copy source 1 3)))
          (vector-copy! source 1 source 0 3)
          (list (vector? copy) (vector? '()) source (eq? item (vector-ref copy 0)) copy))"#
            => r#"(#t #f #(1 1 (item) 3) #t #((item) 3))"#,

    vector_fill_changes_only_selected_range:
        r#"(let ((v (vector 0 1 2 3))) (vector-fill! v 'x 1 3) (list v (vector-length (make-vector 0))))"#
            => r#"(#(0 x x 3) 0)"#,

    vector_append_preserves_order_in_nonempty_inputs:
        r#"(vector-append (vector 1) (vector) (vector 2 3))"# => r#"#(1 2 3)"#,

    bytevector_build_read_and_update:
        r#"(let ((bv (make-bytevector 3 255)))
          (bytevector-u8-set! bv 1 0)
          (list (bytevector? bv) (bytevector? #(0)) (bytevector-length bv) (bytevector-u8-ref bv 1) bv))"#
            => r#"(#t #f 3 0 #u8(255 0 255))"#,

    bytevector_copy_bang_supports_overlap:
        r#"(let* ((source (bytevector 1 2 3 4 5)) (copy (bytevector-copy source 1 3)))
          (bytevector-copy! source 1 source 0 4)
          (list source copy (bytevector-append copy (bytevector) (bytevector 0 255))))"#
            => r#"(#u8(1 1 2 3 4) #u8(2 3) #u8(2 3 0 255))"#,

    utf8_conversions_use_character_and_byte_bounds:
        r#"(let ((bytes (string->utf8 "xéλz" 1 3)))
          (list bytes (utf8->string bytes 0 2) (utf8->string bytes 2)))"#
            => r#"(#u8(195 169 206 187) "é" "λ")"#,
});

r7rs_cases!(base_ports, "" {
    textual_ports_have_direction_and_independent_state:
        r#"(let ((in (open-input-string "ab"))
                 (out (open-output-string))
                 (other (open-output-string)))
             (write-char (read-char in) out)
             (list (port? in) (input-port? in) (output-port? out)
                   (port? 'x) (input-port? 'x) (output-port? 'x)
                   (get-output-string out) (get-output-string other)))"#
            => r#"(#t #t #t #f #f #f "a" "")"#,

    textual_and_binary_port_predicates_recognize_their_ports:
        r#"(let ((text (open-input-string "a"))
                 (binary (open-input-bytevector #u8(1))))
             (list (textual-port? text) (binary-port? binary)
                   (textual-port? 'x) (binary-port? 'x)))"#
            => "(#t #t #f #f)",

    peek_and_read_char_advance_only_on_read:
        r#"(let* ((in (open-input-string "a")) (ready (char-ready? in))
               (first (peek-char in)) (again (peek-char in)) (consumed (read-char in))
               (end (peek-char in)))
          (list ready first again consumed (eof-object? end) (char-ready? in) (eof-object? (read-char in))))"#
            => r#"(#t #\a #\a #\a #t #t #t)"#,

    read_string_yields_short_final_chunk_and_eof:
        r#"(let* ((in (open-input-string "abc")) (first (read-string 2 in))
               (last (read-string 2 in)) (end (read-string 2 in)))
          (list first last (eof-object? end) (eof-object? (eof-object)) (eof-object? '())))"#
            => r#"("ab" "c" #t #t #f)"#,

    peek_and_read_u8_and_binary_eof:
        r#"(let* ((in (open-input-bytevector #u8(0 255))) (ready (u8-ready? in))
               (peeked (peek-u8 in)) (first (read-u8 in)) (second (read-u8 in)))
          (list ready peeked first second (eof-object? (peek-u8 in)) (u8-ready? in)))"#
            => r#"(#t 0 0 255 #t #t)"#,

    read_bytevector_handles_short_final_chunk:
        r#"(let* ((in (open-input-bytevector #u8(1 2 3))) (first (read-bytevector 2 in))
               (last (read-bytevector 2 in)))
          (list first last (eof-object? (read-bytevector 1 in))))"#
            => r#"(#u8(1 2) #u8(3) #t)"#,

    read_bytevector_bang_writes_only_bytes_read:
        r#"(let* ((in (open-input-bytevector #u8(4 5))) (buffer (make-bytevector 5 99))
               (count (read-bytevector! buffer in 1 4))
               (end (read-bytevector! buffer in 0 1)))
          (list count buffer (eof-object? end)))"#
            => r#"(2 #u8(99 4 5 99 99) #t)"#,

    default_binary_output_port_accepts_u8:
        r#"(let ((out (open-output-bytevector)))
          (parameterize ((current-output-port out)) (write-u8 0) (write-u8 255))
          (get-output-bytevector out))"#
            => r#"#u8(0 255)"#,

    close_operations_change_open_state_and_are_idempotent:
        r#"(let ((in (open-input-string "x")) (out (open-output-string))
                 (generic (open-output-string)))
          (let ((before (list (input-port-open? in) (output-port-open? out)
                             (output-port-open? generic))))
            (close-input-port in)
            (close-output-port out)
            (close-port generic)
            (let ((after (list (input-port-open? in) (output-port-open? out)
                               (output-port-open? generic))))
              (close-input-port in)
              (close-output-port out)
              (close-port generic)
              (list before after (input-port-open? in) (output-port-open? out)
                    (output-port-open? generic)))))"#
            => r#"((#t #t #t) (#f #f #f) #f #f #f)"#,

    call_with_port_closes_and_propagates_values:
        r#"(let* ((in (open-input-string "x"))
               (returned (call-with-values
                           (lambda ()
                             (call-with-port in
                               (lambda (p)
                                 (let ((first (read-char p)))
                                   (values first (eof-object? (read-char in)))))))
                           list)))
          (list returned (input-port-open? in)))"#
            => r#"((#\x #t) #f)"#,
});

r7rs_cases!(base_alternate, "" {
    reader_case_folding_directives:
        r#"(list #!fold-case 'MiXeD #!no-fold-case 'MiXeD)"# => r#"(mixed |MiXeD|)"#,

    datum_label_preserves_shared_pair_identity:
        r#"(let ((x '#(#0=(one two) #0#))) (eq? (vector-ref x 0) (vector-ref x 1)))"# => r#"#t"#,

    read_line_recognizes_crlf_cr_and_unterminated_lines:
        r#"(let* ((in (open-input-string "a\r\nb\rc\nlast")) (a (read-line in)) (b (read-line in))
               (c (read-line in)) (last (read-line in)))
          (list a b c last (eof-object? (read-line in))))"#
            => r#"("a" "b" "c" "last" #t)"#,
});

r7rs_cases!(optional_char, "(scheme char)" {
    case_insensitive_character_comparisons:
        r#"(list (char-ci=? #\a #\A #\a) (char-ci<? #\a #\B) (char-ci<=? #\A #\a #\b)
          (char-ci>? #\B #\a) (char-ci>=? #\b #\B #\a))"#
            => r#"(#t #t #t #t #t)"#,

    case_insensitive_string_comparisons:
        r#"(let* ((ascending (string<? "a" "b"))
                 (low (if ascending "A" "B"))
                 (high (if ascending "B" "A"))
                 (folded-low (string-foldcase low))
                 (folded-high (string-foldcase high)))
          (and (string-ci=? "Ab" "aB" "AB") (not (string-ci=? low high))
               (string-ci<? low high) (not (string-ci<? low folded-low))
               (string-ci>? high low) (not (string-ci>? high folded-high))
               (string-ci<=? low folded-low high) (not (string-ci<=? high low))
               (string-ci>=? high folded-high low) (not (string-ci>=? low high))))"#
            => "#t",

    character_case_conversion_and_digit_values:
        r#"(list (char-upcase #\a) (char-downcase #\Z) (char-foldcase #\Q) (char-upcase #\7)
          (digit-value #\0) (digit-value #\9) (digit-value #\x))"#
            => r#"(#\A #\z #\q #\7 0 9 #f)"#,

    string_case_conversion_preserves_uncased_characters:
        r#"(list (string-upcase "aB1!") (string-downcase "aB1!") (string-foldcase "aB1!"))"#
            => r#"("AB1!" "ab1!" "ab1!")"#,

    advertised_full_unicode_support_includes_non_ascii_case_and_digits:
        r#"(cond-expand
              (full-unicode
                (let ((lower (string-downcase "ΟΣ")))
                  (and (memq 'full-unicode (features))
                       (= (char->integer (integer->char #x1F600)) #x1F600)
                       (= (digit-value (integer->char #x0664)) 4)
                       (string=? (string-upcase "straße") "STRASSE")
                       (or (string=? lower "ος") (string=? lower "οσ"))
                       (string-ci=? "Straße" "STRASSE"))))
              (else (not (memq 'full-unicode (features)))))"#
            => "#t",

    classification_tests_reject_other_ascii_categories:
        r#"(list (char-alphabetic? #\9) (char-numeric? #\a) (char-whitespace? #\tab)
          (char-whitespace? #\b) (char-lower-case? #\A) (char-upper-case? #\a))"#
            => r#"(#f #f #t #f #f #f)"#,
});

r7rs_cases!(optional_complex, "(scheme complex)" {
    polar_quarter_turn_rotates_onto_imaginary_axis:
        r#"(let ((z (make-polar 2 1.5707963267948966)))
             (and (< (abs (real-part z)) 1e-8)
                  (< (abs (- (imag-part z) 2)) 1e-8)))"# => "#t",

    angle_of_positive_imaginary_axis:
        r#"(< (abs (- (angle (make-rectangular 0 2)) 1.5707963267948966)) 1e-8)"# => "#t",

    complex_product_and_classification:
        r#"(let ((z (* (make-rectangular 2 3) (make-rectangular 1 -2))))
             (and (complex? z) (not (real? z)) (not (rational? z)) (not (integer? z))
                  (= (real-part z) 8) (= (imag-part z) -1)))"# => "#t",

    rectangular_numbers_expose_components:
        r#"(let ((z (make-rectangular 3 -4)))
          (and (= (real-part z) 3) (= (imag-part z) -4) (= (magnitude z) 5)))"#
            => "#t",

    polar_numbers_use_angle_and_magnitude:
        r#"(let ((z (make-polar 2 0))) (list (= (real-part z) 2) (zero? (imag-part z)) (zero? (angle z))))"#
            => r#"(#t #t #t)"#,
});

r7rs_cases!(optional_cxr, "(scheme cxr)" {
    selectors_from_the_cxr_library:
        r#"(list (caaar '(((a b) c) d))
                 (cadddr '(a b c d e))
                 (cddddr '(a b c d e)))"#
            => "(a d (e))",
});

r7rs_cases!(optional_inexact, "(scheme inexact)" {
    transcendentals_at_exact_known_points:
        r#"(list (= (exp 0) 1) (= (log 1) 0) (< (abs (- (log 8 2) 3)) 1e-6)
          (= (sin 0) 0) (= (cos 0) 1) (= (tan 0) 0)
          (= (asin 0) 0) (= (acos 1) 0) (= (atan 0) 0) (= (atan 0 1) 0)
          (= (sqrt 9) 3))"#
            => r#"(#t #t #t #t #t #t #t #t #t #t #t)"#,

    special_number_classification:
        r#"(list (finite? 1) (finite? +inf.0) (infinite? -inf.0) (infinite? +nan.0)
          (nan? +nan.0) (nan? 1) (= +nan.0 0))"#
            => r#"(#t #f #t #f #t #f #f)"#,
});

r7rs_cases!(optional_lazy, "(scheme lazy)" {
    delay_is_lazy_and_force_memoizes:
        r#"(let* ((calls 0) (p (delay (begin (set! calls (+ calls 1)) 42)))
               (initial calls) (first (force p)) (second (force p)))
          (list (promise? p) initial first second calls))"#
            => r#"(#t 0 42 42 1)"#,

    delay_force_forces_linked_promises:
        r#"(let* ((p (make-promise 'done)) (q (delay-force p)))
          (list (promise? q) (force q) (force (make-promise p))))"#
            => r#"(#t done done)"#,
});

r7rs_cases!(optional_case_lambda, "(scheme case-lambda)" {
    case_lambda_selects_first_matching_arity:
        r#"(let ((f (case-lambda (() 'zero) ((x) x) ((x y . rest) rest) ((x y z) 'shadowed))))
          (list (f) (f 7) (f 1 2 3)))"#
            => r#"(zero 7 (3))"#,
});

r7rs_cases!(optional_eval, "(scheme eval)" {
    eval_uses_explicit_environment_imports:
        r#"(eval '(sum 19 23) (environment '(rename (only (scheme base) +) (+ sum))))"# => r#"42"#,

    eval_signals_when_defining_in_an_immutable_environment:
        r#"(let ((target (environment '(scheme base))))
             (and (= (eval '(+ 1 2) target) 3)
                  (guard (condition (else #t))
                    (eval '(define answer 42) target)
                    #f)))"#
            => "#t",
});

r7rs_cases!(optional_read, "(scheme read)" {
    read_multiple_datums_and_end_of_input:
        r#"(let* ((in (open-input-string "(1 2) #f")) (first (read in)) (second (read in)))
          (list first second (eof-object? (read in)) (input-port-open? in)))"#
            => r#"((1 2) #f #t #t)"#,
});

r7rs_cases!(optional_read_alternate, "(scheme read)" {
    incomplete_datum_signals_read_error:
        r#"(guard (condition ((read-error? condition) #t) (else #f))
          (read (open-input-string "(a"))
          #f)"#
            => r#"#t"#,
});

r7rs_cases!(optional_time, "(scheme time)" {
    clock_result_types_and_scale:
        r#"(let* ((first (current-jiffy)) (second (current-jiffy))
                  (scale (jiffies-per-second)) (time (current-second)))
             (list (exact-integer? first) (exact-integer? second) (>= second first)
                   (exact-integer? scale) (positive? scale) (= scale (jiffies-per-second))
                   (real? time) (inexact? time)))"#
            => "(#t #t #t #t #t #t #t #t)",
});

r7rs_cases!(optional_process_context, "(scheme process-context)" {
    process_context_reports_strings_and_consistent_environment:
        r#"(let ((args (command-line)) (vars (get-environment-variables)))
          (list (pair? args) (string? (car args))
                (if (null? vars) #t
                    (let ((var (car vars)))
                      (and (string? (car var)) (string? (cdr var))
                           (equal? (get-environment-variable (car var)) (cdr var)))))))"#
            => r#"(#t #t #t)"#,
});

r7rs_cases!(optional_write, "(scheme write) (scheme read)" {
    write_simple_duplicates_acyclic_shared_data:
        r#"(let ((out (open-output-string)) (x (list 1 2)))
          (write-simple (list x x) out)
          (let ((printed (get-output-string out)))
            (list (if (memv #\= (string->list printed)) #t #f)
                  (read (open-input-string printed)))))"#
            => r#"(#f ((1 2) (1 2)))"#,
});

r7rs_cases!(optional_write_alternate, "(scheme write) (scheme read)" {
    write_shared_round_trips_shared_vector_identity:
        r#"(let ((out (open-output-string)) (item (vector 'a 'b)))
             (write-shared (list item item) out)
             (let* ((text (get-output-string out))
                    (value (read (open-input-string text))))
               (and (memv #\= (string->list text))
                    (equal? value '(#(a b) #(a b)))
                    (eq? (car value) (cadr value)))))"#
            => "#t",
});

r7rs_cases!(optional_r5rs, "(only (scheme r5rs) exact->inexact inexact->exact scheme-report-environment null-environment eval)" {
    legacy_exactness_aliases_and_environment_specifiers:
        r#"(list (exact->inexact 3) (inexact->exact 3.0)
          (eval '(+ 1 2) (scheme-report-environment 5))
          (eval '(quote hello) (null-environment 5)))"#
            => r#"(3.0 3 3 hello)"#,
});

r7rs_cases!(expression_edges, "" {
    records_with_the_same_fields_have_distinct_types:
        r#"(let ()
             (define-record-type left (make-left x) left? (x left-x) (y left-y set-left-y!))
             (define-record-type right (make-right x) right? (x right-x) (y right-y set-right-y!))
             (let ((a (make-left 1)) (b (make-right 1)))
               (set-left-y! a 2)
               (set-right-y! b 3)
               (and (left? a) (right? b) (not (left? b)) (not (right? a))
                    (= (left-y a) 2) (= (right-y b) 3))))"# => "#t",

    computed_call_evaluates_operator_and_each_operand_once:
        r#"(let ((operator-count 0) (left-count 0) (right-count 0))
               (let ((result
                      ((begin (set! operator-count (+ operator-count 1)) +)
                       (begin (set! left-count (+ left-count 1)) 2)
                       (begin (set! right-count (+ right-count 1)) 3))))
                 (list result operator-count left-count right-count)))"#
            => "(5 1 1 1)",

    define_rest_only_collects_zero_or_more_arguments:
        r#"(let ()
               (define (collect . args) args)
               (list (collect) (collect 1 2 3)))"#
            => r#"(() (1 2 3))"#,

    do_returns_last_termination_expression_after_ordered_commands:
        r#"(let ((trace '()))
               (do ((n 0 (+ n 1)))
                   ((= n 3) (set! trace (cons 'done trace)) (reverse trace))
                 (set! trace (cons n trace))
                 (set! trace (cons 'body trace))))"#
            => r#"(0 body 1 body 2 body done)"#,

    and_and_or_propagate_tail_values:
        r#"(list (call-with-values (lambda () (and #t (values))) list)
                   (call-with-values (lambda () (or #f (values 1 2))) list))"#
            => r#"(() (1 2))"#,

    begin_splices_internal_definitions_before_body:
        r#"(let ()
               (begin (define (earlier n) (later (+ n 1)))
                      (define (later n) (* n 2)))
               (earlier 20))"#
            => r#"42"#,

    let_values_rest_only_and_dotted_formals:
        r#"(let-values ((all (values 1 2 3))
                          ((head . tail) (values 'a 'b 'c)))
               (list all head tail))"#
            => r#"((1 2 3) a (b c))"#,

    letrec_star_assigns_each_location_before_the_next_initializer:
        r#"(letrec* ((first 3)
                       (get-first (lambda () first))
                       (second (get-first)))
               (list first second))"#
            => r#"(3 3)"#,

    internal_value_definitions_share_letrec_star_regions:
        r#"(let ()
               (define (get-first) first)
               (define-values (first second) (values 3 5))
               (define total (+ (get-first) second))
               total)"#
            => r#"8"#,

    cond_expand_uses_else_after_unsatisfied_requirement:
        r#"(cond-expand
               ((not r7rs) 'unexpected)
               (else 'fallback))"#
            => r#"fallback"#,
});

r7rs_cases!(macro_edges, "" {
    generated_macro_uses_escaped_ellipsis:
        r#"(let-syntax ((define-list
                          (syntax-rules ()
                            ((_ name)
                             (define-syntax name
                               (syntax-rules ()
                                 ((_ item (... ...)) (list item (... ...)))))))))
             (define-list collect)
             (collect 1 2 3))"# => "(1 2 3)",

    literal_identifier_distinguishes_shadowed_binding:
        r#"(let ((marker 1))
             (let-syntax ((matches (syntax-rules (marker)
                                     ((_ marker) #t)
                                     ((_ other) #f))))
               (and (matches marker) (let ((marker 1)) (not (matches marker))))))"# => "#t",

    custom_ellipsis_leaves_the_default_marker_as_data:
        r#"(let-syntax
               ((collect (syntax-rules repeat ()
                           ((_ item repeat) (list '... item repeat)))))
               (list (collect) (collect 4 5)))"#
            => r#"((...) (... 4 5))"#,

    nested_ellipses_preserve_empty_and_unequal_rows:
        r#"(let-syntax
               ((rows (syntax-rules ()
                        ((_ (item ...) ...)
                         (list (list item ...) ...)))))
               (rows (1 2) () (3)))"#
            => r#"((1 2) () (3))"#,

    ellipsis_before_a_fixed_suffix_can_match_zero_items:
        r#"(let-syntax
               ((split (syntax-rules ()
                         ((_ item ... last) (list (list item ...) last)))))
               (list (split 9) (split 1 2 9)))"#
            => r#"((() 9) ((1 2) 9))"#,

    vector_pattern_matches_a_vector_and_expands_a_vector_template:
        r#"(let-syntax
               ((keep (syntax-rules ()
                        ((_ #(item ...)) '#(item ...)))))
               (list (keep #(1 2)) (keep #())))"#
            => r#"(#(1 2) #())"#,

    dotted_pattern_binds_tail_and_template_preserves_it:
        r#"(let-syntax
               ((swap-heads (syntax-rules ()
                              ((_ (a b . tail)) '(b a . tail)))))
               (list (swap-heads (x y . z)) (swap-heads (x y w))))"#
            => r#"((y x . z) (y x w))"#,

    bytevector_pattern_literal_uses_structural_equivalence:
        r#"(let-syntax
               ((matches (syntax-rules ()
                           ((_ #u8(1 2)) #t)
                           ((_ _) #f))))
               (list (matches #u8(1 2)) (matches #u8(2 1)) (matches #(1 2))))"#
            => r#"(#t #f #f)"#,

    identifier_generated_from_template_does_not_capture_user_name:
        r#"(let ((t 'outer))
               (let-syntax ((swap (syntax-rules ()
                                    ((_ a b)
                                     (let ((t a)) (set! a b) (set! b t))))))
                 (let ((x 'inner))
                   (swap t x)
                   (list t x))))"#
            => r#"(inner outer)"#,

    macro_template_resolves_a_definition_site_keyword:
        r#"(let-syntax ((original (syntax-rules () ((_) 'definition))))
               (let-syntax ((invoke (syntax-rules () ((_) (original)))))
                 (let-syntax ((original (syntax-rules () ((_) 'use))))
                   (invoke))))"#
            => r#"definition"#,
});

r7rs_cases!(control_edges, "" {
    read_error_rejects_ordinary_values:
        r#"(or (read-error? #f) (read-error? 'read) (read-error? "bad input"))"# => "#f",

    file_error_rejects_ordinary_values:
        r#"(or (file-error? #f) (file-error? 'file) (file-error? "missing"))"# => "#f",

    outer_handler_is_restored_after_inner_handler_returns:
        r#"(with-exception-handler (lambda (x) (cons 'outer x))
             (lambda ()
               (let ((first (with-exception-handler (lambda (x) (cons 'inner x))
                              (lambda () (raise-continuable 1)))))
                 (list first (raise-continuable 2)))))"# => "((inner . 1) (outer . 2))",

    continuation_accepts_multiple_values_from_call_with_values_producer:
        r#"(call-with-values
               (lambda () (call/cc (lambda (escape) (escape 'a 'b))))
               list)"#
            => r#"(a b)"#,

    guard_propagates_body_and_handler_values:
        r#"(list
               (call-with-values (lambda () (guard (condition (else 'unexpected)) (values 1 2))) list)
               (call-with-values
                 (lambda () (guard (condition ((eq? condition 'fail) (values 'caught condition)))
                              (raise 'fail)))
                 list))"#
            => r#"((1 2) (caught fail))"#,

    returning_from_noncontinuable_handler_raises_to_outer_handler:
        r#"(let ((seen #f))
               (let ((result
                      (guard (condition (else 'raised-again))
                        (with-exception-handler
                          (lambda (condition) (set! seen condition) 'returned)
                          (lambda () (raise 'first) 'resumed)))))
                 (list result seen)))"#
            => r#"(raised-again first)"#,

    raise_continuable_propagates_multiple_handler_values:
        r#"(call-with-values
               (lambda ()
                 (with-exception-handler
                   (lambda (condition) (values condition 'continued))
                   (lambda () (raise-continuable 'signal))))
               list)"#
            => r#"(signal continued)"#,

    parameterize_evaluates_values_in_the_old_dynamic_environment:
        r#"(let ((p (make-parameter 'old)) (q (make-parameter 'unused)))
               (parameterize ((p 'new) (q (p)))
                 (list (p) (q))))"#
            => r#"(new old)"#,

    parameterize_restores_and_reenters_dynamic_bindings:
        r#"(let ((p (make-parameter 'outside)) (resume #f) (reentered #f) (seen '()))
               (let ((inside
                      (parameterize ((p 'inside))
                        (call/cc (lambda (k) (set! resume k)))
                        (p))))
                 (set! seen (cons (list inside (p)) seen))
                 (if reentered
                     (reverse seen)
                     (begin (set! reentered #t) (resume 'again)))))"#
            => r#"((inside outside) (inside outside))"#,

    parameterize_returns_multiple_values_and_restores_binding:
        r#"(let ((p (make-parameter 'outer)))
               (let ((result
                      (call-with-values
                        (lambda () (parameterize ((p 'inner)) (values (p) 'value)))
                        list)))
                 (list result (p))))"#
            => r#"((inner value) outer)"#,

    dynamic_wind_returns_thunk_values:
        r#"(call-with-values
               (lambda () (dynamic-wind (lambda () 'before)
                                        (lambda () (values 1 2 3))
                                        (lambda () 'after)))
               list)"#
            => r#"(1 2 3)"#,
});

r7rs_cases!(port_edges, "" {
    binary_peek_and_partial_read_preserve_eof:
        r#"(let* ((in (open-input-bytevector #u8(0 255)))
                  (first (peek-u8 in)) (data (read-bytevector 3 in)))
             (and (= first 0) (= (bytevector-length data) 2)
                  (= (bytevector-u8-ref data 0) 0) (= (bytevector-u8-ref data 1) 255)
                  (eof-object? (peek-u8 in)) (eof-object? (read-u8 in))
                  (eof-object? (read-bytevector 1 in))))"# => "#t",

    binary_output_defaults_end_to_length:
        r#"(let ((out (open-output-bytevector)))
             (write-u8 0 out)
             (write-bytevector #u8(1 2 255) out 1)
             (get-output-bytevector out))"# => "#u8(0 2 255)",

    call_with_port_leaves_port_open_during_reusable_escape:
        r#"(let ((in (open-input-string "ab")) (resume #f) (first #f))
               (let ((outcome
                      (call/cc
                        (lambda (leave)
                          (call-with-port in
                            (lambda (port)
                              (set! first (read-char port))
                              (call/cc (lambda (k) (set! resume k) (leave 'paused)))
                              (read-char port)))))))
                 (if (eq? outcome 'paused)
                     (if (input-port-open? in) (resume 'continue) 'closed-too-soon)
                     (list first outcome (input-port-open? in)))))"#
            => r#"(#\a #\b #f)"#,

    read_string_slices_characters_and_returns_the_end_object:
        r#"(let* ((in (open-input-string "aéλ"))
                    (first (read-string 2 in))
                    (last (read-string 2 in))
                    (eof (read-string 2 in)))
               (list first last (eof-object? eof)))"#
            => r#"("aé" "λ" #t)"#,

    output_bytevector_ports_accumulate_independently:
        r#"(let ((first (open-output-bytevector)) (second (open-output-bytevector)))
               (write-u8 1 first)
               (write-u8 2 second)
               (write-u8 3 first)
               (list (get-output-bytevector first) (get-output-bytevector second)))"#
            => r#"(#u8(1 3) #u8(2))"#,

    nested_default_output_port_is_restored:
        r#"(let ((outer (open-output-string)) (inner (open-output-string)))
               (parameterize ((current-output-port outer))
                 (write-char #\a)
                 (parameterize ((current-output-port inner)) (write-char #\b))
                 (write-char #\c))
               (list (get-output-string outer) (get-output-string inner)))"#
            => r#"("ac" "b")"#,
});

r7rs_cases!(reader_edges, "(scheme read)" {
    named_characters_and_numeric_prefixes:
        r##"(let ((port (open-input-string "(#\\space #\\newline #\\tab #e#x-A #b101 #e1.25)")))
               (read port))"## => r#"(#\space #\newline #\tab -10 5 5/4)"#,

    incomplete_list_after_datum_comment_signals_read_error:
        r#"(guard (condition ((read-error? condition) #t) (else #f))
             (read (open-input-string "(1 #;2"))
             #f)"# => "#t",

    datum_label_scope_resets_between_reads:
        r#"(let* ((port (open-input-string "(#0=(a) #0#) (#0=(b) #0#)"))
                    (first (read port))
                    (second (read port)))
               (list (car (car first)) (car (car second))
                     (eq? (car first) (cadr first)) (eq? (car second) (cadr second))
                     (eq? (car first) (car second))))"#
            => r#"(a b #t #t #f)"#,

    reader_returns_eof_after_comments_and_on_repeated_reads:
        r##"(let* ((port (open-input-string "#; (skipped) ; remaining input\n  "))
                    (first (read port))
                    (second (read port)))
               (list (eof-object? first) (eof-object? second) (eof-object? (eof-object))
                     (input-port-open? port)))"##
            => r#"(#t #t #t #t)"#,

    read_error_after_a_valid_datum_is_distinct_from_end_of_input:
        r#"(let* ((port (open-input-string "42 #(1"))
                    (first (read port))
                    (rest (guard (condition ((read-error? condition) 'read-error)
                                             (else 'wrong-kind))
                            (read port)
                            'returned)))
               (list first rest))"#
            => r#"(42 read-error)"#,
});

r7rs_cases!(lazy_edges, "(scheme lazy)" {
    force_uses_dynamic_environment_of_first_force:
        r#"(let* ((p (make-parameter 'creation))
                    (promise (delay (p)))
                    (first (parameterize ((p 'first)) (force promise)))
                    (second (parameterize ((p 'second)) (force promise))))
               (list first second (p)))"#
            => r#"(first first creation)"#,

    force_dispatches_to_the_handler_of_the_first_force:
        r#"(let ((promise
                    (with-exception-handler (lambda (condition) 'creation)
                      (lambda () (delay (raise-continuable 'signal))))))
               (let ((first (with-exception-handler (lambda (condition) condition)
                              (lambda () (force promise)))))
                 (list first (force promise))))"#
            => r#"(signal signal)"#,
});

r7rs_cases!(number_edges, "" {
    mixed_numeric_comparisons_preserve_integer_distinctions:
        r#"(let ((limit 9007199254740992)
                   (next 9007199254740993)
                   (rounded 9007199254740992.0))
               (list (= limit rounded) (= next rounded) (< rounded next)
                     (> next rounded) (<= rounded next) (>= rounded next)))"#
            => r#"(#t #f #t #t #t #f)"#,

    exact_zero_can_be_a_dividend_and_expt_preserves_exactness:
        r#"(list (/ 0 3) (exact? (/ 0 3))
                   (expt 2 8) (exact? (expt 2 8))
               (positive? 1/4) (negative? -1/4))"#
            => r#"(0 #t 256 #t #t #t)"#,

    parity_accepts_negative_and_inexact_integers:
        r#"(list (odd? -3) (odd? -4) (odd? 0) (even? 0) (even? -3)
                 (even? -4) (odd? 3.0) (even? 4.0))"#
            => "(#t #f #f #t #f #t #t #t)",

    mixed_arithmetic_preserves_value_and_exactness_when_representable:
        r#"(list (+ 1/2 1/4) (+ 1/2 0.25)
                   (* -1/2 1/4) (* -1/2 0.25)
                   (- 3 0.5) (/ 3 2.0))"#
            => r#"(3/4 0.75 -1/8 -0.125 2.5 1.5)"#,

    reader_preserves_string_and_escaped_identifier_characters:
        r#"(let ((|a\|b| 7) (|line\x20;break| 9))
               (list |a\|b| |line break| (symbol->string '|a\|b|) "a\|b"))"#
            => r#"(7 9 "a|b" "a|b")"#,

    named_characters_and_uppercase_numeric_prefixes:
        r#"(list (char->integer #\alarm) (char->integer #\escape)
                   (char->integer #\delete) (char->integer #\null)
                   #B11 #O11 #D11 #X11 #E0.5)"#
            => r#"(7 27 127 0 3 9 11 17 1/2)"#,
});

r7rs_cases!(inexact_edges, "(scheme inexact)" {
    nan_is_unordered_for_all_numeric_comparisons:
        r#"(list (= +nan.0 +nan.0) (< +nan.0 1) (> 1 +nan.0)
                   (<= 1 +nan.0) (>= +nan.0 1))"#
            => r#"(#f #f #f #f #f)"#,

    rounding_preserves_infinite_values_and_nan:
        r#"(list (= (floor +inf.0) +inf.0) (= (ceiling -inf.0) -inf.0)
                   (nan? (truncate +nan.0)) (nan? (round +nan.0)))"#
            => r#"(#t #t #t #t)"#,

    signed_zeros_compare_equal_and_follow_observable_reciprocal_sign:
        r#"(let ((positive (/ 1.0 0.0)) (negative (/ 1.0 -0.0)))
               (and (= 0.0 -0.0)
                    (if (= positive negative)
                        (eqv? 0.0 -0.0)
                        (and (positive? positive) (negative? negative)
                             (not (eqv? 0.0 -0.0))))))"#
            => r#"#t"#,

    two_argument_atan_uses_the_correct_quadrant:
        r#"(let ((q2 (atan 1 -1)) (q3 (atan -1 -1)))
               (and (> q2 2) (< q2 3) (> q3 -3) (< q3 -2)))"#
            => r#"#t"#,
});

mod r7rs_diagnostics {
    use crate::{env::Env, parser::{eval, parse, tokenize}};

    // Both inputs must be readable as a single datum. A reader failure must
    // never satisfy a diagnostic test for an invalid call or special form.
    fn evaluate_form(source: &str) -> crate::types::Result {
        let tokens = tokenize(source.to_string());
        assert!(!tokens.is_empty(), "empty diagnostic fixture: {source}");
        let (form, rest) = parse(&tokens)
            .unwrap_or_else(|error| panic!("could not read {source}: {error}"));
        assert!(rest.is_empty(), "extra tokens in diagnostic fixture: {source}");
        eval(&form, Env::standard_env())
    }

    pub(super) fn assert_diagnosed(valid: &str, invalid: &str) {
        evaluate_form(valid)
            .unwrap_or_else(|error| panic!("valid control {valid} failed: {error}"));
        assert!(evaluate_form(invalid).is_err(), "Copper accepted {invalid}");
    }

    macro_rules! diagnostic_cases {
        ($($name:ident: $valid:literal => $invalid:literal),+ $(,)?) => {
            $(
                #[test]
                fn $name() {
                    assert_diagnosed($valid, $invalid);
                }
            )+
        };
    }

    // These checks exercise Copper's diagnostics for inputs outside the standard domain.
    diagnostic_cases! {
        test_copper_list_ref_rejects_index_equal_to_length:
            "(list-ref '(x) 0)" => "(list-ref '(x) 1)",
        test_copper_list_tail_rejects_index_past_an_improper_tail:
            "(list-tail '(x . y) 1)" => "(list-tail '(x . y) 2)",
        test_copper_append_rejects_improper_nonfinal_argument:
            "(append '(x) 'y)" => "(append '(x . y) '(z))",
        test_copper_string_ref_requires_an_exact_index:
            r#"(string-ref "x" 0)"# => r#"(string-ref "x" 0.0)"#,
        test_copper_make_string_rejects_negative_length:
            r#"(make-string 0 #\a)"# => r#"(make-string -1 #\a)"#,
        test_copper_vector_ref_rejects_empty_vector:
            "(vector-ref '#(a) 0)" => "(vector-ref '#() 0)",
        test_copper_vector_ref_rejects_negative_index:
            "(vector-ref '#(a) 0)" => "(vector-ref '#(a) -1)",
        test_copper_vector_ref_rejects_index_equal_to_length:
            "(vector-ref '#(a) 0)" => "(vector-ref '#(a) 1)",
        test_copper_vector_ref_rejects_inexact_index:
            "(vector-ref '#(a) 0)" => "(vector-ref '#(a) 0.0)",
        test_copper_vector_ref_rejects_nonnumeric_index:
            "(vector-ref '#(a) 0)" => "(vector-ref '#(a) 'zero)",
        test_copper_vector_ref_requires_vector:
            "(vector-ref '#(a) 0)" => "(vector-ref '(a) 0)",
        test_copper_vector_ref_rejects_missing_index:
            "(vector-ref '#(a) 0)" => "(vector-ref '#(a))",
        test_copper_vector_ref_rejects_extra_argument:
            "(vector-ref '#(a) 0)" => "(vector-ref '#(a) 0 1)",
        test_copper_vector_copy_rejects_reversed_bounds:
            "(vector-copy (vector 1 2) 1 2)" => "(vector-copy (vector 1 2) 2 1)",
        test_copper_vector_copy_bang_rejects_destination_overflow:
            "(vector-copy! (vector 1 2) 1 (vector 3))"
                => "(vector-copy! (vector 1 2) 1 (vector 3 4))",
        test_copper_vector_set_rejects_immutable_literal:
            "(vector-set! (vector 1) 0 2)" => "(vector-set! '#(1) 0 2)",
        test_copper_string_set_rejects_immutable_literal:
            r#"(string-set! (string #\a) 0 #\b)"# => r#"(string-set! "a" 0 #\b)"#,
        test_copper_bytevector_rejects_out_of_range_byte:
            "(bytevector 255)" => "(bytevector 256)",
        test_copper_bytevector_u8_ref_rejects_negative_index:
            "(bytevector-u8-ref (bytevector 255) 0)" => "(bytevector-u8-ref (bytevector 255) -1)",
        test_copper_utf8_to_string_rejects_truncated_sequence:
            "(utf8->string #u8(195 169))" => "(utf8->string #u8(195))",
        test_copper_number_to_string_rejects_invalid_radix:
            "(number->string 42 16)" => "(number->string 42 3)",
        test_copper_exact_integer_sqrt_rejects_negative_input:
            "(call-with-values (lambda () (exact-integer-sqrt 1)) list)"
                => "(call-with-values (lambda () (exact-integer-sqrt -1)) list)",
        test_copper_floor_division_rejects_zero_divisor:
            "(floor-quotient 7 3)" => "(floor-quotient 7 0)",
        test_copper_map_rejects_wrong_callback_arity:
            "(map (lambda (x) x) '(1))" => "(map (lambda (x y) x) '(1))",
        test_copper_string_map_rejects_non_character_result:
            r#"(string-map (lambda (c) c) "a")"# => r#"(string-map (lambda (c) 1) "a")"#,
        test_copper_let_values_rejects_arity_mismatch:
            "(let-values (((x y) (values 1 2))) x)" => "(let-values (((x y) (values 1))) x)",
        test_copper_lambda_rejects_duplicate_formals:
            "((lambda (x y) x) 1 2)" => "((lambda (x x) x) 1 2)",
    }
}

mod r7rs_programs {
    use super::{
        eval_test_program, r7rs_check, r7rs_processes::assert_isolated_result, scheme_file_name,
        TestDirectory,
    };
    use crate::{env::Env, types::Expr};

    fn assert_copper_program(setup: &str, expression: &str, expected: &str) {
        assert_copper_program_with_libraries("", setup, expression, expected);
    }

    fn assert_copper_program_with_libraries(
        libraries: &str,
        setup: &str,
        expression: &str,
        expected: &str,
    ) {
        let env = Env::new();
        // Register the library declarations before evaluating the importing program.
        if !libraries.is_empty() {
            eval_test_program(libraries, env.clone())
                .unwrap_or_else(|error| panic!("Scheme library error in {}: {:?}", libraries, error));
        }
        let program = format!("{}\n{}", setup, r7rs_check(expression, expected));
        let actual = eval_test_program(&program, env)
            .unwrap_or_else(|error| panic!("Scheme error in {}: {:?}", program, error));
        assert!(matches!(actual, Expr::Boolean(true)), "{}", program);
    }

    fn make_fixture(directory: &TestDirectory, name: &str, contents: impl AsRef<[u8]>) -> String {
        let path = directory.0.join(name);
        std::fs::write(&path, contents).expect("could not write the Scheme test fixture");
        scheme_file_name(&path)
    }

    #[test]
    fn test_file_program_evaluates_multiple_forms_on_one_line() {
        use crate::io::{file_input, process_file_input};
        use crate::parser::parse_and_eval;

        let directory = TestDirectory::new();
        let program = directory.0.join("program.scm");
        std::fs::write(
            &program,
            "(import (scheme base))\n(define result 40) (set! result (+ result 2))\n",
        )
        .unwrap();
        let env = Env::new();
        process_file_input(file_input(program.to_str().unwrap().to_string()), env.clone());
        let result = parse_and_eval("(= result 42)".to_string(), env).unwrap();
        assert!(matches!(result, Expr::Boolean(true)));
    }

    #[test]
    fn test_file_program_keeps_parentheses_inside_strings_and_comments() {
        use crate::io::{file_input, process_file_input};
        use crate::parser::parse_and_eval;

        let directory = TestDirectory::new();
        let program = directory.0.join("program.scm");
        std::fs::write(
            &program,
            "(import (scheme base))\n\
             (define text\n\
             #| unmatched parenthesis in comment: ) |#\n\
             \"right paren: )\"\n\
             )\n\
             (define length-of-text (string-length text))\n",
        )
        .unwrap();
        let env = Env::new();
        process_file_input(file_input(program.to_str().unwrap().to_string()), env.clone());
        let result = parse_and_eval(
            r#"(and (string=? text "right paren: )") (= length-of-text 14))"#.to_string(),
            env,
        )
        .unwrap();
        assert!(matches!(result, Expr::Boolean(true)));
    }

    #[test]
    fn test_program_import_sets() {
        assert_copper_program(
            "(import (scheme base)
                     (rename (only (scheme base) +) (+ add))
                     (prefix (except (scheme char) string-upcase) char:))",
            "(add (char:digit-value #\\6) 36)",
            "42",
        );
    }

    #[test]
    fn test_import_only_and_except_exclude_value_bindings() {
        let env = Env::new();
        eval_test_program(
            "(import (rename (only (scheme base) +) (+ add))
                     (prefix (except (only (scheme base) car cdr) cdr) list:))",
            env.clone(),
        )
        .unwrap();
        let bindings = env.borrow();
        assert!(bindings.find_value("add").is_some());
        assert!(bindings.find_value("list:car").is_some());
        for name in ["+", "car", "cdr", "list:cdr", "cons"] {
            assert!(bindings.find_value(name).is_none(), "unexpected import: {}", name);
        }
    }

    #[test]
    fn test_include_and_include_ci() {
        let directory = TestDirectory::new();
        let first = make_fixture(&directory, "first.scm", "(define initial 41)");
        let second = make_fixture(&directory, "second.scm", "(define total (+ initial 1))");
        let folded = make_fixture(&directory, "folded.scm", "(define MiXeD 7)");
        let expression = format!(
            "(let () (include {} {}) (include-ci {}) (list total mixed))",
            first, second, folded
        );
        assert_copper_program("(import (scheme base))", &expression, "(42 7)");
    }

    #[test]
    fn test_library_declarations() {
        let directory = TestDirectory::new();
        let exports = make_fixture(&directory, "exports.scm", "(export (rename internal answer))");
        let libraries = format!(
            "(define-library (copper-test definitions)
               (import (scheme base))
               (include-library-declarations {})
               (cond-expand (r7rs (begin (define hidden 41) (define (internal) (+ hidden 1))))
                            (else (begin (define (internal) 0)))))
             (define-library (copper-test consumer)
               (import (copper-test definitions))
               (export answer))",
            exports
        );
        assert_copper_program_with_libraries(
            &libraries,
            "(import (scheme base) (prefix (copper-test consumer) example:))
             (define hidden 'program)",
            "(list (example:answer) hidden)",
            "(42 program)",
        );
    }

    #[test]
    fn test_separate_imports_use_the_same_library_instance() {
        assert_copper_program_with_libraries(
            r#"(define-library (copper-test counter)
                 (import (scheme base))
                 (export bump! count)
                 (begin
                   (define n 0)
                   (define (bump!) (set! n (+ n 1)))
                   (define (count) n)))"#,
            "(import (scheme base))
               (import (only (copper-test counter) bump!))
               (import (only (copper-test counter) count))",
            "(begin (bump!) (bump!) (count))",
            "2",
        );
    }

    #[test]
    fn test_library_expansion_uses_imported_transformer() {
        assert_copper_program_with_libraries(
            r#"(define-library (copper-test transformers)
                 (import (scheme base))
                 (export twice)
                 (begin
                   (define (twice-value value) (+ value value))
                   (define-syntax twice
                     (syntax-rules () ((_ expression) (twice-value expression))))))
               (define-library (copper-test transformed)
                 (import (scheme base) (copper-test transformers))
                 (export answer)
                 (begin
                   (define (twice-value ignored) 0)
                   (define answer (twice 21))))"#,
            "(import (scheme base) (copper-test transformed))",
            "answer",
            "42",
        );
    }

    #[test]
    fn test_open_text_and_binary_files() {
        let directory = TestDirectory::new();
        let text_in = make_fixture(&directory, "text.in", "abc");
        let binary_in = make_fixture(&directory, "binary.in", [0, 255]);
        let text_out = scheme_file_name(&directory.0.join("text.out"));
        let binary_out = scheme_file_name(&directory.0.join("binary.out"));
        let expression = format!(
            "(let* ((text-port (open-input-file {text_in}))
                    (binary-port (open-binary-input-file {binary_in}))
                    (text (read-string 3 text-port))
                    (bytes (read-bytevector 2 binary-port))
                    (text-output (open-output-file {text_out}))
                    (binary-output (open-binary-output-file {binary_out})))
               (close-input-port text-port)
               (close-input-port binary-port)
               (write-string text text-output)
               (write-bytevector bytes binary-output)
               (close-output-port text-output)
               (close-output-port binary-output)
               (list (file-exists? {text_out}) (file-exists? {binary_out})))"
        );
        assert_copper_program("(import (scheme base) (scheme file))", &expression, "(#t #t)");
        assert_eq!(std::fs::read(directory.0.join("text.out")).unwrap(), b"abc".to_vec());
        assert_eq!(std::fs::read(directory.0.join("binary.out")).unwrap(), vec![0_u8, 255]);
    }

    #[test]
    fn test_call_with_file() {
        let directory = TestDirectory::new();
        let input = make_fixture(&directory, "input.txt", "abc");
        let output = scheme_file_name(&directory.0.join("output.txt"));
        let expression = format!(
            "(let* ((in #f)
                    (out #f)
                    (ch (call-with-input-file {}
                          (lambda (p) (set! in p) (read-char p))))
                    (written (call-with-output-file {}
                               (lambda (p) (set! out p) (write-char ch p) 42))))
               (list ch written (input-port-open? in) (output-port-open? out)))",
            input, output
        );
        assert_copper_program(
            "(import (scheme base) (scheme file))",
            &expression,
            "(#\\a 42 #f #f)",
        );
        assert_eq!(std::fs::read(directory.0.join("output.txt")).unwrap(), b"a".to_vec());
    }

    #[test]
    fn test_load_in_environment() {
        let directory = TestDirectory::new();
        let first = scheme_file_name(&directory.0.join("first.txt"));
        let second = scheme_file_name(&directory.0.join("second.txt"));
        let source = make_fixture(
            &directory,
            "load.scm",
            format!(
                "(fixture-output {first} (lambda (p) (write-char #\\a p)))
                 (fixture-output {second}
                   (lambda (out)
                     (fixture-input {first}
                       (lambda (in) (write-char (read-char in) out)))
                     (write-char #\\b out)))"
            ),
        );
        let expression = format!(
            "(begin
               (load {} (environment
                          '(scheme base)
                          '(rename (only (scheme file) call-with-output-file call-with-input-file)
                             (call-with-output-file fixture-output)
                             (call-with-input-file fixture-input))))
               #t)",
            source
        );
        assert_copper_program(
            "(import (scheme base) (scheme eval) (scheme load))",
            &expression,
            "#t",
        );
        assert_eq!(std::fs::read(directory.0.join("second.txt")).unwrap(), b"ab".to_vec());
    }

    #[test]
    fn test_copper_load_defaults_to_the_interaction_environment() {
        let directory = TestDirectory::new();
        let source = make_fixture(
            &directory,
            "interactive.scm",
            "(define copper-test-load-value 20)
             (set! copper-test-load-value 42)",
        );
        let expression = format!(
            "(begin (load {}) (eval 'copper-test-load-value (interaction-environment)))",
            source
        );
        assert_isolated_result(
            "(import (scheme base) (scheme load) (scheme repl) (scheme eval))",
            &expression,
            "42",
        );
    }

    #[test]
    fn test_open_input_files_signal_file_error() {
        let directory = TestDirectory::new();
        let absent = scheme_file_name(&directory.0.join("missing.txt"));
        let expression = format!(
            "(list (guard (condition ((file-error? condition) #t) (else #f))
                     (open-input-file {absent}) #f)
                   (guard (condition ((file-error? condition) #t) (else #f))
                     (open-binary-input-file {absent}) #f))"
        );
        assert_copper_program("(import (scheme base) (scheme file))", &expression, "(#t #t)");
    }

    #[test]
    fn test_open_output_files_signal_file_error_when_parent_is_missing() {
        let directory = TestDirectory::new();
        let absent = scheme_file_name(&directory.0.join("missing").join("output"));
        let expression = format!(
            "(list (guard (condition ((file-error? condition) #t) (else #f))
                     (open-output-file {absent}) #f)
                   (guard (condition ((file-error? condition) #t) (else #f))
                     (open-binary-output-file {absent}) #f))"
        );
        assert_copper_program("(import (scheme base) (scheme file))", &expression, "(#t #t)");
    }

    #[test]
    fn test_flush_output_port_makes_pending_file_output_visible() {
        let directory = TestDirectory::new();
        let filename = scheme_file_name(&directory.0.join("output.txt"));
        let expression = format!(
            "(let ((out (open-output-file {filename})))
               (parameterize ((current-output-port out))
                 (write-char #\\a)
                 (flush-output-port))
               (let ((first (call-with-input-file {filename} (lambda (in) (read-string 1 in)))))
                 (write-char #\\b out)
                 (flush-output-port out)
                 (let ((both (call-with-input-file {filename} (lambda (in) (read-string 2 in)))))
                   (close-output-port out)
                   (list first both))))"
        );
        assert_copper_program(
            "(import (scheme base) (scheme file))",
            &expression,
            r#"("a" "ab")"#,
        );
    }

    #[test]
    fn test_with_input_from_file_restores_port_and_returns_values() {
        let directory = TestDirectory::new();
        let filename = make_fixture(&directory, "input.txt", "ab");
        let expression = format!(
            "(let ((original (open-input-string \"z\")) (opened #f))
               (parameterize ((current-input-port original))
                 (let ((values-from-file
                        (call-with-values
                          (lambda ()
                            (with-input-from-file {filename}
                              (lambda ()
                                (set! opened (current-input-port))
                                (let ((first (read-char)))
                                  (values first (read-char))))))
                          list)))
                   (list values-from-file (read-char) (input-port-open? opened)))))"
        );
        assert_isolated_result(
            "(import (scheme base) (scheme file))",
            &expression,
            "((#\\a #\\b) #\\z #f)",
        );
    }

    #[test]
    fn test_with_output_to_file_restores_port_and_returns_values() {
        let directory = TestDirectory::new();
        let filename = scheme_file_name(&directory.0.join("output.txt"));
        let expression = format!(
            "(let ((original (open-output-string)) (opened #f))
               (parameterize ((current-output-port original))
                 (let ((values-from-file
                        (call-with-values
                          (lambda ()
                            (with-output-to-file {filename}
                              (lambda ()
                                (set! opened (current-output-port))
                                (write-string \"output\")
                                (values 1 2))))
                          list)))
                   (write-string \"restored\")
                   (list values-from-file (get-output-string original)
                         (output-port-open? opened)))))"
        );
        assert_copper_program(
            "(import (scheme base) (scheme file))",
            &expression,
            r#"((1 2) "restored" #f)"#,
        );
        assert_eq!(
            std::fs::read(directory.0.join("output.txt")).unwrap(),
            b"output".to_vec()
        );
    }

    #[test]
    fn test_with_input_from_file_restores_port_on_escape_and_rebinds_on_resume() {
        let directory = TestDirectory::new();
        let filename = make_fixture(&directory, "input.txt", "ab");
        let expression = format!(
            "(let ((original (open-input-string \"yz\")) (resume #f) (first #f) (opened #f))
               (parameterize ((current-input-port original))
                 (let ((outcome
                        (call/cc
                          (lambda (leave)
                            (with-input-from-file {filename}
                              (lambda ()
                                (set! opened (current-input-port))
                                (set! first (read-char))
                                (call/cc (lambda (k) (set! resume k) (leave 'paused)))
                                (read-char)))))))
                   (if (eq? outcome 'paused)
                       (if (eqv? (read-char) #\\y)
                           (resume 'continue)
                           'not-restored)
                       (list first outcome (read-char) (input-port-open? opened))))))"
        );
        assert_isolated_result(
            "(import (scheme base) (scheme file))",
            &expression,
            "(#\\a #\\b #\\z #f)",
        );
    }

    const SYNTAX_ERROR_SETUP: &str = r#"(import (scheme base))
        (define-syntax require-two
          (syntax-rules ()
            ((_ a b) (list a b))
            ((_ form ...) (syntax-error "require-two expects two operands"))))"#;

    #[test]
    fn test_syntax_error_signals() {
        assert_copper_program(SYNTAX_ERROR_SETUP, "(require-two 1 2)", "(1 2)");
        let program = format!("{}\n(require-two 1)", SYNTAX_ERROR_SETUP);
        assert!(eval_test_program(&program, Env::new()).is_err());
    }
}

mod r7rs_exports {
    use super::eval_test_program;
    use crate::{env::Env, types::Expr};

    fn assert_procedure_exports(library: &str, names: &str) {
        let env = Env::new();
        let imports = format!(
            "(import (only (scheme base) procedure?) (prefix {} exported:))",
            library
        );
        eval_test_program(&imports, env.clone())
            .unwrap_or_else(|error| panic!("could not import {}: {:?}", library, error));
        for name in names.split_whitespace() {
            let check = format!("(procedure? exported:{})", name);
            let result = eval_test_program(&check, env.clone())
                .unwrap_or_else(|error| panic!("{} must export {}: {:?}", library, name, error));
            assert!(matches!(result, Expr::Boolean(true)), "{} must export {}", library, name);
        }
        let expected: std::collections::BTreeSet<_> = names.split_whitespace().collect();
        let bindings = env.borrow();
        for name in STANDARD_PROCEDURE_LISTS
            .iter()
            .flat_map(|names| names.split_whitespace())
            .chain(["parameter?", "print", "println", "pp"])
        {
            if !expected.contains(name) {
                assert!(
                    bindings.find_value(&format!("exported:{}", name)).is_none(),
                    "{} must not export {}",
                    library,
                    name
                );
            }
        }
    }

    macro_rules! exports {
        ($($test:ident: $library:literal => $names:literal),+ $(,)?) => {
            const STANDARD_PROCEDURE_LISTS: &[&str] = &[$($names),+];

            $(
                #[test]
                fn $test() {
                    assert_procedure_exports($library, $names);
                }
            )+
        };
    }

    // The suite also targets the optional libraries in Appendix A.
    exports! {
        test_base_procedure_exports: "(scheme base)" => "
            * + - / < <= = > >= abs append apply assoc assq assv binary-port? boolean=?
            boolean? bytevector bytevector-append bytevector-copy bytevector-copy!
            bytevector-length bytevector-u8-ref bytevector-u8-set! bytevector? caar cadr
            call-with-current-continuation call-with-port call-with-values call/cc car cdar
            cddr cdr ceiling char->integer char-ready? char<=? char<? char=? char>=? char>?
            char? close-input-port close-output-port close-port complex? cons
            current-error-port current-input-port current-output-port denominator
            dynamic-wind eof-object eof-object? eq? equal? eqv? error error-object-irritants
            error-object-message error-object? even? exact exact-integer-sqrt exact-integer?
            exact? expt features file-error? floor floor-quotient floor-remainder floor/
            flush-output-port for-each gcd get-output-bytevector get-output-string inexact
            inexact? input-port-open? input-port? integer->char integer? lcm length list
            list->string list->vector list-copy list-ref list-set! list-tail list?
            make-bytevector make-list make-parameter make-string make-vector map max member
            memq memv min modulo negative? newline not null? number->string number?
            numerator odd? open-input-bytevector open-input-string open-output-bytevector
            open-output-string output-port-open? output-port? pair? peek-char peek-u8 port?
            positive? procedure? quotient raise raise-continuable rational? rationalize
            read-bytevector read-bytevector! read-char read-error? read-line read-string
            read-u8 real? remainder reverse round set-car! set-cdr! square string
            string->list string->number string->symbol string->utf8 string->vector
            string-append string-copy string-copy! string-fill! string-for-each
            string-length string-map string-ref string-set! string<=? string<? string=?
            string>=? string>? string? substring symbol->string symbol=? symbol?
            textual-port? truncate truncate-quotient truncate-remainder truncate/ u8-ready?
            utf8->string values vector vector->list vector->string vector-append vector-copy
            vector-copy! vector-fill! vector-for-each vector-length vector-map vector-ref
            vector-set! vector? with-exception-handler write-bytevector write-char
            write-string write-u8 zero?
        ",

        test_case_lambda_procedure_exports: "(scheme case-lambda)" => "",

        test_char_procedure_exports: "(scheme char)" => "
            char-alphabetic? char-ci<=? char-ci<? char-ci=? char-ci>=? char-ci>?
            char-downcase char-foldcase char-lower-case? char-numeric? char-upcase
            char-upper-case? char-whitespace? digit-value string-ci<=? string-ci<?
            string-ci=? string-ci>=? string-ci>? string-downcase string-foldcase
            string-upcase
        ",

        test_complex_procedure_exports: "(scheme complex)" => "
            angle imag-part magnitude make-polar make-rectangular real-part
        ",

        test_cxr_procedure_exports: "(scheme cxr)" => "
            caaaar caaadr caaar caadar caaddr caadr cadaar cadadr cadar caddar cadddr caddr
            cdaaar cdaadr cdaar cdadar cdaddr cdadr cddaar cddadr cddar cdddar cddddr cdddr
        ",

        test_eval_procedure_exports: "(scheme eval)" => "
            environment eval
        ",

        test_file_procedure_exports: "(scheme file)" => "
            call-with-input-file call-with-output-file delete-file file-exists?
            open-binary-input-file open-binary-output-file open-input-file open-output-file
            with-input-from-file with-output-to-file
        ",

        test_inexact_procedure_exports: "(scheme inexact)" => "
            acos asin atan cos exp finite? infinite? log nan? sin sqrt tan
        ",

        test_lazy_procedure_exports: "(scheme lazy)" => "
            force make-promise promise?
        ",

        test_load_procedure_exports: "(scheme load)" => "
            load
        ",

        test_process_context_procedure_exports: "(scheme process-context)" => "
            command-line emergency-exit exit get-environment-variable
            get-environment-variables
        ",

        test_read_procedure_exports: "(scheme read)" => "
            read
        ",

        test_repl_procedure_exports: "(scheme repl)" => "
            interaction-environment
        ",

        test_time_procedure_exports: "(scheme time)" => "
            current-jiffy current-second jiffies-per-second
        ",

        test_write_procedure_exports: "(scheme write)" => "
            display write write-shared write-simple
        ",

        test_r5rs_procedure_exports: "(scheme r5rs)" => "
            * + - / < <= = > >= abs acos angle append apply asin assoc assq assv atan
            boolean? caaaar caaadr caaar caadar caaddr caadr caar cadaar cadadr cadar caddar
            cadddr caddr cadr call-with-current-continuation call-with-input-file
            call-with-output-file call-with-values car cdaaar cdaadr cdaar cdadar cdaddr
            cdadr cdar cddaar cddadr cddar cdddar cddddr cdddr cddr cdr ceiling
            char->integer char-alphabetic? char-ci<=? char-ci<? char-ci=? char-ci>=?
            char-ci>? char-downcase char-lower-case? char-numeric? char-ready? char-upcase
            char-upper-case? char-whitespace? char<=? char<? char=? char>=? char>? char?
            close-input-port close-output-port complex? cons cos current-input-port
            current-output-port denominator display dynamic-wind eof-object? eq? equal? eqv?
            eval even? exact->inexact exact? exp expt floor for-each force gcd imag-part
            inexact->exact inexact? input-port? integer->char integer?
            interaction-environment lcm length list list->string list->vector list-ref
            list-tail list? load log magnitude make-polar make-rectangular make-string
            make-vector map max member memq memv min modulo negative? newline not
            null-environment null? number->string number? numerator odd? open-input-file
            open-output-file output-port? pair? peek-char positive? procedure? quotient
            rational? rationalize read read-char real-part real? remainder reverse round
            scheme-report-environment set-car! set-cdr! sin sqrt string string->list
            string->number string->symbol string-append string-ci<=? string-ci<? string-ci=?
            string-ci>=? string-ci>? string-copy string-fill! string-length string-ref
            string-set! string<=? string<? string=? string>=? string>? string? substring
            symbol->string symbol? tan truncate values vector vector->list vector-fill!
            vector-length vector-ref vector-set! vector? with-input-from-file
            with-output-to-file write write-char zero?
        ",
    }

    fn assert_syntax_program(program: &str) {
        let result = eval_test_program(program, Env::new())
            .unwrap_or_else(|error| panic!("Scheme error in {}: {:?}", program, error));
        assert!(matches!(result, Expr::Boolean(true)), "{}", program);
    }

    #[test]
    fn test_prefixed_base_syntax_bindings() {
        assert_syntax_program(r#"(import (prefix
              (only (scheme base)
                ... => _ and begin case cond cond-expand define define-record-type define-syntax
                define-values do else guard if include include-ci lambda let let* let*-values
                let-syntax let-values letrec letrec* letrec-syntax or parameterize quasiquote quote
                set! syntax-error syntax-rules unless unquote unquote-splicing when null? eq?)
              base:))
            (base:define-syntax choose
              (base:syntax-rules ()
                ((_ value) (base:if value (base:quote chosen) (base:quote skipped)))))
            (base:let ((input (base:quote (a b))))
              (base:cond
                ((base:null? input) #f)
                (base:else (base:eq? (choose input) (base:quote chosen)))))"#);
    }

    #[test]
    fn test_prefixed_case_lambda_syntax_binding() {
        assert_syntax_program(r#"(import (only (scheme base) =)
                                         (prefix (only (scheme case-lambda) case-lambda) case:))
            (= ((case:case-lambda (() 0) ((x) x)) 42) 42)"#);
    }

    #[test]
    fn test_prefixed_lazy_syntax_bindings() {
        assert_syntax_program(r#"(import (only (scheme base) =)
                                         (prefix (only (scheme lazy) delay delay-force force) lazy:))
            (= (lazy:force (lazy:delay-force (lazy:delay 42))) 42)"#);
    }

    #[test]
    fn test_prefixed_r5rs_syntax_bindings() {
        assert_syntax_program(r#"(import (prefix
              (only (scheme r5rs)
                ... => _ and begin case cond define define-syntax delay do else if lambda let
                let* let-syntax letrec letrec-syntax or quasiquote quote set! syntax-rules
                + = apply list)
              r5:))
            (r5:define-syntax build
              (r5:syntax-rules ()
                ((_ first second) (r5:list first second))))
            (r5:and
              (r5:cond ((build 20 22) r5:=> (r5:lambda (xs)
                                             (r5:= (r5:apply r5:+ xs) 42)))
                       (r5:else #f))
              (r5:cond (#f #f) (r5:else #t)))"#);
    }
}

mod r7rs_processes {
    use super::{scheme_file_name, TestDirectory};
    use std::process::Command;
    use std::time::{Duration, Instant};

    const TAIL_PROGRAM: &str =
        "(let loop ((n 25000)) (if (zero? n) #t (apply loop (list (- n 1)))))";

    #[derive(Clone, Copy)]
    enum ChildExpectation {
        Boolean(bool),
        SuccessExit,
        FailureExit,
    }

    fn exit_program(procedure: &str, argument: &str, after: &std::path::Path) -> String {
        format!(
            "(import (scheme base) (scheme file) (scheme process-context))
             (let ((out (open-output-file {filename})))
               (dynamic-wind
                 (lambda () #t)
                 (lambda ()
                   (dynamic-wind (lambda () #t)
                                 (lambda () ({procedure} {argument}))
                                 (lambda () (write-char #\\i out) (flush-output-port out))))
                 (lambda () (write-char #\\o out) (flush-output-port out))))",
            filename = scheme_file_name(after)
        )
    }

    fn run_copper_child(program: &str, expectation: ChildExpectation) {
        let directory = TestDirectory::new();
        let entered = directory.0.join("entered");
        let returned = directory.0.join("returned");
        let log = directory.0.join("stderr");
        let child_name = concat!(module_path!(), "::copper_probe_child")
            .split_once("::")
            .unwrap()
            .1;
        let expected_value = match expectation {
            ChildExpectation::Boolean(true) => "true",
            ChildExpectation::Boolean(false) => "false",
            ChildExpectation::SuccessExit | ChildExpectation::FailureExit => "exit",
        };
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", child_name, "--ignored", "--nocapture"])
            .env("COPPER_R7RS_PROBE", program)
            .env("COPPER_R7RS_STARTED", &entered)
            .env("COPPER_R7RS_RETURNED", &returned)
            .env("COPPER_R7RS_EXPECTED_VALUE", expected_value)
            .env("COPPER_R7RS_CONTEXT_PRESENT", "test-value")
            .env_remove("COPPER_R7RS_CONTEXT_ABSENT")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::fs::File::create(&log).unwrap())
            .spawn()
            .expect("could not start the isolated Copper test");

        let start = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().expect("could not check the Copper test") {
                break status;
            }
            if start.elapsed() > Duration::from_secs(15) {
                let _ = child.kill();
                let _ = child.wait();
                panic!("Copper test timed out: {}", program);
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        assert!(entered.is_file(), "isolated test {} did not run", child_name);
        let passed = match expectation {
            ChildExpectation::Boolean(_) => status.success() && returned.is_file(),
            ChildExpectation::SuccessExit => status.success() && !returned.exists(),
            ChildExpectation::FailureExit => {
                status.code().is_some() && !status.success() && !returned.exists()
            }
        };
        assert!(
            passed,
            "isolated Copper test failed ({}): {}\n{}",
            status,
            program,
            std::fs::read_to_string(log).unwrap_or_default()
        );
    }

    #[test]
    #[ignore = "only run directly by the process and tail-call tests"]
    fn copper_probe_child() {
        use crate::{env::Env, types::Expr};

        let Ok(program) = std::env::var("COPPER_R7RS_PROBE") else {
            return;
        };
        let entered = std::env::var_os("COPPER_R7RS_STARTED").unwrap();
        let returned = std::env::var_os("COPPER_R7RS_RETURNED").unwrap();
        std::fs::write(entered, b"started").unwrap();
        let result = std::panic::catch_unwind(|| super::eval_test_program(&program, Env::new()));
        std::fs::write(returned, b"returned").unwrap();
        let expected = std::env::var("COPPER_R7RS_EXPECTED_VALUE")
            .unwrap()
            .parse::<bool>()
            .expect("Copper returned from a Scheme exit procedure");
        assert!(
            matches!(result.expect("Copper evaluator panicked").unwrap(), Expr::Boolean(value) if value == expected)
        );
    }

    pub(super) fn assert_isolated_boolean(program: &str, expected: bool) {
        run_copper_child(program, ChildExpectation::Boolean(expected));
    }

    pub(super) fn assert_isolated_base_boolean(expression: &str, expected: bool) {
        assert_isolated_boolean(&format!("(import (scheme base))\n{}", expression), expected);
    }

    pub(super) fn assert_isolated_result(setup: &str, expression: &str, expected: &str) {
        assert_isolated_boolean(
            &format!("{}\n{}", setup, super::r7rs_check(expression, expected)),
            true,
        );
    }

    #[test]
    fn test_datum_label_constructs_cycle_in_program_source() {
        assert_isolated_base_boolean(
            r#"(let ((x '#0=(head . #0#))) (and (eq? (cdr x) x) (eq? (car x) 'head)))"#,
            true,
        );
    }

    #[test]
    fn test_read_builds_a_cycle_crossing_a_pair_and_vector() {
        assert_isolated_boolean(
            r##"(import (scheme base) (scheme read))
                (let* ((pair (read (open-input-string "#0=(start . #(#0#))")))
                       (items (cdr pair)))
                  (and (eq? (car pair) 'start)
                       (vector? items)
                       (eq? pair (vector-ref items 0))))"##,
            true,
        );
    }

    #[test]
    fn test_current_ports_route_default_io() {
        assert_isolated_result(
            "(import (scheme base))",
            r#"(let ((in (open-input-string "ab"))
                     (out (open-output-string))
                     (err (open-output-string)))
                 (parameterize ((current-input-port in) (current-output-port out)
                                (current-error-port err))
                   (write-char (read-char))
                   (write-char (peek-char) (current-error-port)))
                 (list (read-char in) (get-output-string out) (get-output-string err)))"#,
            r#"(#\b "a" "b")"#,
        );
    }

    #[test]
    fn test_copper_eval_can_define_and_update_an_interaction_binding() {
        // Copper's interaction environment includes define and set!.
        assert_isolated_boolean(
            r#"(import (scheme base) (scheme repl) (scheme eval))
               (let ((target (interaction-environment)))
                 (eval '(define copper-test-eval-value 41) target)
                 (let ((before (eval 'copper-test-eval-value target)))
                   (eval '(set! copper-test-eval-value 42) target)
                   (and (= before 41) (= (eval 'copper-test-eval-value target) 42))))"#,
            true,
        );
    }

    #[test]
    fn list_predicate_rejects_a_cycle() {
        assert_isolated_base_boolean("(let ((xs (list 1))) (set-cdr! xs xs) (list? xs))", false);
    }

    #[test]
    fn map_terminates_with_a_finite_list_and_a_circular_list() {
        assert_isolated_base_boolean(
            r#"(let ((cycle (list 4 5)))
                 (set-cdr! (cdr cycle) cycle)
                 (equal? (map + cycle '(1 2 3 4)) '(5 7 7 9)))"#,
            true,
        );
    }

    #[test]
    fn for_each_terminates_with_a_finite_list_and_a_circular_list() {
        assert_isolated_base_boolean(
            r#"(let ((cycle (list 'a 'b)) (seen '()))
                 (set-cdr! (cdr cycle) cycle)
                 (for-each (lambda (n symbol) (set! seen (cons (list n symbol) seen)))
                   '(1 2 3) cycle)
                 (equal? (reverse seen) '((1 a) (2 b) (3 a))))"#,
            true,
        );
    }

    #[test]
    fn test_mutual_tail_calls_in_cond_and_short_circuit_contexts() {
        assert_isolated_base_boolean(
            r#"(letrec ((even-step (lambda (n)
                                      (cond ((zero? n) #t)
                                            (else (odd-step (- n 1))))))
                        (odd-step (lambda (n)
                                    (and (> n 0) (even-step (- n 1))))))
                 (and (even-step 25000) (not (even-step 25001))))"#,
            true,
        );
    }

    #[test]
    fn test_recursive_force_memoizes_the_first_completed_result() {
        assert_isolated_boolean(
            r#"(import (scheme base) (scheme lazy))
               (let ((count 0))
                 (letrec ((p (delay
                              (begin
                                (set! count (+ count 1))
                                (if (= count 1) (+ 1 (force p)) 42)))))
                   (and (= (force p) 42) (= (force p) 42) (= count 2))))"#,
            true,
        );
    }

    #[test]
    fn test_apply_preserves_proper_tail_calls() {
        assert_isolated_base_boolean(TAIL_PROGRAM, true);
    }

    #[test]
    fn test_call_with_values_calls_consumer_in_tail_position() {
        assert_isolated_base_boolean(
            r#"(let loop ((n 25000) (flag #t))
                 (if (zero? n)
                     flag
                     (call-with-values (lambda () (values (- n 1) flag)) loop)))"#,
            true,
        );
    }

    #[test]
    fn test_call_cc_calls_its_procedure_in_tail_position() {
        assert_isolated_base_boolean(
            r#"(let loop ((n 25000))
                 (if (zero? n)
                     #t
                     (call/cc (lambda (escape) (loop (- n 1))))))"#,
            true,
        );
    }

    #[test]
    fn test_cond_and_case_arrow_clauses_call_procedures_in_tail_position() {
        assert_isolated_base_boolean(
            r#"(let loop ((n 25000))
                 (if (even? n)
                     (cond ((zero? n) #t)
                           ((- n 1) => loop))
                     (case n
                       (else => (lambda (value) (loop (- value 1)))))))"#,
            true,
        );
    }

    #[test]
    fn test_eval_evaluates_its_expression_in_tail_position() {
        assert_isolated_boolean(
            r#"(import (scheme base) (scheme eval))
               (let ((step
                      '(lambda (self n)
                         (if (= n 0)
                             #t
                             (eval (list self (list 'quote self) (- n 1))
                                   (environment '(only (scheme base) lambda if = - list quote)
                                                '(only (scheme eval) eval environment)))))))
                 (eval (list step (list 'quote step) 4096)
                       (environment '(only (scheme base) lambda if = - list quote)
                                    '(only (scheme eval) eval environment))))"#,
            true,
        );
    }

    #[test]
    fn test_delay_force_allows_a_long_chain_of_promises() {
        assert_isolated_boolean(
            r#"(import (scheme base) (scheme lazy))
               (letrec ((walk (lambda (n)
                                (if (zero? n)
                                    (delay 42)
                                    (delay-force (walk (- n 1)))))))
                 (= (force (walk 25000)) 42))"#,
            true,
        );
    }

    #[test]
    fn test_display_terminates_on_cyclic_objects() {
        assert_isolated_boolean(
            r#"(import (scheme base) (scheme write))
               (let ()
                 (define-record-type <node> (make-node next) node? (next node-next set-next!))
                 (define (prints? object)
                   (let ((out (open-output-string)))
                     (display object out)
                     (positive? (string-length (get-output-string out)))))
                 (let* ((node (make-node #f))
                        (pair (cons node '()))
                        (items (vector pair)))
                   (set-next! node items)
                   (set-cdr! pair pair)
                   (and (prints? pair) (prints? items) (prints? node))))"#,
            true,
        );
    }

    #[test]
    fn test_process_context_reports_known_and_missing_environment_variables() {
        assert_isolated_boolean(
            r#"(import (scheme base) (scheme process-context))
               (let ((present (get-environment-variable "COPPER_R7RS_CONTEXT_PRESENT"))
                     (absent (get-environment-variable "COPPER_R7RS_CONTEXT_ABSENT"))
                     (entry (assoc "COPPER_R7RS_CONTEXT_PRESENT" (get-environment-variables))))
                 (and (equal? present "test-value")
                      (eq? absent #f)
                      (equal? entry '("COPPER_R7RS_CONTEXT_PRESENT" . "test-value"))))"#,
            true,
        );
    }

    #[test]
    fn test_exit_without_argument_reports_success_and_unwinds() {
        let directory = TestDirectory::new();
        let after = directory.0.join("after");
        run_copper_child(&exit_program("exit", "", &after), ChildExpectation::SuccessExit);
        assert_eq!(std::fs::read(&after).unwrap(), b"io");
    }

    #[test]
    fn test_emergency_exit_without_argument_reports_success_without_unwinding() {
        let directory = TestDirectory::new();
        let after = directory.0.join("after");
        run_copper_child(&exit_program("emergency-exit", "", &after), ChildExpectation::SuccessExit);
        assert!(std::fs::read(&after).unwrap().is_empty());
    }

    #[test]
    fn test_emergency_exit_reports_failure_without_unwinding() {
        let directory = TestDirectory::new();
        let after = directory.0.join("after");
        run_copper_child(&exit_program("emergency-exit", "#f", &after), ChildExpectation::FailureExit);
        assert!(std::fs::read(&after).unwrap().is_empty());
    }

    #[test]
    fn test_exit_unwinds_pending_dynamic_wind_after_thunks_in_order() {
        let directory = TestDirectory::new();
        let after = directory.0.join("after");
        run_copper_child(&exit_program("exit", "#t", &after), ChildExpectation::SuccessExit);
        assert_eq!(std::fs::read(&after).unwrap(), b"io".to_vec());
    }

    #[test]
    fn test_exit_reports_failure_and_still_unwinds_dynamic_wind() {
        let directory = TestDirectory::new();
        let after = directory.0.join("after");
        run_copper_child(&exit_program("exit", "#f", &after), ChildExpectation::FailureExit);
        assert_eq!(std::fs::read(&after).unwrap(), b"io".to_vec());
    }

    #[test]
    fn test_emergency_exit_skips_pending_dynamic_wind_after_thunks() {
        let directory = TestDirectory::new();
        let after = directory.0.join("after");
        run_copper_child(
            &exit_program("emergency-exit", "#t", &after),
            ChildExpectation::SuccessExit,
        );
        assert!(std::fs::read(&after).unwrap().is_empty());
    }
}
