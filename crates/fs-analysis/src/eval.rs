//! Selective evaluation with `fs-interp`.
//!
//! * [`Evaluator::local`] loads the linted module with its imports removed,
//!   so closed constant expressions (literals, arithmetic, references to the
//!   module's own constants) can be evaluated without the std library. Used
//!   by the bound-spec checks for the numbers in a spec.
//! * [`Evaluator::with_std`] loads the module on top of a std-library
//!   directory (the library is not bundled: pass `--std <dir>`), and
//!   [`check_typechecks`] runs, for every `expr as T` where `T` is a
//!   documented std type, the typecheck predicate the docs name for `T`
//!   ("Typecheck for T", https://cad.onshape.com/FsDoc/library.html). A
//!   `false` result is reported as `typecheck-failed`. This generalises to
//!   every documented custom type, not just bound specs.

use crate::model::{is_std_path, ModuleModel};
use crate::stdlib::StdIndex;
use crate::Finding;
use fs_interp::env::ModuleEnv;
use fs_interp::{DirLoader, Interp, MemoryLoader, StubKernel, Value};
use fs_syntax::ast::*;
use fs_syntax::print_expr;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

const SCOPE_PATH: &str = "lint://module.fs";

pub struct Evaluator {
    interp: Interp,
    module: Rc<ModuleEnv>,
}

impl Evaluator {
    /// The module with every import removed.
    pub fn local(module: &Module) -> Option<Evaluator> {
        let mut m = module.clone();
        m.items.retain(|i| !matches!(i.kind, ItemKind::Import(_)));
        let loader = MemoryLoader {
            modules: HashMap::new(),
            fallback: None,
        };
        let mut interp = Interp::new(Box::new(StubKernel::new()), Box::new(loader));
        let env = interp.load_parsed(SCOPE_PATH, Rc::new(m)).ok()?;
        Some(Evaluator { interp, module: env })
    }

    /// The module on top of the std library in `std_dir` (non-std imports
    /// removed; `geometry.fs` imported if no std import is present).
    pub fn with_std(module: &Module, std_dir: &Path) -> Option<Evaluator> {
        let mut m = module.clone();
        m.items.retain(|i| match &i.kind {
            ItemKind::Import(imp) => imp.namespace.is_none() && imp.path().is_some_and(is_std_path),
            _ => true,
        });
        let has_std = m.items.iter().any(|i| matches!(i.kind, ItemKind::Import(_)));
        if !has_std {
            let import = fs_syntax::parse_module(
                "import(path : \"onshape/std/geometry.fs\", version : \"\");",
            )
            .ok()?;
            m.items.insert(0, import.items[0].clone());
        }
        let loader = MemoryLoader {
            modules: HashMap::new(),
            fallback: Some(Box::new(DirLoader {
                root: std_dir.to_path_buf(),
            })),
        };
        let mut interp = Interp::new(Box::new(StubKernel::new()), Box::new(loader));
        let env = interp.load_parsed(SCOPE_PATH, Rc::new(m)).ok()?;
        Some(Evaluator { interp, module: env })
    }

    pub fn eval_src(&mut self, src: &str) -> Result<Value, String> {
        let module = self.module.clone();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.interp.eval_in(&module, src)
        }));
        match r {
            Ok(Ok(v)) => Ok(v),
            Ok(Err(e)) => Err(e.to_string()),
            Err(_) => Err("interpreter panicked".into()),
        }
    }

    pub fn eval(&mut self, e: &Expr) -> Result<Value, String> {
        self.eval_src(&print_expr(e))
    }

    /// Evaluate a call-free expression to a number.
    pub fn number(&mut self, e: &Expr) -> Option<f64> {
        if contains_call(e) {
            return None;
        }
        self.eval(e).ok()?.as_number()
    }
}

/// Does the expression call anything (we never run user code with loops)?
pub fn contains_call(e: &Expr) -> bool {
    struct V(bool);
    impl fs_syntax::visit::Visitor for V {
        fn visit_expr(&mut self, e: &Expr) {
            match &e.kind {
                ExprKind::Call { .. } | ExprKind::Pipe { .. } | ExprKind::Function(_) | ExprKind::Lambda { .. } => self.0 = true,
                _ => fs_syntax::visit::walk_expr(self, e),
            }
        }
    }
    let mut v = V(false);
    fs_syntax::visit::Visitor::visit_expr(&mut v, e);
    v.0
}

