//! Statement execution.
//!
//! Two modes share one walker: ordinary execution, and *checking* mode used
//! for `precondition` blocks and `predicate` bodies, where every expression
//! statement must evaluate to `true`.
//!
//! As with expressions (`expr.rs`), each mode dispatches to one function per
//! kind of statement through a single call site, and every arm that recurses
//! is a function of its own: what a nested statement costs on the stack is a
//! few small frames (docs/MEMORY_AUDIT.md, R1).

use super::Interp;
use crate::env::Env;
use crate::error::{Error, EvalResult, Flow, FlowResult};
use crate::value::Value;
use fs_syntax::ast::{Block, Expr, ForInit, Stmt, StmtKind, VarDecl};
use std::rc::Rc;

/// How [`Interp::exec`] runs a statement: every kind has the same signature
/// and finds its own fields in the statement.
type ExecFn = fn(&mut Interp, &Stmt, &Rc<Env>) -> FlowResult<()>;
/// How [`Interp::exec_checking`] checks one; the result is whether it passed.
type CheckFn = fn(&mut Interp, &Stmt, &Rc<Env>) -> FlowResult<bool>;

/// The statement is not of the kind its handler is for, which no tree the
/// parser builds can be.
fn mismatched() -> FlowResult<()> {
    Err(Error::runtime("internal error: statement of an unexpected kind").into())
}

fn mismatched_check() -> FlowResult<bool> {
    Err(Error::runtime("internal error: statement of an unexpected kind").into())
}

/// The result of running a loop body once: `Some(passed)` keeps the loop
/// going, `None` breaks out of it.
type Iteration = Option<bool>;

impl Interp {
    pub(crate) fn exec_block(&mut self, block: &Block, env: &Rc<Env>) -> FlowResult<()> {
        self.probe_stack()?;
        let inner = Env::child(env);
        for s in &block.stmts {
            self.exec(s, &inner)?;
        }
        Ok(())
    }

