//! Expression evaluation.
//!
//! Every expression nested inside another is evaluated through
//! [`Interp::eval`], which probes the stack and dispatches to one function
//! per kind of expression, through a single call site. That shape is what
//! keeps a level of expression nesting cheap on the stack: in a debug build
//! every call site is a stack slot of its own, so a dispatcher with a call in
//! each arm is the largest frame on the recursion path
//! (docs/MEMORY_AUDIT.md, R1).

use super::{return_block, Interp};
use crate::env::Env;
use crate::error::{Error, EvalResult};
use crate::value::{FnKind, Map, Value};
use fs_syntax::ast::{AssignOp, BinaryOp, Expr, ExprKind, FunctionSig, LambdaBody, MapEntry, UnaryOp};
use std::rc::Rc;

/// How [`Interp::eval`] evaluates an expression: every kind has the same
/// signature and finds its own fields in the expression.
type EvalFn = fn(&mut Interp, &Expr, &Rc<Env>) -> EvalResult<Value>;

/// An error at the span of the expression that raised it, if it has none.
fn at_span(result: EvalResult<Value>, span: fs_syntax::Span) -> EvalResult<Value> {
    result.map_err(|err| err.at(span))
}

/// The expression is not of the kind its handler is for, which no tree the
/// parser builds can be.
fn mismatched() -> EvalResult<Value> {
    Err(Error::runtime("internal error: expression of an unexpected kind"))
}

impl Interp {
    pub(crate) fn eval(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        use ExprKind::*;
        let f: EvalFn = match &e.kind {
            Number(_) | Str(_) | Bool(_) | Undefined | Ident(_) | Paren(_) => Self::eval_simple,
            Array(_) => Self::eval_array,
            Map(_) => Self::eval_map_expr,
            Unary { .. } => Self::eval_unary,
            Binary { .. } => Self::eval_binary,
            Assign { .. } => Self::eval_assign,
            Ternary { .. } => Self::eval_ternary,
            Is { .. } => Self::eval_is,
            As { .. } => Self::eval_as,
            Member { .. } => Self::eval_member,
            Index { .. } => Self::eval_index,
            SafeDeref(_) => Self::eval_safe_deref,
            Deref(_) => Self::eval_deref,
            Qualified { .. } => Self::eval_qualified,
            Call { .. } => Self::eval_call,
            Pipe { .. } => Self::eval_pipe,
            Lambda { .. } => Self::eval_lambda,
            Function(_) => Self::eval_function,
            Try { .. } => Self::eval_try,
            Switch { .. } => Self::eval_switch,
            New(_) => Self::eval_new,
        };
        match self.probe_stack() {
            Ok(()) => at_span(f(self, e, env), e.span),
            Err(err) => Err(err.at(e.span)),
        }
    }

    /// The kinds with nothing below them: literals, a name, a parenthesis.
    fn eval_simple(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        use ExprKind::*;
        match &e.kind {
            Number(n) => Ok(Value::Number(*n)),
            Str(s) => Ok(Value::from(s.as_str())),
            Bool(b) => Ok(Value::Bool(*b)),
            Undefined => Ok(Value::Undefined),
            Ident(name) => self.eval_ident(name, env),
            Paren(inner) => self.eval(inner, env),
            _ => mismatched(),
        }
    }

    fn eval_array(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Array(items) = &e.kind else { return mismatched() };
        let mut out = Vec::with_capacity(items.len());
        for i in items {
            out.push(self.eval(i, env)?);
        }
        Ok(Value::array(out))
    }

    fn eval_map_expr(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Map(entries) = &e.kind else { return mismatched() };
        Ok(Value::map(self.eval_map(entries, env)?))
    }

    fn eval_unary(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Unary { op, expr } = &e.kind else { return mismatched() };
        let v = self.eval(expr, env)?;
        self.unary(*op, v, env)
    }

