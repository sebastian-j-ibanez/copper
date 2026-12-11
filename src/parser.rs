// Copyright (c) 2025 Sebastian Ibanez
// Author: Sebastian Ibanez
// Created: 2025-07-10

//! Functions that parse text and convert s-expressions to data types.

use std::rc::Rc;

use crate::env::{Env, EnvRef, try_borrow_mut_env};
use crate::error::Error;
use crate::types::{BOOLEAN_FALSE_STR, BOOLEAN_TRUE_STR, Expr, Number, Pair, Parameter, Vector};
use crate::{macros, types};

type Cont = Option<Rc<Node>>;

#[derive(Debug, Clone)]
enum State {
    Eval(Expr, EnvRef, Cont),
    Return(Expr, Cont),
}

impl State {
    pub fn new_eval(expr: Expr, env: EnvRef, node: Node) -> State {
        State::Eval(expr, env, Some(Rc::new(node)))
    }
}

#[derive(Debug, Clone)]
enum Node {
    Application(Application),
    If(If),
    Define(Define),
    Set(Set),
    Quasiquote(Quasiquote),
    Begin(Begin),
    Let(Let),
    LetBinding(LetBindingEval),
    LetStar(LetStar),
    LetStarBinding(LetStarBinding),
}

#[derive(Debug, Clone)]
struct Application {
    done: Vec<Expr>,
    pending: Vec<Expr>,
    env: EnvRef,
    next: Cont,
}

#[derive(Debug, Clone)]
struct If {
    if_branch: Expr,
    else_branch: Option<Expr>,
    env: EnvRef,
    next: Cont,
}

#[derive(Debug, Clone)]
struct Define {
    name: String,
    env: EnvRef,
    next: Cont,
}

#[derive(Debug, Clone)]
struct Set {
    name: String,
    env: EnvRef,
    next: Cont,
}

#[derive(Debug, Clone)]
struct Quasiquote {
    state: QState,
    env: EnvRef,
    next: Cont,
}

#[derive(Debug, Clone)]
enum QState {
    Inspect,
    Collect(Collect),
}

#[derive(Debug, Clone)]
struct Collect {
    cont_type: ContainerType,
    done: Vec<Expr>,
    pending: Vec<Expr>,
}

#[derive(Debug, Clone)]
enum ContainerType {
    List,
    Vector,
}

#[derive(Debug, Clone)]
struct Begin {
    body_expr: Vec<Expr>,
    env: EnvRef,
    next: Cont,
}

#[derive(Debug, Clone)]
struct Let {
    params: Vec<(String, Expr)>,
    body_expr: Vec<Expr>,
    outer_env: EnvRef,
    local_env: EnvRef,
    next: Cont,
}

/// Evaluate and collect parameters and their values.
#[derive(Debug, Clone)]
struct LetBindingEval {
    name: String,
    params: Vec<(String, Expr)>,
    evaluated_expr: Vec<(String, Expr)>,
    local_env: EnvRef,
    outer_env: EnvRef,
    next: Cont,
}

/// Insert parameters and their values into the local env.
#[derive(Debug, Clone)]
struct LetBindingInsert {
    name: String,
    params: Vec<(String, Expr)>,
    local_env: EnvRef,
    next: Cont,
}

#[derive(Debug, Clone)]
struct LetStar {
    params: Vec<(String, Expr)>,
    body_expr: Vec<Expr>,
    outer_env: EnvRef,
    local_env: EnvRef,
    next: Cont,
}

#[derive(Debug, Clone)]
struct LetStarBinding {
    name: String,
    local_env: EnvRef,
    next: Cont,
}

impl Node {
    /// Construct `Node::If` from `args`.
    ///
    /// Expects the form:
    /// ```scm
    /// (if <expression>
    ///   <value if true>
    ///   <optional value if false>)
    /// ```
    pub fn if_from(args: &[Expr], env: EnvRef, next: Cont) -> Result<(Expr, Node), Error> {
        match args {
            [expr, if_expr] => Ok((
                expr.clone(),
                Node::If(If {
                    if_branch: if_expr.clone(),
                    else_branch: None,
                    env: env.clone(),
                    next: next.clone(),
                }),
            )),
            [expr, if_expr, else_expr] => Ok((
                expr.clone(),
                Node::If(If {
                    if_branch: if_expr.clone(),
                    else_branch: Some(else_expr.clone()),
                    env: env.clone(),
                    next: next.clone(),
                }),
            )),
            _ => return Err(Error::new("ill-formed special form")),
        }
    }

