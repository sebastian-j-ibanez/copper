// Copyright (c) 2025 Sebastian Ibanez
// Author: Sebastian Ibanez
// Created: 2025-07-11

//! Unit test module.
//!
//! Tests named test_copper_* exercise Copper-specific diagnostics or extensions.

fn assert_scheme_number(expression: &str, expected: &str) {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};

    let source = format!("(eqv? {} {})", expression, expected);
    let result = parse_and_eval(source, Env::standard_env()).unwrap();
    assert!(
        matches!(result, Expr::Boolean(true)),
        "{} should return the same number and exactness as {}",
        expression,
        expected
    );
}

#[test]
fn test_add() {
    assert_scheme_number(r#"(+ 1 2)"#, "3");
}

#[test]
fn test_sub() {
    assert_scheme_number(r#"(- 5 2)"#, "3");
}

#[test]
fn test_mult() {
    assert_scheme_number(r#"(* 2 3)"#, "6");
}

#[test]
fn test_div() {
    assert_scheme_number(r#"(/ 4 2)"#, "2");
}

#[test]
fn test_multiline_nested_arithmetic() {
    assert_scheme_number("(+ 1\n  (* 2\n     2)\n)", "5");
}

#[test]
fn test_expt() {
    assert_scheme_number(r#"(expt 2 3)"#, "8");
}

#[test]
fn test_expt_zero_exponent() {
    assert_scheme_number(r#"(expt 5 0)"#, "1");
}

#[test]
fn test_expt_rational_base() {
    assert_scheme_number(r#"(expt 1/2 2)"#, "1/4");
}

#[test]
fn test_string_append() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(string-append \"hello \" \" world!\")".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "\"hello  world!\"");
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
fn test_let_basic() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(let ((x 5)) x)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "5");
}

#[test]
fn test_let_multiple_bindings() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(let ((x 3) (y 4)) (+ x y))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "7");
}

#[test]
fn test_let_evaluated_binding_value() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(let ((x (+ 1 2))) x)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "3");
}

#[test]
fn test_let_multiple_body_expressions() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((x 5)) (set! x (+ x 1)) (* x 2))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "12");
}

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
fn test_let_bindings_use_outer_env() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((x 10)) (let ((x 1) (y x)) (list x y)))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(1 10)");
}

#[test]
fn test_let_body_uses_lambda() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(let ((f (lambda (x) (* x x)))) (f 6))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "36");
}

#[test]
fn test_let_nested() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(let ((x 1)) (let ((y 2)) (+ x y)))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "3");
}

#[test]
fn test_copper_let_missing_body_errors() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(let ((x 5)))".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_let_ill_formed_binding_errors() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(let (x) x)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_let_empty_bindings() {
    use crate::{env::Env, parser::parse_and_eval};
    // R7RS 4.2.2: (let () body) is valid — body runs in an empty local scope and
    // yields the body's value.
    let env = Env::standard_env();
    let result = parse_and_eval("(let () (+ 1 2))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "3");
}

// Let* bindings

#[test]
fn test_let_star_basic() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(let* ((x 5)) x)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "5");
}

#[test]
fn test_let_star_sequential_binding() {
    use crate::{env::Env, parser::parse_and_eval};
    // The key let* feature: later bindings can reference earlier ones.
    let env = Env::standard_env();
    let result = parse_and_eval("(let* ((x 1) (y (+ x 1))) y)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "2");
}

#[test]
fn test_let_star_multiple_body_expressions() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let* ((x 5)) (set! x (+ x 1)) (* x 2))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "12");
}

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
fn test_let_star_rebinds_same_name() {
    use crate::{env::Env, parser::parse_and_eval};
    // let* allows re-binding the same name in a later binding.
    let env = Env::standard_env();
    let result = parse_and_eval("(let* ((x 1) (x (+ x 1))) x)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "2");
}

#[test]
fn test_let_star_nested() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(let* ((x 1)) (let* ((y 2)) (+ x y)))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "3");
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
fn test_let_star_body_uses_lambda() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result =
        parse_and_eval("(let* ((f (lambda (x) (* x x)))) (f 6))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "36");
}

#[test]
fn test_copper_let_star_missing_body_errors() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(let* ((x 5)))".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_let_star_ill_formed_binding_errors() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(let* (x) x)".to_string(), env);
    assert!(result.is_err());
}

// Letrec bindings

#[test]
fn test_letrec_basic() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(letrec ((x 5)) x)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "5");
}

#[test]
fn test_letrec_multiple_bindings() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(letrec ((x 3) (y 4)) (+ x y))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "7");
}

#[test]
fn test_letrec_multiple_body_expressions() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(letrec ((x 5)) (set! x (+ x 1)) (* x 2))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "12");
}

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
fn test_letrec_lambda_binding() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result =
        parse_and_eval("(letrec ((f (lambda (x) (* x x)))) (f 6))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "36");
}

#[test]
fn test_letrec_self_recursion() {
    use crate::{env::Env, parser::parse_and_eval};
    // letrec allows a binding to refer to itself.
    let env = Env::standard_env();
    let result = parse_and_eval(
        "(letrec ((fact (lambda (n) (if (eqv? n 0) 1 (* n (fact (- n 1))))))) (fact 5))"
            .to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "120");
}

#[test]
fn test_letrec_mutual_recursion() {
    use crate::{env::Env, parser::parse_and_eval};
    // Classic letrec use case: mutually recursive even?/odd?.
    let env = Env::standard_env();
    let result = parse_and_eval(
        "(letrec ((my-even? (lambda (n) (if (eqv? n 0) #t (my-odd? (- n 1))))) \
                  (my-odd?  (lambda (n) (if (eqv? n 0) #f (my-even? (- n 1)))))) \
           (list (my-even? 10) (my-even? 7) (my-odd? 7) (my-odd? 10)))"
            .to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(#t #f #t #f)");
}

#[test]
fn test_letrec_nested() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result =
        parse_and_eval("(letrec ((x 1)) (letrec ((y 2)) (+ x y)))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "3");
}

#[test]
fn test_copper_letrec_missing_body_errors() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(letrec ((x 5)))".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_letrec_ill_formed_binding_errors() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(letrec (x) x)".to_string(), env);
    assert!(result.is_err());
}