    fn eval_binary(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Binary { op, lhs, rhs } = &e.kind else { return mismatched() };
        self.binary(*op, lhs, rhs, env)
    }

    fn eval_assign(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Assign { op, target, value } = &e.kind else { return mismatched() };
        let rhs = self.eval(value, env)?;
        let new = self.assigned(*op, target, rhs, env)?;
        self.assign_to(target, new.clone(), env)?;
        Ok(new)
    }

    /// The value assigned by `target op= rhs`: for a compound assignment the
    /// operation applied to the target's current value.
    fn assigned(&mut self, op: AssignOp, target: &Expr, rhs: Value, env: &Rc<Env>) -> EvalResult<Value> {
        match op {
            AssignOp::Assign => Ok(rhs),
            _ => {
                let current = self.eval(target, env)?;
                let bin = match op {
                    AssignOp::Add => BinaryOp::Add,
                    AssignOp::Sub => BinaryOp::Sub,
                    AssignOp::Mul => BinaryOp::Mul,
                    AssignOp::Div => BinaryOp::Div,
                    AssignOp::Mod => BinaryOp::Mod,
                    AssignOp::Concat => BinaryOp::Concat,
                    AssignOp::Pow => BinaryOp::Pow,
                    AssignOp::Or => BinaryOp::Or,
                    AssignOp::And => BinaryOp::And,
                    AssignOp::Coalesce => BinaryOp::Coalesce,
                    // `=` is not a binary operator; it is handled above.
                    AssignOp::Assign => return Err(Error::runtime("assignment is not an operator")),
                };
                self.binary_values(bin, current, rhs, env)
            }
        }
    }

    fn eval_ternary(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Ternary { cond, then, else_ } = &e.kind else { return mismatched() };
        if self.eval_bool(cond, env)? {
            self.eval(then, env)
        } else {
            self.eval(else_, env)
        }
    }

    fn eval_is(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Is { expr, ty } = &e.kind else { return mismatched() };
        let v = self.eval(expr, env)?;
        Ok(Value::Bool(self.check_type(&v, &ty.name, env)?))
    }

    fn eval_as(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::As { expr, ty } = &e.kind else { return mismatched() };
        let v = self.eval(expr, env)?;
        self.cast(v, &ty.name, env)
    }

    /// `object.name` / `object?.name`.
    fn eval_member(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Member { object, name, safe } = &e.kind else { return mismatched() };
        let obj = self.eval(object, env)?;
        if *safe && obj.is_undefined() {
            return Ok(Value::Undefined);
        }
        self.member(&obj, &name.name)
    }

    /// `object[index]` / `object?[index]`.
    fn eval_index(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Index { object, index, safe } = &e.kind else { return mismatched() };
        let obj = self.eval(object, env)?;
        if *safe && obj.is_undefined() {
            return Ok(Value::Undefined);
        }
        let idx = self.eval(index, env)?;
        self.index(&obj, &idx)
    }

    /// `boxed?[]`: `undefined` for `undefined`, the contents of a box.
    fn eval_safe_deref(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::SafeDeref(inner) = &e.kind else { return mismatched() };
        let b = self.eval(inner, env)?;
        match b.untagged() {
            Value::Undefined => Ok(Value::Undefined),
            Value::Box(cell) => Ok(cell.borrow().clone()),
            other => Err(Error::type_error(format!("`?[]` applied to a {}, not a box", other.type_name()))),
        }
    }

    /// `boxed[]`: the contents of a box.
    fn eval_deref(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Deref(inner) = &e.kind else { return mismatched() };
        let b = self.eval(inner, env)?;
        match b.untagged() {
            Value::Box(cell) => Ok(cell.borrow().clone()),
            other => Err(Error::type_error(format!("`[]` applied to a {}, not a box", other.type_name()))),
        }
    }