    /// Construct `Node::Define` from `args`.
    ///
    /// Returns the current `Expr` to eval, and the next `Node`.
    ///
    /// Expects the form:
    /// ```scm
    /// (define <name> <value>)
    /// ```
    pub fn define_from(args: &[Expr], env: EnvRef, next: Cont) -> Result<(Expr, Node), Error> {
        match args {
            [Expr::Symbol(name), value] => Ok((
                value.clone(),
                Node::Define(Define {
                    name: name.clone(),
                    env: env.clone(),
                    next: next,
                }),
            )),
            _ => return Err(Error::new("ill-formed special form")),
        }
    }

    /// Construct `Node::Set` from `args`.
    ///
    /// Returns the current `Expr` to eval, and the next `Node`.
    ///
    /// Expectes the form:
    /// ```scm
    /// (set <name> <value>)
    /// ```
    pub fn set_from(args: &[Expr], env: EnvRef, next: Cont) -> Result<(Expr, Node), Error> {
        match args {
            [Expr::Symbol(name), value] => Ok((
                value.clone(),
                Node::Set(Set {
                    name: name.clone(),
                    env: env.clone(),
                    next: next,
                }),
            )),
            _ => return Err(Error::new("ill-formed special form")),
        }
    }

    pub fn quote_from(args: &[Expr]) -> Result<Expr, Error> {
        match args {
            [expr] => Ok(expr.clone()),
            _ => Err(Error::new("ill-formed special form")),
        }
    }

    pub fn quasiquote_from(args: &[Expr], env: EnvRef, next: Cont) -> Result<(Expr, Node), Error> {
        match args {
            [arg] => Ok((
                arg.clone(),
                Node::Quasiquote(Quasiquote {
                    state: QState::Inspect,
                    env: env.clone(),
                    next,
                }),
            )),
            _ => Err(Error::new("ill-formed special form")),
        }
    }

    pub fn lambda_from(args: &[Expr], env: EnvRef) -> Result<Expr, Error> {
        match args {
            // expected format:
            // params  body
            // (x y) (+ x y)
            [Expr::Pair(parameters), body @ ..] => {
                let param_string = parameters
                    .iter()
                    .map(|p| {
                        let Expr::Symbol(s) = p else {
                            return Err(Error::new("expected string"));
                        };
                        Ok(s)
                    })
                    .collect::<Result<Vec<_>, Error>>()?;
                let cl = types::Closure::init(env.clone(), param_string, body.to_vec());
                Ok(Expr::Closure(Rc::new(cl)))
            }
            _ => Err(Error::new("ill-formed special form")),
        }
    }

    pub fn begin_from(args: &[Expr], env: EnvRef, next: Cont) -> Result<(Expr, Node), Error> {
        let first = args[0].clone();
        let b = Begin {
            body_expr: args[1..].to_vec(),
            env: env.clone(),
            next: next,
        };
        Ok((first, Node::Begin(b)))
    }

    fn let_from(args: &[Expr], env: EnvRef, next: Cont) -> Result<(Expr, Node), Error> {
        let (params, first_body_expr, rest_body_expr) = match args {
            [Expr::Pair(bindings), body_expressions @ ..] if !body_expressions.is_empty() => {
                let mut params = Vec::new();
                for binding in bindings.iter() {
                    match binding {
                        Expr::Pair(b) => {
                            let items: Vec<Expr> = b.iter().collect();
                            match items.as_slice() {
                                [Expr::Symbol(s), val_expr] => {
                                    params.push((s.clone(), val_expr.clone()));
                                }
                                _ => return Err(Error::new("ill-formed special form")),
                            }
                        }
                        _ => return Err(Error::new("ill-formed special form")),
                    }
                }
                (params, Expr::Null, body_expressions)
            }
            [Expr::Null, body @ ..] if !body.is_empty() => (Vec::new(), Expr::Null, body),
            _ => return Err(Error::new("ill-formed special form")),
        };
        let local_env = Env::local_env(env.clone());
        let l = Let {
            params,
            body_expr: rest_body_expr.to_vec(),
            outer_env: env,
            local_env,
            next,
            evaluated_params: todo!(),
        };
        Ok((first_body_expr, Node::Let(l)))
    }
}