// Letrec* bindings

#[test]
fn test_letrec_star_basic() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(letrec* ((x 5)) x)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "5");
}

#[test]
fn test_letrec_star_multiple_bindings() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(letrec* ((x 3) (y 4)) (+ x y))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "7");
}

#[test]
fn test_letrec_star_sequential_binding() {
    use crate::{env::Env, parser::parse_and_eval};
    // The key letrec* feature: later bindings can reference earlier ones.
    let env = Env::standard_env();
    let result = parse_and_eval("(letrec* ((x 1) (y (+ x 1))) y)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "2");
}

#[test]
fn test_letrec_star_multiple_body_expressions() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(letrec* ((x 5)) (set! x (+ x 1)) (* x 2))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "12");
}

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
fn test_letrec_star_lambda_binding() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        "(letrec* ((f (lambda (x) (* x x)))) (f 6))".to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "36");
}

#[test]
fn test_letrec_star_self_recursion() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        "(letrec* ((fact (lambda (n) (if (eqv? n 0) 1 (* n (fact (- n 1))))))) (fact 5))"
            .to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "120");
}

#[test]
fn test_letrec_star_later_binding_uses_lambda() {
    use crate::{env::Env, parser::parse_and_eval};
    // A later binding can call a lambda defined in an earlier binding.
    let env = Env::standard_env();
    let result = parse_and_eval(
        "(letrec* ((double (lambda (x) (* x 2))) (y (double 5))) y)".to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "10");
}

#[test]
fn test_letrec_star_nested() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        "(letrec* ((x 1)) (letrec* ((y 2)) (+ x y)))".to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "3");
}

#[test]
fn test_copper_letrec_star_missing_body_errors() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(letrec* ((x 5)))".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_letrec_star_ill_formed_binding_errors() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(letrec* (x) x)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_letrec_star_mutual_recursion() {
    use crate::{env::Env, parser::parse_and_eval};
    // Both names are in scope throughout. The closures read their bindings
    // after the initializers have run in order.
    let env = Env::standard_env();
    let result = parse_and_eval(
        "(letrec* ((my-even? (lambda (n) (if (eqv? n 0) #t (my-odd? (- n 1))))) \
                   (my-odd?  (lambda (n) (if (eqv? n 0) #f (my-even? (- n 1)))))) \
           (my-even? 10))"
            .to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_lambda_immediate_invocation_multiple_body_expressions() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"((lambda (x) (set! x (+ x 1)) (set! x (* x 2)) x) 5)"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "12");
}

#[test]
fn test_new_list() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(list 1 2 3)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(1 2 3)");
}

#[test]
fn test_new_list_empty() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    let result = parse_and_eval("(list)".to_string(), env).unwrap();
    assert!(matches!(result, Expr::Null));
}

#[test]
fn test_cons() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(cons 1 (list 2 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(1 2 3)");
}

#[test]
fn test_list_append() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(append (list 1 2) (list 3 4))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(1 2 3 4)");
}

#[test]
fn test_list_length() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(length (list 1 2 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "3");
}

#[test]
fn test_car() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(car (list 1 2 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "1");
}

#[test]
fn test_cdr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(cdr (list 1 2 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(2 3)");
}

#[test]
fn test_abs_positive_number() {
    assert_scheme_number(r#"(abs 5)"#, "5");
}

#[test]
fn test_abs_negative_number() {
    assert_scheme_number(r#"(abs -7)"#, "7");
}

#[test]
fn test_abs_zero() {
    assert_scheme_number(r#"(abs 0)"#, "0");
}

#[test]
fn test_abs_rational() {
    assert_scheme_number(r#"(abs -3/4)"#, "3/4");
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

// Math Functions

#[test]
fn test_modulo() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(modulo 10 3)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "1");
}

#[test]
fn test_ceil() {
    assert_scheme_number(r#"(ceiling 3.2)"#, "4.0");
}

#[test]
fn test_floor() {
    assert_scheme_number(r#"(floor 3.8)"#, "3.0");
}

#[test]
fn test_min() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(min 3 1 4 1 5)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "1");
}

#[test]
fn test_max() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(max 3 1 4 1 5)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "5");
}

// String Functions

#[test]
fn test_string_length() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(string-length \"hello\")".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "5");
}

// `string` procedure (R7RS 6.7): (string char ...) builds a string from its chars.
// These previously carried `make_string` names but never exercised `make-string`.

#[test]
fn test_string_proc_empty() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(string)".to_string(), env).unwrap();
    assert_eq!(result.formatted(), "");
}

#[test]
fn test_string_proc_from_char() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(string #\\a)".to_string(), env).unwrap();
    assert_eq!(result.formatted(), "a");
}

#[test]
fn test_string_proc_multiple_chars() {
    use crate::{env::Env, parser::parse_and_eval};
    // (string #\a #\b #\c) ⇒ "abc"
    let env = Env::standard_env();
    let result = parse_and_eval("(string #\\a #\\b #\\c)".to_string(), env).unwrap();
    assert_eq!(result.formatted(), "abc");
}

// Boolean Functions

#[test]
fn test_not_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(not #t)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_not_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(not #f)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_and_all_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(and #t #t #t)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_and_one_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(and #t #f #t)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_or_all_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(or #f #f #f)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_or_one_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(or #f #t #f)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_and_empty() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(and)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_and_returns_last_value() {
    // (and) returns the last truthy value, not just #t
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(and 1 2 3)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "3");
}

#[test]
fn test_and_short_circuits_on_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((touched #f)) (let ((value (and #f (begin (set! touched #t) #t)))) (list value touched)))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(#f #f)");
}

#[test]
fn test_or_empty() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(or)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_or_returns_first_truthy_value() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(or #f 5 7)"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "5");
}

#[test]
fn test_or_short_circuits_on_truthy() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((touched #f)) (let ((value (or 1 (begin (set! touched #t) 2)))) (list value touched)))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(1 #f)");
}

// List Functions

#[test]
fn test_cadr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(cadr (list 1 2 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "2");
}

#[test]
fn test_reverse() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(reverse (list 1 2 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(3 2 1)");
}

// Pair Functions

#[test]
fn test_cons_pair() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(cons 1 2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(1 . 2)");
}

#[test]
fn test_car_pair() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(car (cons 1 2))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "1");
}

#[test]
fn test_cdr_pair() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(cdr (cons 1 2))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "2");
}