    fn eval_qualified(&mut self, e: &Expr, _env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Qualified { namespace, name } = &e.kind else { return mismatched() };
        Err(Error::runtime(format!("namespaced imports are not supported by the interpreter (`{}::{}`)", namespace.name, name.name)))
    }

    fn eval_call(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Call { callee, args } = &e.kind else { return mismatched() };
        let mut argv = Vec::with_capacity(args.len());
        for a in args {
            argv.push(self.eval(a, env)?);
        }
        self.call_expr(callee, argv, env, e)
    }

    /// `receiver -> f(args)`, which means `f(receiver, args)`: evaluated as
    /// that call, without building its tree (the receiver is the first
    /// argument, evaluated first like any argument list).
    fn eval_pipe(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Pipe { receiver, call } = &e.kind else { return mismatched() };
        match &call.kind {
            ExprKind::Call { callee, args } => {
                let mut argv = Vec::with_capacity(args.len().saturating_add(1));
                argv.push(self.eval(receiver, env)?);
                for a in args {
                    argv.push(self.eval(a, env)?);
                }
                self.call_expr(callee, argv, env, e)
            }
            // Not what the parser builds; a tree made by hand evaluates as before.
            _ => {
                let desugared = e.desugar_pipe();
                self.eval(&desugared, env)
            }
        }
    }

    /// The closure of a lambda; an expression body is wrapped as `{ return expr; }`.
    fn eval_lambda(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Lambda { params, returns, body } = &e.kind else { return mismatched() };
        let block = match &**body {
            LambdaBody::Expr(x) => return_block(x),
            LambdaBody::Block(b) => b.clone(),
        };
        let sig = Rc::new(FunctionSig { params: params.to_vec(), returns: returns.clone(), precondition: None, body: block, span: e.span });
        Ok(self.make_closure("<lambda>", sig, env, FnKind::Lambda))
    }

    /// Anonymous `function(params) { ... }`.
    fn eval_function(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Function(sig) = &e.kind else { return mismatched() };
        Ok(self.make_closure("<function>", Rc::new((**sig).clone()), env, FnKind::Function))
    }

    /// `try(expr)` / `try silent(expr)`: `undefined` on a catchable error.
    fn eval_try(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Try { expr, .. } = &e.kind else { return mismatched() };
        match self.eval(expr, env) {
            Ok(v) => Ok(v),
            Err(err) if err.is_catchable() => Ok(Value::Undefined),
            Err(err) => Err(err),
        }
    }

    /// `switch (scrutinee) { key : value, ... }`
    fn eval_switch(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::Switch { scrutinee, cases } = &e.kind else { return mismatched() };
        let key = self.eval(scrutinee, env)?;
        for case in cases {
            let k = self.eval(&case.key, env)?;
            if k == key {
                return self.eval(&case.value, env);
            }
        }
        Ok(Value::Undefined)
    }

    /// Only `new box(value)` exists.
    fn eval_new(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        let ExprKind::New(inner) = &e.kind else { return mismatched() };
        if let ExprKind::Call { callee, args } = &inner.kind {
            if matches!(&callee.kind, ExprKind::Ident(n) if n == "box") {
                let v = match args.first() {
                    Some(a) => self.eval(a, env)?,
                    None => Value::Undefined,
                };
                return Ok(Value::Box(Rc::new(std::cell::RefCell::new(v))));
            }
        }
        Err(Error::runtime("only `new box(value)` is supported"))
    }

    fn eval_ident(&mut self, name: &str, env: &Rc<Env>) -> EvalResult<Value> {
        if name.starts_with('@') {
            return Err(Error::runtime(format!("builtin `{name}` must be called")));
        }
        // Named functions may be overloaded across modules; present the
        // merged overload set so a function value behaves like a call would.
        if let Some(v) = self.lookup(env, name)? {
            if v.as_function().is_some() && !env.is_local(name) {
                let overloads = self.overloads(env, name);
                if overloads.len() > 1 {
                    return Ok(Value::Function(Rc::new(crate::value::Function {
                        name: name.to_string(),
                        overloads: (*overloads).clone(),
                    })));
                }
            }
            return Ok(v);
        }
        // Builtin globals.
        if name == "inf" {
            return Ok(Value::Number(f64::INFINITY));
        }
        Err(Error::name(format!("undefined identifier `{name}`")))
    }