    /// Checking mode: `Ok(false)` as soon as a check fails.
    pub(crate) fn exec_stmts_checking(&mut self, stmts: &[Stmt], env: &Rc<Env>) -> FlowResult<bool> {
        for s in stmts {
            if !self.exec_checking(s, env)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(crate) fn exec(&mut self, s: &Stmt, env: &Rc<Env>) -> FlowResult<()> {
        use StmtKind::*;
        let f: ExecFn = match &s.kind {
            Var(_) => Self::exec_var,
            Const(_) => Self::exec_const,
            Expr(_) => Self::exec_expr,
            Block(_) => Self::exec_block_stmt,
            If { .. } => Self::exec_if,
            For { .. } | ForIn { .. } | While { .. } => Self::exec_loop,
            Return(_) => Self::exec_return,
            Throw(_) => Self::exec_throw,
            Try { .. } => Self::exec_try,
            Empty | Break | Continue => Self::exec_control,
        };
        f(self, s, env)
    }

    fn exec_control(&mut self, s: &Stmt, _env: &Rc<Env>) -> FlowResult<()> {
        match &s.kind {
            StmtKind::Empty => Ok(()),
            StmtKind::Break => Err(Flow::Break),
            StmtKind::Continue => Err(Flow::Continue),
            _ => mismatched(),
        }
    }

    fn exec_var(&mut self, s: &Stmt, env: &Rc<Env>) -> FlowResult<()> {
        let StmtKind::Var(v) = &s.kind else { return mismatched() };
        self.declare(v, env, false)
    }

    fn exec_const(&mut self, s: &Stmt, env: &Rc<Env>) -> FlowResult<()> {
        let StmtKind::Const(v) = &s.kind else { return mismatched() };
        self.declare(v, env, true)
    }

    fn exec_expr(&mut self, s: &Stmt, env: &Rc<Env>) -> FlowResult<()> {
        let StmtKind::Expr(e) = &s.kind else { return mismatched() };
        self.eval(e, env)?;
        Ok(())
    }

    fn exec_block_stmt(&mut self, s: &Stmt, env: &Rc<Env>) -> FlowResult<()> {
        let StmtKind::Block(b) = &s.kind else { return mismatched() };
        self.exec_block(b, env)
    }

    fn exec_if(&mut self, s: &Stmt, env: &Rc<Env>) -> FlowResult<()> {
        let StmtKind::If { cond, then, else_ } = &s.kind else { return mismatched() };
        if self.eval_bool(cond, env)? {
            return self.exec(then, env);
        }
        match else_ {
            Some(e) => self.exec(e, env),
            None => Ok(()),
        }
    }

    fn exec_loop(&mut self, s: &Stmt, env: &Rc<Env>) -> FlowResult<()> {
        self.looping(s, env, false).map(|_| ())
    }

    fn exec_return(&mut self, s: &Stmt, env: &Rc<Env>) -> FlowResult<()> {
        let StmtKind::Return(e) = &s.kind else { return mismatched() };
        Err(Flow::Return(self.returned(e, env)?))
    }

    fn exec_throw(&mut self, s: &Stmt, env: &Rc<Env>) -> FlowResult<()> {
        let StmtKind::Throw(e) = &s.kind else { return mismatched() };
        // Bare `throw;` (exceptions.html) throws `undefined` here; its
        // exact runtime value is not documented.
        let v = match e {
            Some(e) => self.eval(e, env)?,
            None => Value::Undefined,
        };
        Err(Flow::Error(Error::thrown(v).at(s.span)))
    }

    /// `try { ... } catch [(e)] { ... }`: a catchable error runs the handler.
    fn exec_try(&mut self, s: &Stmt, env: &Rc<Env>) -> FlowResult<()> {
        let StmtKind::Try { body, catch, .. } = &s.kind else { return mismatched() };
        match self.exec_block(body, env) {
            Err(Flow::Error(err)) if err.is_catchable() => match catch {
                Some(c) => self.exec_catch(c, err, env),
                None => Ok(()),
            },
            other => other,
        }
    }

    fn exec_catch(&mut self, c: &fs_syntax::ast::CatchClause, err: Error, env: &Rc<Env>) -> FlowResult<()> {
        let inner = Env::child(env);
        if let Some(p) = &c.param {
            inner.declare(&p.name, err.catch_value(), false);
        }
        self.exec_block(&c.body, &inner)
    }

    fn exec_checking(&mut self, s: &Stmt, env: &Rc<Env>) -> FlowResult<bool> {
        use StmtKind::*;
        let f: CheckFn = match &s.kind {
            Expr(_) => Self::check_expr,
            Block(_) => Self::check_block_stmt,
            If { .. } => Self::check_if,
            For { .. } | ForIn { .. } | While { .. } => Self::check_loop,
            // Declarations and control flow behave as in ordinary execution.
            _ => Self::check_exec,
        };
        f(self, s, env)
    }

    fn check_expr(&mut self, s: &Stmt, env: &Rc<Env>) -> FlowResult<bool> {
        let StmtKind::Expr(e) = &s.kind else { return mismatched_check() };
        let v = self.eval(e, env)?;
        match v.as_bool() {
            Some(b) => Ok(b),
            // An assignment or call used for effect inside a predicate.
            None if v.is_undefined() => Ok(true),
            None => Err(Error::type_error(format!("predicate statement must be boolean, got {}", v.type_name())).at(e.span).into()),
        }
    }

    fn check_block_stmt(&mut self, s: &Stmt, env: &Rc<Env>) -> FlowResult<bool> {
        let StmtKind::Block(b) = &s.kind else { return mismatched_check() };
        let inner = Env::child(env);
        self.exec_stmts_checking(&b.stmts, &inner)
    }

    fn check_if(&mut self, s: &Stmt, env: &Rc<Env>) -> FlowResult<bool> {
        let StmtKind::If { cond, then, else_ } = &s.kind else { return mismatched_check() };
        if self.eval_bool(cond, env)? {
            self.exec_checking(then, env)
        } else if let Some(e) = else_ {
            self.exec_checking(e, env)
        } else {
            Ok(true)
        }
    }

    fn check_loop(&mut self, s: &Stmt, env: &Rc<Env>) -> FlowResult<bool> {
        self.looping(s, env, true)
    }

    fn check_exec(&mut self, s: &Stmt, env: &Rc<Env>) -> FlowResult<bool> {
        self.exec(s, env)?;
        Ok(true)
    }

    /// The value of `return e;` (`undefined` for a bare `return;`).
    fn returned(&mut self, e: &Option<Expr>, env: &Rc<Env>) -> EvalResult<Value> {
        match e {
            Some(e) => self.eval(e, env),
            None => Ok(Value::Undefined),
        }
    }

    fn declare(&mut self, v: &VarDecl, env: &Rc<Env>, is_const: bool) -> FlowResult<()> {
        let value = match &v.init {
            Some(e) => self.eval(e, env)?,
            None => Value::Undefined,
        };
        self.declare_value(v, value, env, is_const)
    }

    /// The type constraint of a declaration, then the binding itself.
    fn declare_value(&mut self, v: &VarDecl, value: Value, env: &Rc<Env>, is_const: bool) -> FlowResult<()> {
        if let Some(ty) = &v.ty {
            if !self.check_type(&value, &ty.name, env)? {
                return Err(Error::type_error(format!("`{}` is declared `is {}` but got {}", v.name.name, ty.name, value.type_name()))
                    .at(v.span)
                    .into());
            }
        }
        env.declare(&v.name.name, value, is_const);
        Ok(())
    }

    /// Runs a loop in either mode. In checking mode the result is whether all
    /// iterations passed; otherwise it is always `true`.
    fn looping(&mut self, s: &Stmt, env: &Rc<Env>, checking: bool) -> FlowResult<bool> {
        match &s.kind {
            StmtKind::While { cond, body } => self.loop_while(cond, body, env, checking),
            StmtKind::For { init, cond, step, body } => {
                self.loop_for(init.as_deref(), cond.as_deref(), step.as_deref(), body, env, checking)
            }
            StmtKind::ForIn { key, value, iter, body, .. } => self.loop_for_in(key.as_ref(), &value.name, iter, body, env, checking),
            // The caller only sends a loop.
            _ => Err(Error::runtime("exec_loop called on a non-loop").into()),
        }
    }

    /// Runs a loop body once, in a scope of its own; maps break/continue to
    /// a loop decision.
    fn run_loop_body(&mut self, body: &Stmt, scope: &Rc<Env>, checking: bool) -> FlowResult<Iteration> {
        let passed = if checking { self.exec_checking(body, scope) } else { self.exec(body, scope).map(|_| true) };
        match passed {
            Ok(passed) => Ok(Some(passed)),
            Err(Flow::Break) => Ok(None),
            Err(Flow::Continue) => Ok(Some(true)),
            Err(other) => Err(other),
        }
    }

    fn loop_while(&mut self, cond: &Expr, body: &Stmt, env: &Rc<Env>, checking: bool) -> FlowResult<bool> {
        loop {
            if !self.eval_bool(cond, env)? {
                break;
            }
            self.burn("running a loop")?;
            let scope = Env::child(env);
            match self.run_loop_body(body, &scope, checking)? {
                Some(true) => {}
                Some(false) => return Ok(false),
                None => break,
            }
        }
        Ok(true)
    }

    /// C-style: `for (init; cond; step) body`.
    fn loop_for(
        &mut self,
        init: Option<&ForInit>,
        cond: Option<&Expr>,
        step: Option<&Expr>,
        body: &Stmt,
        env: &Rc<Env>,
        checking: bool,
    ) -> FlowResult<bool> {
        let loop_env = Env::child(env);
        self.for_init(init, &loop_env)?;
        loop {
            if let Some(c) = cond {
                if !self.eval_bool(c, &loop_env)? {
                    break;
                }
            }
            self.burn("running a loop")?;
            let scope = Env::child(&loop_env);
            match self.run_loop_body(body, &scope, checking)? {
                Some(true) => {}
                Some(false) => return Ok(false),
                None => break,
            }
            if let Some(st) = step {
                self.eval(st, &loop_env)?;
            }
        }
        Ok(true)
    }

    fn for_init(&mut self, init: Option<&ForInit>, loop_env: &Rc<Env>) -> FlowResult<()> {
        match init {
            Some(ForInit::Var(v)) => self.declare(v, loop_env, false),
            Some(ForInit::Expr(e)) => {
                self.eval(e, loop_env)?;
                Ok(())
            }
            None => Ok(()),
        }
    }

    /// `for (key, value in container) body`.
    fn loop_for_in(
        &mut self,
        key: Option<&fs_syntax::ast::Ident>,
        value: &str,
        iter: &Expr,
        body: &Stmt,
        env: &Rc<Env>,
        checking: bool,
    ) -> FlowResult<bool> {
        let container = self.eval(iter, env)?;
        let entries: Vec<(Value, Value)> = match container.untagged() {
            Value::Array(a) => a.iter().enumerate().map(|(i, v)| (Value::Number(crate::value::count_of(i)), v.clone())).collect(),
            Value::Map(m) => m.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
            other => return Err(Error::type_error(format!("cannot iterate over a {}", other.type_name())).at(iter.span).into()),
        };
        let is_map = container.as_map().is_some();
        for (k, v) in entries {
            self.burn("running a loop")?;
            let scope = Env::child(env);
            match key {
                Some(kname) => {
                    scope.declare(&kname.name, k, false);
                    scope.declare(value, v, false);
                }
                // `for (var entry in map)` yields `{ key, value }` maps.
                None if is_map => {
                    let mut entry = crate::value::Map::new();
                    entry.insert(Value::from("key"), k);
                    entry.insert(Value::from("value"), v);
                    scope.declare(value, Value::map(entry), false);
                }
                None => scope.declare(value, v, false),
            }
            match self.run_loop_body(body, &scope, checking)? {
                Some(true) => {}
                Some(false) => return Ok(false),
                None => break,
            }
        }
        Ok(true)
    }
}