// Conversion Functions

#[test]
fn test_number_to_string() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    let result = parse_and_eval("(number->string 42)".to_string(), env).unwrap();
    assert!(matches!(result, Expr::String(_)));
    let text = result.formatted();
    let lowercase = text.to_ascii_lowercase();
    for prefix in ["#b", "#o", "#d", "#x"] {
        assert!(!lowercase.contains(prefix));
    }
    assert_scheme_number("(string->number (number->string 42))", "42");
}

#[test]
fn test_string_to_number() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(string->number \"42\")".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "42");
}

#[test]
fn test_string_to_symbol() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(string->symbol \"foo\")".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "foo");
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
fn test_string_to_list() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(string->list \"hello\")".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(#\\h #\\e #\\l #\\l #\\o)");
}

#[test]
fn test_string_to_list_empty() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    let result = parse_and_eval("(string->list \"\")".to_string(), env).unwrap();
    assert!(matches!(result, Expr::Null));
}

#[test]
fn test_string_to_vector() {
    use crate::{env::Env, parser::parse_and_eval};
    // R7RS 6.7: (string->vector "abc") ⇒ a vector of the string's chars.
    let env = Env::standard_env();
    let result = parse_and_eval("(string->vector \"abc\")".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#(#\\a #\\b #\\c)");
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
fn test_list_to_vector() {
    use crate::{env::Env, parser::parse_and_eval};
    // R7RS 6.8: (list->vector (list 1 2 3)) ⇒ #(1 2 3).
    let env = Env::standard_env();
    let result = parse_and_eval("(list->vector (list 1 2 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#(1 2 3)");
}

#[test]
fn test_vector_to_list() {
    use crate::{env::Env, parser::parse_and_eval};
    // R7RS 6.8: (vector->list (vector 1 2 3)) ⇒ (1 2 3).
    let env = Env::standard_env();
    let result = parse_and_eval("(vector->list (vector 1 2 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(1 2 3)");
}

#[test]
fn test_vector_to_list_with_start() {
    use crate::{env::Env, parser::parse_and_eval};
    // R7RS 6.8: vector->list takes an optional start; (vector->list #(1 2 3 4) 2) ⇒ (3 4).
    let env = Env::standard_env();
    let result = parse_and_eval("(vector->list (vector 1 2 3 4) 2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(3 4)");
}

#[test]
fn test_vector_to_list_with_start_and_end() {
    use crate::{env::Env, parser::parse_and_eval};
    // R7RS 6.8: (vector->list #(1 2 3 4 5) 1 3) ⇒ (2 3).
    let env = Env::standard_env();
    let result = parse_and_eval("(vector->list (vector 1 2 3 4 5) 1 3)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(2 3)");
}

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
fn test_symbol_predicate() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(symbol? 'foo)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_string_predicate() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(string? \"hello\")".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_char_predicate() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(char? #\\a)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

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
fn test_boolean_predicate() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(boolean? #t)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_list_predicate() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(list? (list 1 2 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_pair_predicate() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(pair? (cons 1 2))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_procedure_predicate() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(procedure? +)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_number_predicate() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(number? 42)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_real_predicate() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(real? 3.14)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_rational_predicate() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(rational? 1/2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_complex_predicate() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(complex? 1+2i)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_integer_predicate() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(integer? 42)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_even_predicate() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(even? 4)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_odd_predicate() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(odd? 3)".to_string(), env).unwrap();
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
fn test_quote_empty_list() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(cons 1 '())".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(1)");
}

#[test]
fn test_parameter_is_procedure() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(procedure? (make-parameter 10))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "#t");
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
fn test_parameterize_affects_lambda_call() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval(r#"(define p (make-parameter 10))"#.to_string(), env.clone()).unwrap();
    parse_and_eval(r#"(define (get-p) (p))"#.to_string(), env.clone()).unwrap();
    let result = parse_and_eval(
        r#"(let ((during (parameterize ((p 50)) (get-p)))) (list during (get-p)))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(50 10)");
}

#[test]
fn test_copper_make_parameter_wrong_args() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(make-parameter)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_make_parameter_too_many_args() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(make-parameter 1 + 2)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_make_parameter_invalid_converter() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(make-parameter 10 42)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_parameter_predicate_wrong_args() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(parameter?)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_parameter_predicate_too_many_args() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(parameter? 1 2)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_parameterize_non_parameter() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(parameterize ((42 10)) (+ 1 1))".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_parameterize_malformed_binding() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p (make-parameter 1))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(parameterize ((p)) (p))".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_parameterize_no_body() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define p (make-parameter 1))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(parameterize ((p 10)))".to_string(), env);
    assert!(result.is_err());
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
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    parse_and_eval(r#"(define p (open-output-string))"#.to_string(), env.clone()).unwrap();
    parse_and_eval(r#"(define x (list 1 2 3))"#.to_string(), env.clone()).unwrap();
    parse_and_eval(r#"(set-cdr! (cddr x) x)"#.to_string(), env.clone()).unwrap();
    parse_and_eval(r#"(write-shared x p)"#.to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(get-output-string p)".to_string(), env.clone()).unwrap();
    assert!(matches!(result, Expr::String(_)));
    let output = result.formatted();
    assert!(output.contains('=') && output.contains('#'));
    parse_and_eval(format!("(define actual '{}\n)", output), env.clone()).unwrap();
    let result = parse_and_eval(r#"(and (equal? (list (car actual) (cadr actual) (caddr actual)) '(1 2 3))
                  (eqv? (cdddr actual) actual))"#.to_string(), env).unwrap();
    assert!(matches!(result, Expr::Boolean(true)));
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

#[test]
fn test_write_cyclic() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    let env = Env::standard_env();
    parse_and_eval(r#"(define p (open-output-string))"#.to_string(), env.clone()).unwrap();
    parse_and_eval(r#"(define x (list 1 2 3))"#.to_string(), env.clone()).unwrap();
    parse_and_eval(r#"(set-cdr! (cddr x) x)"#.to_string(), env.clone()).unwrap();
    parse_and_eval(r#"(write x p)"#.to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(get-output-string p)".to_string(), env.clone()).unwrap();
    assert!(matches!(result, Expr::String(_)));
    let output = result.formatted();
    assert!(output.contains('=') && output.contains('#'));
    parse_and_eval(format!("(define actual '{}\n)", output), env.clone()).unwrap();
    let result = parse_and_eval(r#"(and (equal? (list (car actual) (cadr actual) (caddr actual)) '(1 2 3))
                  (eqv? (cdddr actual) actual))"#.to_string(), env).unwrap();
    assert!(matches!(result, Expr::Boolean(true)));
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

#[test]
fn test_caar() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '((a b) c d) -> caar = a
    let result = parse_and_eval("(caar '((a b) c d))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "a");
}

#[test]
fn test_cdar() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '((a b) c d) -> cdar = (b)
    let result = parse_and_eval("(cdar '((a b) c d))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(b)");
}

#[test]
fn test_cddr() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    // '(a b c) -> cddr = (c)
    let result = parse_and_eval("(cddr '(a b c))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(c)");
}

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
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(quasiquote a b)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_quasiquote_unquote_unbound_variable() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("`(a ,unbound-var)".to_string(), env);
    assert!(result.is_err());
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
fn test_eqv_exact_numbers_equal() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(eqv? 2 2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_eqv_exact_and_inexact_differ() {
    use crate::{env::Env, parser::parse_and_eval};
    // (eqv? 2 2.0) => #f: an exact and an inexact number are never eqv?.
    let env = Env::standard_env();
    let result = parse_and_eval("(eqv? 2 2.0)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_eqv_empty_lists() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(eqv? '() '())".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_eqv_different_types() {
    use crate::{env::Env, parser::parse_and_eval};
    // (eqv? #f 'nil) => #f
    let env = Env::standard_env();
    let result = parse_and_eval("(eqv? #f 'nil)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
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
fn test_eqv_distinct_pairs_same_contents() {
    use crate::{env::Env, parser::parse_and_eval};
    // (eqv? (cons 1 2) (cons 1 2)) => #f: equal contents, distinct locations.
    let env = Env::standard_env();
    let result = parse_and_eval("(eqv? (cons 1 2) (cons 1 2))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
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
fn test_eqv_distinct_vectors_same_contents() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(eqv? (vector 1 2) (vector 1 2))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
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
fn test_eqv_distinct_bytevectors_same_contents() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        "(eqv? (bytevector 1 2 3) (bytevector 1 2 3))".to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_eqv_same_procedure() {
    use crate::{env::Env, parser::parse_and_eval};
    // (eqv? car car) => #t: same native procedure, equal location tags.
    let env = Env::standard_env();
    let result = parse_and_eval("(eqv? car car)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_eqv_distinct_procedures() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(eqv? car cdr)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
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
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    assert!(parse_and_eval("(eqv? 1)".to_string(), env.clone()).is_err());
    assert!(parse_and_eval("(eqv? 1 2 3)".to_string(), env).is_err());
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
fn test_equal_empty_lists() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(equal? '() '())".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_equal_strings_same_contents() {
    use crate::{env::Env, parser::parse_and_eval};
    // Unlike eqv?, equal? compares strings by their contents.
    let env = Env::standard_env();
    let result = parse_and_eval("(equal? \"abc\" \"abc\")".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_equal_strings_different_contents() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(equal? \"abc\" \"abd\")".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_equal_lists_same_contents() {
    use crate::{env::Env, parser::parse_and_eval};
    // Distinct allocations with equal contents are equal? (but not eqv?).
    let env = Env::standard_env();
    let result = parse_and_eval("(equal? (list 1 2 3) (list 1 2 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_equal_lists_different_contents() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(equal? (list 1 2 3) (list 1 2 4))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_equal_lists_different_lengths() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(equal? (list 1 2) (list 1 2 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_equal_quoted_lists() {
    use crate::{env::Env, parser::parse_and_eval};
    // R7RS: (equal? '(a (b) c) '(a (b) c)) => #t
    let env = Env::standard_env();
    let result = parse_and_eval("(equal? '(a (b) c) '(a (b) c))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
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
fn test_equal_vectors_same_contents() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(equal? (vector 1 2 3) (vector 1 2 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_equal_vectors_different_contents() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(equal? (vector 1 2) (vector 1 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_equal_nested_vectors() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        "(equal? (vector 1 (vector 2 3)) (vector 1 (vector 2 3)))".to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_equal_bytevectors_same_contents() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        "(equal? (bytevector 1 2 3) (bytevector 1 2 3))".to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_equal_bytevectors_different_contents() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        "(equal? (bytevector 1 2) (bytevector 1 3))".to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_equal_mixed_nested() {
    use crate::{env::Env, parser::parse_and_eval};
    // Exercises recursion through a list containing a string and a vector.
    let env = Env::standard_env();
    let result = parse_and_eval(
        "(equal? (list 1 \"a\" (vector 2 3)) (list 1 \"a\" (vector 2 3)))".to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "#t");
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
fn test_equal_falls_back_to_eqv_on_atoms() {
    use crate::{env::Env, parser::parse_and_eval};
    // On non-compound values equal? agrees with eqv?.
    let env = Env::standard_env();
    let result = parse_and_eval("(equal? car car)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_copper_equal_wrong_arg_count() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    assert!(parse_and_eval("(equal? 1)".to_string(), env.clone()).is_err());
    assert!(parse_and_eval("(equal? 1 2 3)".to_string(), env).is_err());
}

// equal? Edge Cases

#[test]
fn test_equal_improper_vs_proper_list() {
    use crate::{env::Env, parser::parse_and_eval};
    // (1 . 2) and (1 2) have the same car but cdrs of different types
    // (an atom vs. a pair). The direct car/cdr recursion must distinguish
    // them; an iter-based comparison would treat both as the one-element [1].
    let env = Env::standard_env();
    let result = parse_and_eval("(equal? '(1 . 2) '(1 2))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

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
fn test_equal_cyclic_pair_self_reference() {
    use crate::{env::Env, parser::parse_and_eval};
    // Without the assumed-set, (equal? x x) on a cyclic x recurses forever.
    let env = Env::standard_env();
    parse_and_eval("(define x (list 1 2 3))".to_string(), env.clone()).unwrap();
    parse_and_eval("(set-cdr! (cddr x) x)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(equal? x x)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_equal_distinct_cyclic_pairs_same_shape() {
    use crate::{env::Env, parser::parse_and_eval};
    // Two separately allocated cyclic lists with identical structure.
    // The bisimulation hallmark: they unfold to the same infinite sequence,
    // so equal? must return #t.
    let env = Env::standard_env();
    parse_and_eval("(define a (list 1 2 3))".to_string(), env.clone()).unwrap();
    parse_and_eval("(set-cdr! (cddr a) a)".to_string(), env.clone()).unwrap();
    parse_and_eval("(define b (list 1 2 3))".to_string(), env.clone()).unwrap();
    parse_and_eval("(set-cdr! (cddr b) b)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(equal? a b)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_equal_distinct_cyclic_pairs_differ_inside_cycle() {
    use crate::{env::Env, parser::parse_and_eval};
    // Two cyclic lists differing at one position inside the cycle.
    // A concrete witness of difference must surface even though the
    // structures are infinite when unfolded.
    let env = Env::standard_env();
    parse_and_eval("(define a (list 1 2 3))".to_string(), env.clone()).unwrap();
    parse_and_eval("(set-cdr! (cddr a) a)".to_string(), env.clone()).unwrap();
    parse_and_eval("(define b (list 1 2 4))".to_string(), env.clone()).unwrap();
    parse_and_eval("(set-cdr! (cddr b) b)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(equal? a b)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_equal_cyclic_pairs_different_periods_same_unfolding() {
    use crate::{env::Env, parser::parse_and_eval};
    // a is a period-1 cycle of just 1; b is a period-2 cycle of 1 1.
    // Both unfold to the infinite sequence 1 1 1 1 ..., so coinductively
    // equal? must return #t even though the in-memory graphs have
    // different shapes.
    let env = Env::standard_env();
    parse_and_eval("(define a (list 1))".to_string(), env.clone()).unwrap();
    parse_and_eval("(set-cdr! a a)".to_string(), env.clone()).unwrap();
    parse_and_eval("(define b (list 1 1))".to_string(), env.clone()).unwrap();
    parse_and_eval("(set-cdr! (cdr b) b)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(equal? a b)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_equal_cyclic_vector_self_reference() {
    use crate::{env::Env, parser::parse_and_eval};
    // Self-referencing vector compared with itself.
    let env = Env::standard_env();
    parse_and_eval("(define v (vector 1 2 3))".to_string(), env.clone()).unwrap();
    parse_and_eval("(vector-set! v 1 v)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(equal? v v)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_equal_distinct_cyclic_vectors() {
    use crate::{env::Env, parser::parse_and_eval};
    // Two distinct cyclic vectors with the same shape are equal?;
    // changing a non-cyclic slot makes them unequal.
    let env = Env::standard_env();
    parse_and_eval("(define a (vector 1 2))".to_string(), env.clone()).unwrap();
    parse_and_eval("(vector-set! a 1 a)".to_string(), env.clone()).unwrap();
    parse_and_eval("(define b (vector 1 2))".to_string(), env.clone()).unwrap();
    parse_and_eval("(vector-set! b 1 b)".to_string(), env.clone()).unwrap();
    let same = parse_and_eval("(equal? a b)".to_string(), env.clone()).unwrap();
    assert_eq!(same.to_string(), "#t");

    parse_and_eval("(define c (vector 9 2))".to_string(), env.clone()).unwrap();
    parse_and_eval("(vector-set! c 1 c)".to_string(), env.clone()).unwrap();
    let diff = parse_and_eval("(equal? a c)".to_string(), env).unwrap();
    assert_eq!(diff.to_string(), "#f");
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
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(set-car! 5 1)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_set_car_wrong_arg_count_errors() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x (list 1 2 3))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(set-car! x)".to_string(), env);
    assert!(result.is_err());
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
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(set-cdr! 5 1)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_set_cdr_wrong_arg_count_errors() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x (list 1 2 3))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(set-cdr! x)".to_string(), env);
    assert!(result.is_err());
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
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(file-exists? 42)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_file_exists_wrong_arg_count() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(file-exists?)".to_string(), env);
    assert!(result.is_err());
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
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(delete-file 42)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_delete_file_wrong_arg_count() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(delete-file)".to_string(), env);
    assert!(result.is_err());
}

// with-input-from-file

#[test]
fn test_with_input_from_file_reads_line() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    use std::fs;
    let directory = TestDirectory::new();
    let path = directory.0.join("test.txt");
    let filename = scheme_file_name(&path);
    fs::write(&path, "hello\n").unwrap();
    let env = Env::standard_env();
    let result = parse_and_eval(
        format!(
            "(with-input-from-file {} (lambda () (read-line)))",
            filename
        ),
        env,
    )
    .unwrap();
    assert!(matches!(result, Expr::String(_)));
    assert_eq!(result.formatted(), "hello");
}

#[test]
fn test_with_input_from_file_reads_char() {
    use crate::{env::Env, parser::parse_and_eval, types::Expr};
    use std::fs;
    let directory = TestDirectory::new();
    let path = directory.0.join("test.txt");
    let filename = scheme_file_name(&path);
    fs::write(&path, "abc").unwrap();
    let env = Env::standard_env();
    let result = parse_and_eval(
        format!(
            r#"(eqv? (with-input-from-file {} (lambda () (read-char))) #\a)"#,
            filename
        ),
        env,
    )
    .unwrap();
    assert!(matches!(result, Expr::Boolean(true)));
}

#[test]
fn test_with_input_from_file_returns_thunk_value() {
    use crate::{env::Env, parser::parse_and_eval};
    use std::fs;
    let directory = TestDirectory::new();
    let path = directory.0.join("test.txt");
    let filename = scheme_file_name(&path);
    fs::write(&path, "x").unwrap();
    let env = Env::standard_env();
    // The thunk reads a char (consuming from the file port) and then returns 99;
    // with-input-from-file should return the thunk's return value.
    let result = parse_and_eval(
        format!(
            "(with-input-from-file {} (lambda () (read-char) 99))",
            filename
        ),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "99");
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
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        "(with-input-from-file 42 (lambda () (read-line)))".to_string(),
        env,
    );
    assert!(result.is_err());
}

#[test]
fn test_copper_with_input_from_file_wrong_arg_count() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(with-input-from-file)".to_string(), env);
    assert!(result.is_err());
}

// with-output-to-file

#[test]
fn test_with_output_to_file_writes_and_returns_thunk_value() {
    use crate::{env::Env, parser::parse_and_eval};
    use std::fs;
    let directory = TestDirectory::new();
    let path = directory.0.join("test.txt");
    let filename = scheme_file_name(&path);
    let env = Env::standard_env();
    let result = parse_and_eval(
        format!(
            "(with-output-to-file {} (lambda () (write-string \"copper\") 99))",
            filename
        ),
        env,
    )
    .unwrap();
    let written = fs::read_to_string(&path).unwrap();
    assert_eq!(result.to_string(), "99");
    assert_eq!(written, "copper");
}

#[test]
fn test_with_output_to_file_writes_char() {
    use crate::{env::Env, parser::parse_and_eval};
    use std::fs;
    let directory = TestDirectory::new();
    let path = directory.0.join("test.txt");
    let filename = scheme_file_name(&path);
    let env = Env::standard_env();
    parse_and_eval(
        format!(
            "(with-output-to-file {} (lambda () (write-char #\\z)))",
            filename
        ),
        env,
    )
    .unwrap();
    let written = fs::read_to_string(&path).unwrap();
    assert_eq!(written, "z");
}

#[test]
fn test_copper_with_output_to_file_wrong_arg_type() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        "(with-output-to-file 42 (lambda () (display \"x\")))".to_string(),
        env,
    );
    assert!(result.is_err());
}

#[test]
fn test_copper_with_output_to_file_wrong_arg_count() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(with-output-to-file)".to_string(), env);
    assert!(result.is_err());
}

// set! mutation

#[test]
fn test_set_basic() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((x 1)) (set! x 42) x)"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "42");
}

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
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(set! undefined-var 1)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_set_ill_formed_errors() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 0)".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("(set! x)".to_string(), env);
    assert!(result.is_err());
}

// when

#[test]
fn test_when_true_runs_body() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 0)".to_string(), env.clone()).unwrap();
    parse_and_eval("(when #t (set! x 42))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "42");
}

#[test]
fn test_when_false_skips_body() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 0)".to_string(), env.clone()).unwrap();
    parse_and_eval("(when #f (set! x 99))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "0");
}

#[test]
fn test_when_multiple_body_expressions() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((x 0)) (when #t (set! x 10) (set! x (+ x 5))) x)"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "15");
}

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
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(when)".to_string(), env);
    assert!(result.is_err());
}

// unless

#[test]
fn test_unless_false_runs_body() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 0)".to_string(), env.clone()).unwrap();
    parse_and_eval("(unless #f (set! x 42))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "42");
}

#[test]
fn test_unless_true_skips_body() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define x 0)".to_string(), env.clone()).unwrap();
    parse_and_eval("(unless #t (set! x 99))".to_string(), env.clone()).unwrap();
    let result = parse_and_eval("x".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "0");
}

#[test]
fn test_unless_multiple_body_expressions() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((x 0)) (unless #f (set! x 10) (set! x (+ x 5))) x)"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "15");
}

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
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(unless)".to_string(), env);
    assert!(result.is_err());
}

// Numeric comparison: =

#[test]
fn test_num_eq_equal_integers() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(= 1 1)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_num_eq_unequal_integers() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(= 1 2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_num_eq_multiple_equal() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(= 5 5 5)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_num_eq_multiple_one_differs() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(= 5 5 6)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_num_eq_integer_and_float() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(= 1 1.0)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_num_eq_rational() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(= 1/2 1/2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_num_eq_rational_unequal() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(= 1/2 1/3)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

// Numeric comparison: <

#[test]
fn test_lt_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(< 1 2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_lt_equal_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(< 2 2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_lt_greater_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(< 3 2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_lt_chained_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(< 1 2 3 4)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_lt_chained_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(< 1 2 2 4)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_lt_negative() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(< -5 0)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_lt_rational() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(< 1/3 1/2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

// Numeric comparison: >

#[test]
fn test_gt_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(> 3 2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_gt_equal_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(> 2 2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_gt_less_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(> 1 2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_gt_chained_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(> 4 3 2 1)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_gt_chained_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(> 4 3 3 1)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_gt_negative() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(> 0 -5)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_gt_rational() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(> 1/2 1/3)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

// Numeric comparison: <=

#[test]
fn test_lte_less_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(<= 1 2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_lte_equal_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(<= 2 2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_lte_greater_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(<= 3 2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_lte_chained_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(<= 1 2 2 3)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_lte_chained_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(<= 1 2 1 3)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_lte_negative() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(<= -5 -5)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_lte_rational() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(<= 1/3 1/2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

// Numeric comparison: >=

#[test]
fn test_gte_greater_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(>= 3 2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_gte_equal_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(>= 2 2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_gte_less_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(>= 1 2)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_gte_chained_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(>= 3 2 2 1)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_gte_chained_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(>= 3 2 3 1)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_gte_negative() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(>= -5 -5)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_gte_rational() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(>= 1/2 1/3)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

// zero? positive? negative?

#[test]
fn test_zero_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(zero? 0)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_zero_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(zero? 1)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_zero_float() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(zero? 0.0)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_positive_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(positive? 1)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_positive_zero_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(positive? 0)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_positive_negative_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(positive? -1)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_negative_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(negative? -1)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_negative_zero_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(negative? 0)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_negative_positive_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(negative? 1)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

// boolean=?

#[test]
fn test_copper_boolean_eq_non_boolean_argument() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(boolean=? #t 42)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_boolean_eq_both_true() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(boolean=? #t #t)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_boolean_eq_both_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(boolean=? #f #f)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_boolean_eq_mixed() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(boolean=? #t #f)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_boolean_eq_three_same() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(boolean=? #t #t #t)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_boolean_eq_three_mixed() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(boolean=? #t #t #f)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

// --- if (R7RS 4.1.5) ---

#[test]
fn test_if_true_branch() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((skipped #t)) (let ((value (if #t 1 (begin (set! skipped #f) 2)))) (list value skipped)))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(1 #t)");
}

#[test]
fn test_if_false_branch() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((skipped #t)) (let ((value (if #f (begin (set! skipped #f) 1) 2))) (list value skipped)))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(2 #t)");
}

#[test]
fn test_if_truthy_non_boolean() {
    // Any value other than #f is true, so 0 selects the consequent.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(if 0 'yes 'no)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "yes");
}

#[test]
fn test_if_one_armed_true() {
    // R7RS 4.1.5: (if <test> <consequent>) is valid; a true test yields the consequent.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(if #t 'yes)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "yes");
}

// --- cond (R7RS 4.2.1) ---

#[test]
fn test_cond_first_match() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((skipped #t)) (let ((value (cond (#t 1) ((begin (set! skipped #f) #t) 2)))) (list value skipped)))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(1 #t)");
}

#[test]
fn test_cond_later_match() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(cond (#f 1) (#t 2))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "2");
}

#[test]
fn test_cond_computed_test() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(cond ((> 3 2) 'yes))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "yes");
}

#[test]
fn test_cond_truthy_non_boolean() {
    // A clause test of any non-#f value selects the clause; 1 is true.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(cond (1 'yes))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "yes");
}

#[test]
fn test_cond_else_clause() {
    // R7RS 4.2.1: else is the catch-all when no earlier test is true.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(cond (#f 1) (else 2))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "2");
}

// --- begin (R7RS 4.2.3) ---

#[test]
fn test_begin_sequences_side_effects() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((x 0)) (begin (set! x 10) (set! x (+ x 5)) x))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "15");
}

// --- arithmetic identity / arity (R7RS 6.2.6) ---

#[test]
fn test_add_identity() {
    // (+) ⇒ 0 (additive identity).
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(+)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "0");
}

#[test]
fn test_mult_identity() {
    // (*) ⇒ 1 (multiplicative identity).
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(*)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "1");
}

#[test]
fn test_sub_unary_negation() {
    // (- z) ⇒ negation.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(- 5)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "-5");
}

#[test]
fn test_div_unary_reciprocal() {
    assert_scheme_number(r#"(/ 2)"#, "1/2");
}

#[test]
fn test_copper_sub_no_args_errors() {
    // R7RS: (-) requires at least one argument; zero args is an error.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(-)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_div_no_args_errors() {
    // R7RS: (/) requires at least one argument; zero args is an error.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(/)".to_string(), env);
    assert!(result.is_err());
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

#[test]
fn test_append_three_lists() {
    // append is variadic.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(append (list 1) (list 2) (list 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(1 2 3)");
}

#[test]
fn test_vector_append_empty() {
    // R7RS 6.8: (vector-append) ⇒ #().
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(vector-append)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#()");
}

#[test]
fn test_bytevector_append_empty() {
    // R7RS 6.9: (bytevector-append) ⇒ #u8().
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(bytevector-append)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#u8()");
}

// --- min / max (R7RS 6.2.6) ---

#[test]
fn test_max_inexact_result() {
    assert_scheme_number(r#"(max 3 4.0)"#, "4.0");
}

#[test]
fn test_min_single_arg() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(min 5)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "5");
}

#[test]
fn test_copper_max_no_args_errors() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(max)".to_string(), env);
    assert!(result.is_err());
}

// --- modulo sign semantics (R7RS 6.2.6: result takes the sign of the divisor) ---

#[test]
fn test_modulo_negative_dividend() {
    // (modulo -7 3) ⇒ 2 (sign follows the divisor, unlike remainder).
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(modulo -7 3)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "2");
}

#[test]
fn test_modulo_negative_divisor() {
    // (modulo 7 -3) ⇒ -2.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(modulo 7 -3)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "-2");
}

// --- predicate negatives & numeric tower (R7RS 6.2, 6.3) ---

#[test]
fn test_integer_predicate_on_float() {
    // 3.0 is an integer (an integer-valued real).
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(integer? 3.0)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_list_predicate_improper() {
    // An improper (dotted) pair is not a list.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(list? (cons 1 2))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_list_predicate_empty() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(list? '())".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#t");
}

#[test]
fn test_pair_predicate_empty_list() {
    // (pair? '()) ⇒ #f.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(pair? '())".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_char_alphabetic_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(char-alphabetic? #\\5)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_symbol_predicate_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(symbol? 42)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_string_predicate_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(string? 42)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_number_predicate_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(number? \"x\")".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

#[test]
fn test_procedure_predicate_false() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(procedure? 42)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

// --- conversion edge cases (R7RS 6.2.6) ---

#[test]
fn test_string_to_number_failure_returns_false() {
    // R7RS: string->number returns #f when the string is not a number — it must not error.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(string->number \"abc\")".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#f");
}

// --- vector operations, direct (R7RS 6.8) ---

#[test]
fn test_vector_ref_direct() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(vector-ref (vector 10 20 30) 1)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "20");
}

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
fn test_vector_length_direct() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(vector-length (vector 1 2 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "3");
}

#[test]
fn test_make_vector_with_fill() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(make-vector 3 0)".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#(0 0 0)");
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

#[test]
fn test_vector_copy_direct() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(vector-copy (vector 1 2 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#(1 2 3)");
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
fn test_apply_empty_list() {
    // Empty final list with no leading args: proc is called with zero arguments.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(apply + '())".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "0");
}

#[test]
fn test_apply_leading_args_with_empty_list() {
    // Leading args with an empty final list: only the leading args are passed.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(apply + 1 2 '())".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "3");
}

#[test]
fn test_apply_user_lambda() {
    // apply must work with user-defined procedures, not just builtins.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result =
        parse_and_eval("(apply (lambda (x y) (* x y)) (list 3 4))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "12");
}

#[test]
fn test_copper_apply_last_arg_not_list_errors() {
    // The final argument to apply must be a list.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(apply + 1 2 3)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_apply_non_procedure_errors() {
    // The first argument to apply must be a procedure.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(apply 5 (list 1 2))".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_copper_apply_missing_args_errors() {
    // apply requires at least a procedure and a final list argument.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(apply +)".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_apply_preserves_argument_order() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    for source in ["(apply list '(10 3 2))", "(apply list 10 '(3 2))"] {
        let result = parse_and_eval(source.to_string(), env.clone()).unwrap();
        assert_eq!(result.to_string(), "(10 3 2)", "{}", source);
    }
}

#[test]
fn test_copper_apply_improper_list_errors() {
    // Copper diagnoses an improper final argument; R7RS requires a proper list.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(apply + 1 '(2 . 3))".to_string(), env);
    assert!(result.is_err());
}

#[test]
fn test_map_single_list() {
    // R7RS 6.10: map applies proc element-wise and returns a list of the results.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(map (lambda (x) (* x x)) '(1 2 3))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "(1 4 9)");
}

#[test]
fn test_map_empty_list() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((count 0))
             (let ((result (map (lambda (x) (set! count (+ count 1)) x) '())))
               (list result count)))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(() 0)");
}

#[test]
fn test_map_multiple_lists() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(map list '(1 2 3) '(4 5 6))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "((1 4) (2 5) (3 6))");
}

#[test]
fn test_map_stops_at_shortest_list() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(list (map list '(1 2 3) '(10 20)) (map list '(1 2) '(10 20 30)))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(((1 10) (2 20)) ((1 10) (2 20)))");
}

#[test]
fn test_for_each_calls_in_order() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((seen '()))
             (for-each (lambda (x) (set! seen (cons x seen)))
               '(1 2 3))
             seen)"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(3 2 1)");
}

#[test]
fn test_for_each_multiple_lists() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((seen '()))
             (for-each (lambda (a b) (set! seen (cons (list a b) seen)))
               '(1 2 3) '(4 5 6))
             seen)"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "((3 6) (2 5) (1 4))");
}

#[test]
fn test_for_each_empty_list() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((seen '()))
             (for-each (lambda (x) (set! seen (cons x seen)))
               '())
             seen)"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "()");
}

#[test]
fn test_for_each_stops_at_shortest_list() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((seen '()))
             (for-each (lambda (a b) (set! seen (cons (list a b) seen)))
               '(1 2 3) '(10 20))
             seen)"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "((2 20) (1 10))");
}

#[test]
fn test_string_for_each_applies_proc_to_each_char() {
    // R7RS 6.10: proc is applied to each character in order, for its side effects.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define s \"\")".to_string(), env.clone()).unwrap();
    parse_and_eval(
        "(string-for-each (lambda (c) (set! s (string-append s (string c)))) \"abc\")".to_string(),
        env.clone(),
    )
    .unwrap();
    let result = parse_and_eval("s".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "\"abc\"");
}

#[test]
fn test_string_for_each_multiple_strings() {
    // R7RS 6.10: with more than one string, proc receives one character from each.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    parse_and_eval("(define s \"\")".to_string(), env.clone()).unwrap();
    parse_and_eval(
        "(string-for-each (lambda (a b) (set! s (string-append s (string a) (string b)))) \"ad\" \"be\")".to_string(),
        env.clone(),
    )
    .unwrap();
    let result = parse_and_eval("s".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "\"abde\"");
}

#[test]
fn test_string_for_each_empty_string() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((seen '()))
             (string-for-each (lambda (c) (set! seen (cons c seen)))
               "")
             seen)"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "()");
}

#[test]
fn test_string_for_each_stops_at_shortest_string() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((seen '()))
             (string-for-each (lambda (a b) (set! seen (cons (list a b) seen)))
               "ad" "bef")
             seen)"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "((#\\d #\\e) (#\\a #\\b))");
}

#[test]
fn test_vector_for_each_calls_in_order() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((seen '()))
             (vector-for-each (lambda (x) (set! seen (cons x seen)))
               (vector 1 2 3))
             seen)"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(3 2 1)");
}

#[test]
fn test_vector_for_each_multiple_vectors() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((seen '()))
             (vector-for-each (lambda (a b) (set! seen (cons (list a b) seen)))
               (vector 1 2 3) (vector 4 5 6))
             seen)"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "((3 6) (2 5) (1 4))");
}

#[test]
fn test_vector_for_each_empty_vector() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((seen '()))
             (vector-for-each (lambda (x) (set! seen (cons x seen)))
               (vector))
             seen)"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "()");
}

#[test]
fn test_vector_for_each_stops_at_shortest_vector() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(let ((seen '()))
             (vector-for-each (lambda (a b) (set! seen (cons (list a b) seen)))
               (vector 1 2 3) (vector 10 20))
             seen)"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "((2 20) (1 10))");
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
fn test_string_map_multiple_strings() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(string-map (lambda (a b) (if (eqv? a #\a) b a)) "ad" "be")"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "\"bd\"");
}

#[test]
fn test_string_map_empty_string() {
    // R7RS 6.10: mapping over an empty string yields the empty string.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(string-map (lambda (c) c) \"\")".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "\"\"");
}

#[test]
fn test_string_map_stops_at_shortest_string() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(list (string-map (lambda (a b) (if (eqv? a #\a) b a)) "ad" "bef")
               (string-map (lambda (a b) (if (eqv? a #\a) b a)) "adf" "be"))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(\"bd\" \"bd\")");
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

#[test]
fn test_vector_map_multiple_vectors() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(vector-map list (vector 1 2 3) (vector 4 5 6))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "#((1 4) (2 5) (3 6))");
}

#[test]
fn test_vector_map_empty_vector() {
    // R7RS 6.10: mapping over an empty vector yields the empty vector.
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval("(vector-map (lambda (x) x) (vector))".to_string(), env).unwrap();
    assert_eq!(result.to_string(), "#()");
}

#[test]
fn test_vector_map_stops_at_shortest_vector() {
    use crate::{env::Env, parser::parse_and_eval};
    let env = Env::standard_env();
    let result = parse_and_eval(
        r#"(list (vector-map list (vector 1 2 3) (vector 10 20))
               (vector-map list (vector 1 2) (vector 10 20 30)))"#.to_string(),
        env,
    )
    .unwrap();
    assert_eq!(result.to_string(), "(#((1 10) (2 20)) #((1 10) (2 20)))");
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