    pub(crate) fn eval_bool(&mut self, e: &Expr, env: &Rc<Env>) -> EvalResult<bool> {
        let v = self.eval(e, env)?;
        v.as_bool().ok_or_else(|| Error::type_error(format!("expected a boolean, got {}", v.type_name())).at(e.span))
    }

    /// Map literal. A bare identifier key is a string key, as in JavaScript:
    /// `{ endBound : BoundingType.BLIND }` means `{ "endBound" : ... }`.
    pub(crate) fn eval_map(&mut self, entries: &[MapEntry], env: &Rc<Env>) -> EvalResult<Map> {
        let mut m = Map::with_capacity(entries.len());
        for en in entries {
            let k = match &en.key.kind {
                ExprKind::Ident(name) => Value::from(name.as_str()),
                _ => self.eval(&en.key, env)?,
            };
            let v = self.eval(&en.value, env)?;
            m.insert(k, v);
        }
        Ok(m)
    }

    /// A call to `callee` with its arguments evaluated.
    fn call_expr(&mut self, callee: &Expr, args: Vec<Value>, env: &Rc<Env>, call: &Expr) -> EvalResult<Value> {
        if let ExprKind::Ident(name) = &callee.kind {
            if name.starts_with('@') {
                return self.call_builtin(name, args, call.span);
            }
            // Local variables shadow module-level functions.
            if !env.is_local(name) {
                let overloads = self.overloads(env, name);
                if !overloads.is_empty() {
                    return self.call_overloads(name, &overloads, args, Some(call.span));
                }
            }
        }
        let f = self.eval(callee, env)?;
        self.call_value(&f, args, Some(call.span))
    }

    // ------------------------------------------------------------------
    // Member / index
    // ------------------------------------------------------------------

    fn member(&mut self, obj: &Value, name: &str) -> EvalResult<Value> {
        match obj.untagged() {
            Value::Map(m) => Ok(m.get(&Value::from(name)).cloned().unwrap_or(Value::Undefined)),
            Value::EnumType(def) => match def.members.iter().position(|m| m == name) {
                Some(index) => Ok(Value::Enum(crate::value::EnumValue { def: def.clone(), index })),
                None => Err(Error::name(format!("enum `{}` has no member `{name}`", def.name))),
            },
            Value::Undefined => Err(Error::type_error(format!("cannot read `.{name}` of undefined"))),
            other => Err(Error::type_error(format!("cannot read `.{name}` of a {}", other.type_name()))),
        }
    }

    fn index(&mut self, obj: &Value, idx: &Value) -> EvalResult<Value> {
        match obj.untagged() {
            Value::Array(a) => {
                let i = idx.as_number().ok_or_else(|| Error::type_error("array index must be a number"))?;
                let index = crate::value::whole_index(i).filter(|index| *index < a.len());
                let Some(index) = index else {
                    return Err(Error::runtime(format!("array index {} out of bounds (length {})", i, a.len())));
                };
                Ok(a.get(index).cloned().unwrap_or(Value::Undefined))
            }
            Value::Map(m) => Ok(m.get(idx).cloned().unwrap_or(Value::Undefined)),
            // `SomeEnum["NAME"]` looks a member up by name; undefined if absent.
            Value::EnumType(def) => match idx.as_str() {
                Some(name) => Ok(def
                    .members
                    .iter()
                    .position(|m| m == name)
                    .map(|index| Value::Enum(crate::value::EnumValue { def: def.clone(), index }))
                    .unwrap_or(Value::Undefined)),
                None => Ok(Value::Undefined),
            },
            Value::Undefined => Err(Error::type_error("cannot index undefined")),
            other => Err(Error::type_error(format!("cannot index a {}", other.type_name()))),
        }
    }