/// Parse s-expression, evaluate it, and return result.
pub fn parse_and_eval(expr: String, env: EnvRef) -> Result<Expr, Error> {
    let tokens = tokenize(expr);
    let (parsed_exp, _) = parse(&tokens)?;
    let evaled_exp = eval(&parsed_exp, env)?;
    Ok(evaled_exp)
}

// Evaluation

pub fn eval(expr: &Expr, env: EnvRef) -> Result<Expr, Error> {
    let mut state = State::Eval(expr.clone(), env.clone(), None);
    loop {
        state = match state {
            State::Eval(expr, env, next) => match expr {
                Expr::Number(_)
                | Expr::String(_)
                | Expr::Char(_)
                | Expr::Boolean(_)
                | Expr::Vector(_)
                | Expr::ByteVector(_)
                | Expr::Procedure(_)
                | Expr::Closure(_)
                | Expr::Port(_)
                | Expr::Parameter(_) => State::Return(expr.clone(), next),
                Expr::Symbol(k) => {
                    let value = env
                        .borrow()
                        .find_value(&k)
                        .ok_or(Error::Message(format!("unbound symbol '{}'", k)))?;
                    State::Return(value, next)
                }
                Expr::Pair(pair) => {
                    let list_elements: Vec<Expr> = pair.iter().collect();

                    let [first, args @ ..] = list_elements.as_slice() else {
                        return Ok(Expr::Null);
                    };

                    eval_pair(first, args, env, next)?
                }
                Expr::Null => State::Return(Expr::Null, next),
                Expr::Eof => State::Return(Expr::Eof, next),
                Expr::Void() => State::Return(Expr::Void(), next),
            },
            State::Return(value, Some(cont)) => match cont.as_ref() {
                Node::Application(app) => eval_apply(app, value)?,
                Node::If(if_node) => eval_if(if_node, value),
                Node::Define(define) => eval_define(define, value)?,
                Node::Set(set) => eval_set(set, value)?,
                Node::Quasiquote(qq) => eval_quasiquote(qq, value)?,
                Node::Begin(b) => eval_begin(b, value)?,
                Node::Let(l) => eval_let(l, value)?,
                Node::LetBinding(lb) => eval_let_binding(lb, value)?,
                Node::LetStar(ls) => eval_let_star(ls, value)?,
                Node::LetStarBinding(lsb) => eval_let_star_binding(lsb, value)?,
            },
            State::Return(value, None) => return Ok(value),
        };
    }
}

fn eval_pair(first: &Expr, args: &[Expr], env: EnvRef, next: Cont) -> Result<State, Error> {
    if let Expr::Symbol(s) = first {
        match s.as_str() {
            "if" => {
                let (expr, node) = Node::if_from(args, env.clone(), next)?;
                return Ok(State::new_eval(expr.clone(), env.clone(), node));
            }
            "define" => {
                let (expr, node) = Node::define_from(args, env.clone(), next)?;
                return Ok(State::new_eval(expr.clone(), env, node));
            }
            "set!" => {
                let (expr, node) = Node::set_from(args, env.clone(), next)?;
                return Ok(State::new_eval(expr.clone(), env, node));
            }
            "quote" => {
                let expr = Node::quote_from(args)?;
                return Ok(State::Return(expr.clone(), next));
            }
            "quasiquote" => {
                let (expr, node) = Node::quasiquote_from(args, env.clone(), next)?;
                return Ok(State::Return(expr.clone(), Some(Rc::new(node))));
            }
            "lambda" => {
                let closure = Node::lambda_from(args, env)?;
                return Ok(State::Return(closure.clone(), next));
            }
            "begin" => {
                let (expr, begin_node) = Node::begin_from(args, env.clone(), next)?;
                return Ok(State::new_eval(expr.clone(), env, begin_node));
            }
            "let" => {
                let (expr, node) = Node::let_from(args, env.clone(), next)?;
                return Ok(State::new_eval(expr, env, node));
            }
            _ => {}
        }
    }

    let apply_frame = Application {
        done: vec![],
        pending: args.to_vec(),
        env: env.clone(),
        next,
    };

    Ok(State::Eval(
        first.clone(),
        env.clone(),
        Some(Rc::new(Node::Application(apply_frame))),
    ))
}

