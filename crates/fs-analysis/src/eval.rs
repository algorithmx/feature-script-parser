//! Selective evaluation with `fs-interp`.
//!
//! * [`Evaluator::local`] loads the linted module with its imports removed,
//!   so closed constant expressions (literals, arithmetic, references to the
//!   module's own constants) can be evaluated without the std library. No
//!   rule uses it: the numbers of a spec are read by the constant folder
//!   (`const_eval.rs`), whose tests compare it with this evaluation.
//! * [`Evaluator::with_std`] loads the module on top of a std-library
//!   directory (the library is not bundled: pass `--std <dir>`), and
//!   [`check_typechecks`] runs, for every `expr as T` where `T` is a
//!   documented std type, the typecheck predicate the docs name for `T`
//!   ("Typecheck for T", <https://cad.onshape.com/FsDoc/library.html)>. A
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

/// Evaluation fuel for the interpreter-backed checks ([`Evaluator`]): the
/// budget of function calls and loop iterations one evaluation may spend
/// before it is refused. Generous enough that legitimate typecheck and
/// bound-spec evaluations (small predicates and constants) never come close,
/// small enough that a runaway loop in a linted file is refused in well
/// under a second instead of hanging the linter or exhausting memory.
///
/// Sized against the interpreter's measured speed (~1 µs per loop iteration
/// in a debug build): 1M iterations is a millisecond-scale refusal in a
/// release build and about a second in debug tests, while ordinary
/// typecheck and bound-spec evaluations spend at most a few thousand steps
/// (a predicate call plus the constants it forces — no loops), three
/// orders of magnitude below this.
pub const EVAL_STEP_LIMIT: u64 = 1_000_000;

pub struct Evaluator {
    interp: Interp,
    module: Rc<ModuleEnv>,
}

impl Drop for Evaluator {
    /// The std library's module environments refer to each other (its
    /// circular imports) and so outlived this evaluator: about 155 MB stayed
    /// in the process per file with a typecheck site (measured 2026-12-07).
    fn drop(&mut self) {
        self.interp.release_modules();
    }
}

impl Evaluator {
    /// The module with every import removed. Only the constant folder's tests
    /// use it (`const_eval.rs`): no rule evaluates through it.
    pub fn local(module: &Module) -> Option<Evaluator> {
        let mut m = module.clone();
        m.items.retain(|i| !matches!(i.kind, ItemKind::Import(_)));
        let loader = MemoryLoader { modules: HashMap::new(), fallback: None };
        let mut interp = Interp::new(Box::new(StubKernel::new()), Box::new(loader));
        interp.set_fuel(Some(EVAL_STEP_LIMIT));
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
            let import = fs_syntax::parse_module("import(path : \"onshape/std/geometry.fs\", version : \"\");").ok()?;
            if let Some(item) = import.items.first() {
                m.items.insert(0, item.clone());
            }
        }
        let loader = MemoryLoader { modules: HashMap::new(), fallback: Some(Box::new(DirLoader { root: std_dir.to_path_buf() })) };
        let mut interp = Interp::new(Box::new(StubKernel::new()), Box::new(loader));
        interp.set_fuel(Some(EVAL_STEP_LIMIT));
        let env = interp.load_parsed(SCOPE_PATH, Rc::new(m)).ok()?;
        Some(Evaluator { interp, module: env })
    }

    pub fn eval_src(&mut self, src: &str) -> Result<Value, String> {
        self.eval_src_with_limit(src, EVAL_STEP_LIMIT)
    }

    /// Evaluate with a fuel budget of at most `limit` steps (the per-site
    /// limit, or what is left of the file's total budget).
    pub fn eval_src_with_limit(&mut self, src: &str, limit: u64) -> Result<Value, String> {
        let module = self.module.clone();
        // A fresh budget per evaluation: one hostile site cannot starve the
        // others of fuel, and each refusal costs at most one budget.
        self.interp.set_fuel(Some(limit));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.interp.eval_in(&module, src)));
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
    impl fs_syntax::visit::Visitor<'_> for V {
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

/// Interpreter-backed typecheck validation (needs the std library sources).
///
/// The evaluation sites of a file share one budget ([`crate::Budget`]): the
/// per-site fuel bounds a single evaluation, this bounds the file.
pub fn check_typechecks(module: &Module, model: &ModuleModel, std_dir: &Path, budget: &mut crate::Budget, out: &mut Vec<Finding>) {
    if !model.std_visible {
        return;
    }
    let std = StdIndex::get();
    let sites: Vec<_> = crate::ast_util::as_sites(module, crate::ast_util::AsScope::ConstantContexts)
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
        if budget.exhausted() {
            return;
        }
        if contains_call(inner) {
            continue;
        }
        let Some(pred) = std.typecheck_predicate(&ty.name) else { continue };
        let src = format!("{pred}({})", print_expr(inner));
        // The steps this site may spend: the per-site limit, and what is left
        // of the file's total budget.
        let limit = match budget.eval_steps {
            Some(left) => EVAL_STEP_LIMIT.min(left),
            None => EVAL_STEP_LIMIT,
        };
        // Any other outcome (true, or not evaluable statically): nothing to report.
        let before = ev.interp.fuel().unwrap_or(limit);
        let outcome = ev.eval_src_with_limit(&src, limit);
        let spent = before.saturating_sub(ev.interp.fuel().unwrap_or(0));
        if let Some(left) = budget.eval_steps.as_mut() {
            *left = left.saturating_sub(spent);
        }
        if let Ok(Value::Bool(false)) = outcome {
            out.push(Finding::new(
                "typecheck-failed",
                site.span,
                format!(
                    "value does not satisfy `{pred}` (the documented typecheck of `{}`), evaluated by the interpreter against the std library",
                    ty.name
                ),
            ));
        }
    }
}