    // ------------------------------------------------------------------
    // Assignment (value semantics: rebuild the path back to the variable)
    // ------------------------------------------------------------------

    pub(crate) fn assign_to(&mut self, target: &Expr, value: Value, env: &Rc<Env>) -> EvalResult<()> {
        match &target.kind {
            ExprKind::Ident(name) => env.assign(name, value).map_err(|e| e.at(target.span)),
            ExprKind::Paren(inner) => self.assign_to(inner, value, env),
            ExprKind::Deref(inner) => self.assign_through_deref(target, inner, value, env),
            ExprKind::Member { object, name, .. } => self.assign_member(target, object, &name.name, value, env),
            ExprKind::Index { object, index, .. } => self.assign_index(target, object, index, value, env),
            _ => Err(Error::runtime("invalid assignment target").at(target.span)),
        }
    }

    /// `boxed[] = value`.
    fn assign_through_deref(&mut self, target: &Expr, inner: &Expr, value: Value, env: &Rc<Env>) -> EvalResult<()> {
        let b = self.eval(inner, env)?;
        match b.untagged() {
            Value::Box(cell) => {
                *cell.borrow_mut() = value;
                Ok(())
            }
            other => Err(Error::type_error(format!("`[]` applied to a {}, not a box", other.type_name())).at(target.span)),
        }
    }

    /// `object.name = value`: the object with the member replaced, assigned
    /// on to the object's own target.
    fn assign_member(&mut self, target: &Expr, object: &Expr, name: &str, value: Value, env: &Rc<Env>) -> EvalResult<()> {
        let base = self.eval(object, env)?;
        let updated = set_key(base, Value::from(name), value).map_err(|e| e.at(target.span))?;
        self.assign_to(object, updated, env)
    }

    /// `object[index] = value`.
    fn assign_index(&mut self, target: &Expr, object: &Expr, index: &Expr, value: Value, env: &Rc<Env>) -> EvalResult<()> {
        let base = self.eval(object, env)?;
        let key = self.eval(index, env)?;
        let updated = set_key(base, key, value).map_err(|e| e.at(target.span))?;
        self.assign_to(object, updated, env)
    }

    // ------------------------------------------------------------------
    // Operators
    // ------------------------------------------------------------------

    fn unary(&mut self, op: UnaryOp, v: Value, env: &Rc<Env>) -> EvalResult<Value> {
        match op {
            UnaryOp::Not => {
                v.as_bool().map(|b| Value::Bool(!b)).ok_or_else(|| Error::type_error(format!("`!` applied to a {}", v.type_name())))
            }
            UnaryOp::Neg => {
                if let Some(n) = v.as_number() {
                    return Ok(Value::Number(-n));
                }
                let overloads = self.overloads(env, "operator-");
                let unary: Vec<_> = overloads.iter().filter(|o| o.sig.params.len() == 1).cloned().collect();
                if unary.is_empty() {
                    return Err(Error::type_error(format!("unary `-` applied to a {}", v.type_name())));
                }
                self.call_overloads("operator-", &unary, vec![v], None)
            }
        }
    }

    fn binary(&mut self, op: BinaryOp, lhs: &Expr, rhs: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        // Short-circuit operators.
        if let BinaryOp::And | BinaryOp::Or | BinaryOp::Coalesce = op {
            return self.short_circuit(op, lhs, rhs, env);
        }
        let l = self.eval(lhs, env)?;
        let r = self.eval(rhs, env)?;
        self.binary_values(op, l, r, env)
    }