fn eval_apply(app: &Application, expr: Expr) -> Result<State, Error> {
    let mut updated_done = app.done.clone();
    updated_done.push(expr);

    let state = match app.pending.as_slice() {
        // If there are any pending expressions,
        // evaluate them before we evaluate the application node.
        [first, rest @ ..] => {
            let new_frame = Application {
                done: updated_done,
                pending: rest.to_vec(),
                env: app.env.clone(),
                next: app.next.clone(),
            };
            State::Eval(
                first.clone(),
                app.env.clone(),
                Some(Rc::new(Node::Application(new_frame))),
            )
        }
        // All pending expressions are evaluated,
        // now we can perform the application.
        _ => {
            let (first, args) = match updated_done.as_slice() {
                [first, args @ ..] => (first, args),
                _ => return Err(Error::new("empty application")),
            };

            let result = match first {
                Expr::Procedure(p) => p(args, app.env.clone())?,
                Expr::Closure(cl) => {
                    if args.len() != cl.parameters.len() {
                        return Err(Error::Message(format!(
                            "wrong number of arguments passed to procedure"
                        )));
                    }

                    let new_env = crate::env::Env::local_env(cl.env.clone());

                    {
                        let mut env_mut = new_env.borrow_mut();
                        for (param, arg) in cl.parameters.iter().zip(args.into_iter()) {
                            env_mut.data.insert(param.clone(), arg.clone());
                        }
                    }

                    match cl.body.first() {
                        Some(expr) => {
                            let begin_node = Node::Begin(Begin {
                                body_expr: cl.body.iter().skip(1).map(|e| e.clone()).collect(),
                                env: new_env.clone(),
                                next: app.next.clone(),
                            });
                            return Ok(State::Eval(
                                expr.clone(),
                                new_env,
                                Some(Rc::new(begin_node)),
                            ));
                        }
                        None => {
                            return Err(Error::new("unexpected empty closure"));
                        }
                    }
                }
                e => {
                    return Err(Error::new(&format!("not a function: {}", e)));
                }
            };

            State::Return(result, app.next.clone())
        }
    };

    Ok(state)
}

fn eval_if(if_node: &If, case: Expr) -> State {
    match case {
        Expr::Boolean(false) => {
            if let Some(expr) = if_node.else_branch.clone() {
                State::Eval(expr, if_node.env.clone(), if_node.next.clone())
            } else {
                State::Return(Expr::Void(), if_node.next.clone())
            }
        }
        _ => State::Eval(
            if_node.if_branch.clone(),
            if_node.env.clone(),
            if_node.next.clone(),
        ),
    }
}

fn eval_define(define: &Define, value: Expr) -> Result<State, Error> {
    let mut borrowed_env = define
        .env
        .try_borrow_mut()
        .map_err(|_| Error::new("unable to borrow runtime environment"))?;
    borrowed_env.data.insert(define.name.clone(), value);
    Ok(State::Return(Expr::Void(), define.next.clone()))
}

fn eval_set(set: &Set, value: Expr) -> Result<State, Error> {
    let mut borrowed_env = set
        .env
        .try_borrow_mut()
        .map_err(|_| Error::new("unable to borrow runtime environment"))?;

    if !borrowed_env.set_expr(&set.name, &value)? {
        return Err(Error::new(&format!("unbound variable: {}", &set.name)));
    }

    Ok(State::Return(Expr::Void(), set.next.clone()))
}