/// Collect `expr as T` sites outside function bodies' local scopes: top-level
/// constant initialisers and anything inside them (including precondition
/// bound specs written inline).
fn as_sites(module: &Module) -> Vec<(&Expr, &TypeRef, &Expr)> {
    struct V<'a>(Vec<(&'a Expr, &'a TypeRef, &'a Expr)>);
    impl<'a> V<'a> {
        fn walk(&mut self, e: &'a Expr) {
            if let ExprKind::As { expr, ty } = &e.kind {
                self.0.push((e, ty, expr));
            }
            match &e.kind {
                ExprKind::Paren(i) | ExprKind::New(i) | ExprKind::Deref(i) | ExprKind::SafeDeref(i) => self.walk(i),
                ExprKind::Unary { expr, .. } | ExprKind::Try { expr, .. } | ExprKind::Is { expr, .. } | ExprKind::As { expr, .. } => self.walk(expr),
                ExprKind::Binary { lhs, rhs, .. } => {
                    self.walk(lhs);
                    self.walk(rhs);
                }
                ExprKind::Ternary { cond, then, else_ } => {
                    self.walk(cond);
                    self.walk(then);
                    self.walk(else_);
                }
                ExprKind::Array(items) => items.iter().for_each(|i| self.walk(i)),
                ExprKind::Map(es) => es.iter().for_each(|en| {
                    self.walk(&en.key);
                    self.walk(&en.value);
                }),
                ExprKind::Call { callee, args } => {
                    self.walk(callee);
                    args.iter().for_each(|a| self.walk(a));
                }
                ExprKind::Pipe { receiver, call } => {
                    self.walk(receiver);
                    self.walk(call);
                }
                ExprKind::Member { object, .. } => self.walk(object),
                ExprKind::Index { object, index, .. } => {
                    self.walk(object);
                    self.walk(index);
                }
                // Inside function bodies only precondition statements are considered.
                ExprKind::Function(sig) => {
                    if let Some(pre) = &sig.precondition {
                        self.block(pre);
                    }
                }
                _ => {}
            }
        }
        fn block(&mut self, b: &'a Block) {
            for s in &b.stmts {
                self.stmt(s);
            }
        }
        fn stmt(&mut self, s: &'a Stmt) {
            match &s.kind {
                StmtKind::Expr(e) => self.walk(e),
                StmtKind::Block(b) => self.block(b),
                StmtKind::If { cond, then, else_ } => {
                    self.walk(cond);
                    self.stmt(then);
                    if let Some(e) = else_ {
                        self.stmt(e);
                    }
                }
                StmtKind::ForIn { body, .. } => self.stmt(body),
                _ => {}
            }
        }
    }
    let mut v = V(Vec::new());
    for item in &module.items {
        if let ItemKind::Const(d) = &item.kind {
            if let Some(init) = &d.init {
                v.walk(init);
            }
        }
    }
    v.0
}

/// Interpreter-backed typecheck validation (needs the std library sources).
pub fn check_typechecks(module: &Module, model: &ModuleModel, std_dir: &Path, out: &mut Vec<Finding>) {
    if !model.std_visible {
        return;
    }
    let std = StdIndex::get();
    let sites: Vec<_> = as_sites(module)
        .into_iter()
        .filter(|(_, ty, _)| model.global(&ty.name).is_none() && std.typecheck_predicate(&ty.name).is_some())
        .collect();
    if sites.is_empty() {
        return;
    }
    let Some(mut ev) = Evaluator::with_std(module, std_dir) else {
        return;
    };
    for (site, ty, inner) in sites {
        if contains_call(inner) {
            continue;
        }
        let pred = std.typecheck_predicate(&ty.name).unwrap();
        let src = format!("{pred}({})", print_expr(inner));
        match ev.eval_src(&src) {
            Ok(Value::Bool(false)) => out.push(Finding::new(
                "typecheck-failed",
                site.span,
                format!(
                    "value does not satisfy `{pred}` (the documented typecheck of `{}`), evaluated by the interpreter against the std library",
                    ty.name
                ),
            )),
            _ => {} // true, or not evaluable statically: nothing to report
        }
    }
}