    fn short_circuit(&mut self, op: BinaryOp, lhs: &Expr, rhs: &Expr, env: &Rc<Env>) -> EvalResult<Value> {
        match op {
            BinaryOp::And => {
                if !self.eval_bool(lhs, env)? {
                    return Ok(Value::Bool(false));
                }
                Ok(Value::Bool(self.eval_bool(rhs, env)?))
            }
            BinaryOp::Or => {
                if self.eval_bool(lhs, env)? {
                    return Ok(Value::Bool(true));
                }
                Ok(Value::Bool(self.eval_bool(rhs, env)?))
            }
            _ => {
                let l = self.eval(lhs, env)?;
                if !l.is_undefined() {
                    return Ok(l);
                }
                self.eval(rhs, env)
            }
        }
    }

    pub(crate) fn binary_values(&mut self, op: BinaryOp, l: Value, r: Value, env: &Rc<Env>) -> EvalResult<Value> {
        use BinaryOp::*;
        match op {
            Eq => Ok(Value::Bool(l == r)),
            Ne => Ok(Value::Bool(l != r)),
            Concat => Ok(Value::from(format!("{}{}", l.to_fs_string(), r.to_fs_string()))),
            // Only reachable through compound assignment (`||=` etc.).
            And | Or | Coalesce => {
                let a = l.as_bool();
                let b = r.as_bool();
                match (op, a, b) {
                    (And, Some(a), Some(b)) => Ok(Value::Bool(a && b)),
                    (Or, Some(a), Some(b)) => Ok(Value::Bool(a || b)),
                    (Coalesce, _, _) => Ok(if l.is_undefined() { r } else { l }),
                    _ => Err(Error::type_error("logical operator applied to non-boolean")),
                }
            }
            _ => self.arithmetic(op, l, r, env),
        }
    }

    /// An operator other than `==`, `!=`, `~` and the logical ones: builtin
    /// for two numbers or two strings, a user-defined overload otherwise.
    fn arithmetic(&mut self, op: BinaryOp, l: Value, r: Value, env: &Rc<Env>) -> EvalResult<Value> {
        // Numbers and strings have builtin behaviour.
        if let (Some(a), Some(b)) = (l.as_number(), r.as_number()) {
            return number_result(op, a, b);
        }
        if let (Some(a), Some(b)) = (l.as_str(), r.as_str()) {
            match op {
                BinaryOp::Lt => return Ok(Value::Bool(a < b)),
                BinaryOp::Le => return Ok(Value::Bool(a <= b)),
                BinaryOp::Gt => return Ok(Value::Bool(a > b)),
                BinaryOp::Ge => return Ok(Value::Bool(a >= b)),
                _ => {}
            }
        }
        self.overload(op, l, r, env)
    }

    /// Everything else goes through user-defined operator overloads.
    /// `>` / `<=` / `>=` are derived from `operator<`.
    fn overload(&mut self, op: BinaryOp, l: Value, r: Value, env: &Rc<Env>) -> EvalResult<Value> {
        use BinaryOp::*;
        let (name, args, negate) = match op {
            Add => ("operator+", vec![l, r], false),
            Sub => ("operator-", vec![l, r], false),
            Mul => ("operator*", vec![l, r], false),
            Div => ("operator/", vec![l, r], false),
            Mod => ("operator%", vec![l, r], false),
            Pow => ("operator^", vec![l, r], false),
            Lt => ("operator<", vec![l, r], false),
            Gt => ("operator<", vec![r, l], false),
            Le => ("operator<", vec![r, l], true),
            Ge => ("operator<", vec![l, r], true),
            // The other operators are not comparisons.
            _ => return Err(Error::runtime(format!("`{}` is not a comparison", op.symbol()))),
        };
        let overloads = self.overloads(env, name);
        let binary: Vec<_> = overloads.iter().filter(|o| o.sig.params.len() == 2).cloned().collect();
        if binary.is_empty() {
            let types = (args.first().map(Value::type_name).unwrap_or_default(), args.get(1).map(Value::type_name).unwrap_or_default());
            return Err(Error::type_error(format!("`{}` is not defined for {} and {}", op.symbol(), types.0, types.1)));
        }
        let result = self.call_operator(name, &binary, args, op);
        match (negate, result) {
            (false, result) => result,
            (true, Ok(result)) => {
                let b = result.as_bool().ok_or_else(|| Error::type_error("operator< must return a boolean"))?;
                Ok(Value::Bool(!b))
            }
            (true, Err(err)) => Err(err),
        }
    }