fn eval_quasiquote(qq: &Quasiquote, expr: Expr) -> Result<State, Error> {
    let state = match &qq.state {
        QState::Inspect => match expr {
            Expr::Pair(p) => match p.car() {
                Expr::Symbol(s) if s == "unquote" => {
                    let args = p.iter().skip(1).collect::<Vec<Expr>>();
                    let [arg] = args.as_slice() else {
                        return Err(Error::new("ill-formed special form"));
                    };
                    State::Eval(arg.clone(), qq.env.clone(), qq.next.clone())
                }
                _ => {
                    let elements = p.iter().collect::<Vec<Expr>>();
                    collect_next(qq, ContainerType::List, vec![], &elements)
                }
            },
            Expr::Vector(v) => {
                let elements = v.iter().collect::<Vec<Expr>>();
                collect_next(qq, ContainerType::Vector, vec![], &elements)
            }
            _ => State::Return(expr, qq.next.clone()),
        },
        QState::Collect(collect) => {
            let mut done = collect.done.clone();
            done.push(expr);
            collect_next(qq, collect.cont_type.clone(), done, &collect.pending)
        }
    };

    Ok(state)
}

fn eval_begin(b: &Begin, expr: Expr) -> Result<State, Error> {
    let state = if !b.body_expr.is_empty() {
        let next_expr = b.body_expr[0].clone();
        let next_begin = Node::Begin(Begin {
            body_expr: b.body_expr.iter().skip(1).map(|e| e.clone()).collect(),
            env: b.env.clone(),
            next: b.next.clone(),
        });
        State::Eval(next_expr, b.env.clone(), Some(Rc::new(next_begin)))
    } else {
        State::Return(expr, b.next.clone())
    };

    Ok(state)
}

fn eval_let(l: &Let, _value: Expr) -> Result<State, Error> {
    let state = if !l.params.is_empty() {
        let (first, rest) = l
            .params
            .split_first()
            .ok_or(Error::new("ill-formed syntax in let"))?;

        // New Let node without the first parameter.
        let new_l = Let {
            params: rest.to_vec(),
            // TODO: I think I'm overthinking this and can just have a "evaluated_expr"
            // Vec in Let to collect the evaluated parameter values.
            // evaluated_expr: ,
            body_expr: l.body_expr.clone(),
            outer_env: l.outer_env.clone(),
            local_env: l.local_env.clone(),
            next: l.next.clone(),
        };

        // Node to insert evaluated expression in local_env.
        let let_binding_node = LetBindingEval {
            name: first.0.clone(),
            params: todo!(),
            local_env: new_l.local_env.clone(),
            outer_env: new_l.outer_env.clone(),
            next: Some(Rc::new(Node::Let(new_l.clone()))),
        };

        // Eval value with outer_env
        State::new_eval(
            first.1.clone(),
            new_l.outer_env.clone(),
            Node::LetBinding(let_binding_node),
        )
    } else {
        if !l.body_expr.is_empty() {
            let (first, rest) = l
                .body_expr
                .split_first()
                .ok_or(Error::new("ill-formed syntax in let"))?;

            let begin_node = Begin {
                body_expr: rest.to_vec(),
                env: l.local_env.clone(),
                next: l.next.clone(),
            };

            // Eval body expressions in a "begin" construct.
            State::new_eval(first.clone(), l.local_env.clone(), Node::Begin(begin_node))
        } else {
            State::Return(Expr::Null, l.next.clone())
        }
    };

    Ok(state)
}

fn eval_let_binding(lb: &LetBindingEval, value: Expr) -> Result<State, Error> {
    let mut borrowed_env = try_borrow_mut_env(&lb.local_env)?;
    borrowed_env.insert_expr(&lb.name, value);

    Ok(State::Eval(
        Expr::Null,
        lb.local_env.clone(),
        lb.next.clone(),
    ))
}

fn eval_let_star(ls: &LetStar, value: Expr) -> Result<State, Error> {
    let state = if !ls.params.is_empty() {
        let (first, rest) = ls
            .params
            .split_first()
            .ok_or(Error::new("ill-formed syntax in let"))?;

        // New Let node without the first parameter.
        let new_l = LetStar {
            params: rest.to_vec(),
            body_expr: ls.body_expr.clone(),
            outer_env: ls.outer_env.clone(),
            local_env: ls.local_env.clone(),
            next: ls.next.clone(),
        };

        // Node to insert evaluated expression in local_env.
        let let_binding_node = LetStarBinding {
            name: first.0.clone(),
            local_env: new_l.local_env.clone(),
            next: Some(Rc::new(Node::LetStar(new_l.clone()))),
        };

        // Eval value with outer_env
        State::new_eval(
            first.1.clone(),
            new_l.outer_env.clone(),
            Node::LetStarBinding(let_binding_node),
        )
    } else {
        if !ls.body_expr.is_empty() {
            let (first, rest) = ls
                .body_expr
                .split_first()
                .ok_or(Error::new("ill-formed syntax in let"))?;

            let begin_node = Begin {
                body_expr: rest.to_vec(),
                env: ls.local_env.clone(),
                next: ls.next.clone(),
            };

            // Eval body expressions in a "begin" construct.
            State::new_eval(first.clone(), ls.local_env.clone(), Node::Begin(begin_node))
        } else {
            State::Return(Expr::Null, ls.next.clone())
        }
    };

    Ok(state)
}

fn eval_let_star_binding(lsb: &LetStarBinding, value: Expr) -> Result<State, Error> {
    let mut borrowed_env = try_borrow_mut_env(&lsb.local_env)?;
    borrowed_env.insert_expr(&lsb.name, value);

    Ok(State::Eval(
        Expr::Null,
        lsb.local_env.clone(),
        lsb.next.clone(),
    ))
}

/// Inspect the next pending element, or finish the container if none remain.
fn collect_next(
    qq: &Quasiquote,
    cont_type: ContainerType,
    done: Vec<Expr>,
    pending: &[Expr],
) -> State {
    match pending {
        [first, rest @ ..] => {
            let collect_frame = Quasiquote {
                state: QState::Collect(Collect {
                    cont_type,
                    done,
                    pending: rest.to_vec(),
                }),
                env: qq.env.clone(),
                next: qq.next.clone(),
            };
            let inspect_frame = Quasiquote {
                state: QState::Inspect,
                env: qq.env.clone(),
                next: Some(Rc::new(Node::Quasiquote(collect_frame))),
            };
            State::Return(
                first.clone(),
                Some(Rc::new(Node::Quasiquote(inspect_frame))),
            )
        }
        [] => collect_quasiquote_elem(&cont_type, &done, qq.next.clone()),
    }
}

fn collect_quasiquote_elem(cont_type: &ContainerType, done: &[Expr], next: Cont) -> State {
    let result = match cont_type {
        ContainerType::List => Pair::list(done),
        ContainerType::Vector => Expr::Vector(Vector::from(done)),
    };

    State::Return(result, next)
}

/// Apply a parameter object.
/// With no args: returns current value
/// With one arg: sets new value (through converter if present)
fn apply_parameter(param: &Parameter, args: Vec<Expr>, env: EnvRef) -> Result<Expr, Error> {
    let key = param.id.to_string();

    match args.as_slice() {
        // Get current value
        [] => env
            .borrow()
            .find_param_id(&key)
            .ok_or_else(|| Error::Message(format!("parameter {} not initialized", param.id))),
        // Set new value
        [new_value] => {
            let value_to_store = if let Some(ref converter) = param.converter {
                // Apply converter
                match converter.as_ref() {
                    Expr::Procedure(f) => f(&[new_value.clone()], env.clone())?,
                    Expr::Closure(c) => macros::apply_lambda(c, vec![new_value.clone()])?,
                    _ => return Err(Error::new("invalid converter")),
                }
            } else {
                new_value.clone()
            };

            // Set in the current environment.
            env.borrow_mut().set_param(&key, &value_to_store);
            Ok(Expr::Void())
        }
        _ => Err(Error::new("parameter: expected 0 or 1 arguments")),
    }
}

// Parser