    /// Calls the overloads of an operator; a type error raised by choosing
    /// among them means the operator is not defined for these operands.
    fn call_operator(&mut self, name: &str, binary: &[Rc<crate::value::Overload>], args: Vec<Value>, op: BinaryOp) -> EvalResult<Value> {
        let (Some(left), Some(right)) = (args.first(), args.get(1)) else {
            return Err(Error::type_error("an operator needs two arguments"));
        };
        let types = (left.type_name(), right.type_name());
        self.call_overloads(name, binary, args, None).map_err(|err| match err.kind {
            crate::error::ErrorKind::Type(_) if err.trace.is_empty() => {
                Error::type_error(format!("`{}` is not defined for {} and {}", op.symbol(), types.0, types.1))
            }
            _ => err,
        })
    }
}

/// Two numbers under an arithmetic or comparison operator.
fn number_result(op: BinaryOp, a: f64, b: f64) -> EvalResult<Value> {
    use BinaryOp::*;
    let v = match op {
        Add => Value::Number(a + b),
        Sub => Value::Number(a - b),
        Mul => Value::Number(a * b),
        Div => Value::Number(a / b),
        // syntax.html (Operators): "The sign of the result of % is the sign of the second operand.";
        // Onshape 3132 evaluates `-3 % 2` to 1 (onshape-cases P15.07).
        Mod => Value::Number(a - b * (a / b).floor()),
        Pow => Value::Number(a.powf(b)),
        Lt => Value::Bool(a < b),
        Le => Value::Bool(a <= b),
        Gt => Value::Bool(a > b),
        Ge => Value::Bool(a >= b),
        // The other operators are not comparisons.
        _ => return Err(Error::runtime(format!("`{}` is not a comparison", op.symbol()))),
    };
    // Onshape 3132 throws "Invalid number (NaN)" for `-4 ^ 0.5`
    // (onshape-cases P15.04) instead of producing NaN.
    if matches!(v, Value::Number(n) if n.is_nan()) && !a.is_nan() && !b.is_nan() {
        return Err(Error::runtime("Invalid number (NaN)"));
    }
    Ok(v)
}

/// Return `container` with `key` set to `value`, preserving type tags.
/// Arrays accept in-range integer indices only.
fn set_key(container: Value, key: Value, value: Value) -> EvalResult<Value> {
    let tags = container.clone();
    // The container is cloned out of the borrowed value, so that it can be
    // mutated in place when it is shared.
    let mut inner = container.untagged().clone();
    match &mut inner {
        Value::Map(m) => {
            // Assigning `undefined` to a key removes it (`m.x = undefined`).
            if value.is_undefined() {
                Rc::make_mut(m).shift_remove(&key);
            } else {
                Rc::make_mut(m).insert(key, value);
            }
        }
        Value::Array(a) => {
            let i = key.as_number().ok_or_else(|| Error::type_error("array index must be a number"))?;
            let index = crate::value::whole_index(i).filter(|index| *index < a.len());
            let Some(index) = index else {
                return Err(Error::runtime(format!("array index {} out of bounds (length {})", i, a.len())));
            };
            if let Some(slot) = Rc::make_mut(a).get_mut(index) {
                *slot = value;
            }
        }
        Value::Undefined => return Err(Error::type_error("cannot set a member of undefined")),
        other => return Err(Error::type_error(format!("cannot set a member of a {}", other.type_name()))),
    }
    Ok(tags.retag(inner))
}