/// Parse tokenized s-expressions.
pub fn parse(tokens: &[String]) -> Result<(Expr, &[String]), Error> {
    if tokens.is_empty() {
        return Ok((Expr::Void(), &[]));
    }

    let (token, right_expr) = tokens
        .split_first()
        .ok_or(Error::new("could not parse first token"))?;

    match &token[..] {
        "(" => parse_right_expr(right_expr),
        ")" => Err(Error::new("invalid ')'")),
        "'" => {
            let (quoted_expr, remaining) = parse(right_expr)?;
            let slice = vec![Expr::Symbol("quote".to_string()), quoted_expr];
            Ok((Pair::list(slice.as_slice()), remaining))
        }
        "`" => {
            let (quasiquoted_expr, remaining) = parse(right_expr)?;
            let slice = vec![Expr::Symbol("quasiquote".to_string()), quasiquoted_expr];
            Ok((Pair::list(slice.as_slice()), remaining))
        }
        "," => {
            let (unquoted_expr, remaining) = parse(right_expr)?;
            let slice = vec![Expr::Symbol("unquote".to_string()), unquoted_expr];
            Ok((Pair::list(slice.as_slice()), remaining))
        }
        "#(" => {
            let (vector_expr, remaining) = parse_literal(right_expr, VectorType::Vector)?;
            Ok((vector_expr, remaining))
        }
        "#u8(" => {
            let (bytevector_expr, remaining) = parse_literal(right_expr, VectorType::ByteVector)?;
            Ok((bytevector_expr, remaining))
        }
        "#!eof" => Ok((Expr::Eof, right_expr)),
        _ => match eval_atom(token) {
            Ok(atom) => Ok((atom, right_expr)),
            Err(e) => Err(e),
        },
    }
}

/// Recursively parse remaining s-expressions.
pub fn parse_right_expr(tokens: &[String]) -> Result<(Expr, &[String]), Error> {
    let mut expressions: Vec<Expr> = vec![];
    let mut tokens_copy = tokens;
    loop {
        let (car, cdr) = tokens_copy
            .split_first()
            .ok_or(Error::new("unable to parse rest of expression"))?;
        if car == ")" {
            return Ok((Pair::list(expressions.as_slice()), cdr));
        }
        let (expr, new_copy) = parse(&tokens_copy)?;
        expressions.push(expr);
        tokens_copy = new_copy;
    }
}

/// Used in `parse_literal`
pub enum VectorType {
    Vector,
    ByteVector,
}

/// Parse a literal `Vector` or `ByteVector`.
pub fn parse_literal(tokens: &[String], vec_type: VectorType) -> Result<(Expr, &[String]), Error> {
    let mut expressions: Vec<Expr> = vec![];
    let mut tokens_copy = tokens;
    loop {
        let (car, cdr) = tokens_copy
            .split_first()
            .ok_or(Error::new("unable to parse literal"))?;
        if car == ")" {
            let vec = match vec_type {
                VectorType::Vector => Expr::Vector(types::Vector::from(&expressions)),
                VectorType::ByteVector => {
                    Expr::ByteVector(types::ByteVector::from_expr(&expressions)?)
                }
            };

            return Ok((vec, cdr));
        }
        let (expr, new_copy) = parse(&tokens_copy)?;
        expressions.push(expr);
        tokens_copy = new_copy;
    }
}

const CHARACTER_ALIASES: &[(&str, char)] = &[
    ("alarm", '\u{0007}'),
    ("backspace", '\u{0008}'),
    ("delete", '\u{007F}'),
    ("escape", '\u{001B}'),
    ("newline", '\u{000A}'),
    ("null", '\u{0000}'),
    ("return", '\u{000D}'),
    ("space", '\u{0020}'),
    ("tab", '\u{0009}'),
];

/// Create an Expr from a &str.
pub fn eval_atom(token: &str) -> crate::types::Result {
    // String
    if token.starts_with('"') && token.ends_with('"') && token.len() >= 2 {
        let inner_string = &token[1..token.len() - 1];
        return Ok(Expr::String(inner_string.to_string()));
    }

    // Char
    let char_delim = "#\\";
    if token.starts_with(char_delim) && token.len() > char_delim.len() {
        let literal = &token[char_delim.len()..];
        // #\x[hex value] (example: '#\x123')
        if let Some(hex_str) = literal.strip_prefix('x') {
            let codepoint = u32::from_str_radix(hex_str, 16)
                .map_err(|_| Error::Message(format!("invalid hex value: {hex_str}")))?;
            return char::from_u32(codepoint)
                .map(Expr::Char)
                .ok_or_else(|| Error::Message(format!("character out of range: {hex_str}")));
        }

        // #\[character name] (example: '#\space')
        let mut chars = literal.chars();
        if let (Some(c), None) = (chars.next(), chars.next()) {
            return Ok(Expr::Char(c));
        }

        // #\[character] (example: '#\a')
        return CHARACTER_ALIASES
            .iter()
            .find_map(|(name, ch)| literal.starts_with(name).then_some(Expr::Char(*ch)))
            .ok_or_else(|| Error::Message(format!("invalid '#\\': {}", literal)));
    }

    // Boolean
    if token == BOOLEAN_TRUE_STR {
        return Ok(Expr::Boolean(true));
    } else if token == BOOLEAN_FALSE_STR {
        return Ok(Expr::Boolean(false));
    }

    // Number
    if let Ok(num) = Number::from_token(token) {
        return Ok(Expr::Number(num));
    }

    return Ok(Expr::Symbol(token.to_string()));
}

/// Get vec of numbers from an s-expression.
pub fn parse_number_list(expressions: &[Expr]) -> Result<Vec<Number>, Error> {
    expressions.iter().map(|e| parse_number(e)).collect()
}

/// Get a single number from an s-expression.
pub fn parse_number(expr: &Expr) -> Result<Number, Error> {
    match expr {
        Expr::Number(num) => Ok(num.clone()),
        _ => Err(Error::new("expected a number")),
    }
}

// Tokenizer

/// Tokenize a string s-expression.
pub fn tokenize(expression: String) -> Vec<String> {
    let chars: Vec<char> = expression.chars().collect();
    let mut tokens: Vec<String> = Vec::new();

    // Ignore line if it's a comment.
    if chars.starts_with(&[';']) {
        return tokens;
    }

    let mut i = 0;
    let is_delimiter = |c: char| c.is_whitespace() || c == '(' || c == ')' || c == '\'';
    while i < chars.len() {
        match chars[i] {
            // Skip whitespace.
            ' ' | '\t' | '\r' | '\n' => {
                i += 1;
            }
            '(' | ')' => {
                tokens.push(chars[i].to_string());
                i += 1;
            }
            '"' => {
                let start = i;
                i += 1;
                while i < chars.len() && chars[i] != '"' {
                    i += 1;
                }
                if i < chars.len() {
                    i += 1;
                }
                let string: String = chars[start..i].iter().collect();
                tokens.push(string);
            }
            '\'' => {
                tokens.push("'".to_string());
                i += 1;
            }
            '`' => {
                tokens.push("`".to_string());
                i += 1;
            }
            ',' => {
                tokens.push(",".to_string());
                i += 1;
            }
            '#' => {
                // Vector literal: '#('.
                if i + 1 < chars.len() && chars[i + 1] == '(' {
                    tokens.push("#(".to_string());
                    i += 2;
                } else if i + 3 < chars.len() && chars[i + 1..i + 4] == ['u', '8', '('] {
                    tokens.push("#u8(".to_string());
                    i += 4;
                } else if i + 4 < chars.len() && chars[i + 1..i + 5] == ['!', 'e', 'o', 'f'] {
                    tokens.push("#!eof".to_string());
                    i += 5;
                } else {
                    // Atom: '#\char', '#t', or '#f'.
                    let start = i;
                    while i < chars.len() && !is_delimiter(chars[i]) {
                        i += 1;
                    }
                    let atom: String = chars[start..i].iter().collect();
                    tokens.push(atom);
                }
            }
            _ => {
                let start = i;
                while i < chars.len() && !is_delimiter(chars[i]) {
                    i += 1;
                }
                let atom: String = chars[start..i].iter().collect();
                tokens.push(atom);
            }
        }
    }

    tokens
}

/// Check if s-expression has been closed with a parenthesis.
pub fn expression_closed(buf: &str) -> bool {
    let expression = buf.trim();
    let mut open_paren_count = 0;
    let mut close_paren_count = 0;

    for line in expression
        .lines()
        .filter(|l| !l.trim_start().starts_with(';'))
    {
        for e in line.chars() {
            match e {
                '(' => open_paren_count += 1,
                ')' => close_paren_count += 1,
                _ => {}
            }
        }
    }

    // Not a symbolic expression. Covers edge case when an atom contains parentheses.
    // For example, "example string (with parentheses)".
    let not_an_expression = !expression.starts_with('(') && !expression.ends_with(')');
    let paren_are_equal = open_paren_count == close_paren_count;
    not_an_expression || paren_are_equal
}
