//! `fs-analysis` — static analysis for Onshape FeatureScript.
//!
//! Three mechanisms, all grounded in the official documentation
//! (<https://cad.onshape.com/FsDoc/>), each rule citing its page in
//! [`rules::RULES`]:
//!
//! 1. **AST rules** over a resolved scope/symbol model ([`scope`]):
//!    unknown names (import-aware), redeclaration, use-before-declaration,
//!    unused locals, unreachable code, predicate restrictions, operator
//!    overload rules, enum members, ...
//! 2. **Schema-driven validation** against the documented Standard Library
//!    ([`stdlib`]): call arity, `is`-constraint compatibility of statically
//!    known argument types, definition-map fields, enum members, and the
//!    feature-dialog (UI) schema of `uispec.html` ([`feature`]), including
//!    bound-spec validation ([`bounds`]).
//! 3. **Selective interpreter evaluation** ([`eval`]): closed constant
//!    expressions tagged `as T` are evaluated with `fs-interp` and T's
//!    documented typecheck predicate is run — only when a std-library
//!    directory is supplied (the library source is not bundled).

pub mod bounds;
pub mod eval;
pub mod feature;
pub mod model;
pub mod rules;
pub mod scope;
pub mod stdlib;

use fs_syntax::ast::Module;
use fs_syntax::{Severity, Span};
use std::path::PathBuf;

/// One analysis result.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub rule: &'static str,
    pub severity: Severity,
    pub span: Span,
    pub message: String,
}

impl Finding {
    pub fn new(rule: &'static str, span: Span, message: impl Into<String>) -> Finding {
        let severity = rules::rule(rule).map_or(Severity::Warning, |r| r.severity);
        Finding {
            rule,
            severity,
            span,
            message: message.into(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Directory with the Onshape std-library `.fs` sources, enabling
    /// interpreter-backed typecheck evaluation.
    pub std_dir: Option<PathBuf>,
}

/// Run every analysis pass over a parsed module.
pub fn analyze(module: &Module, opts: &Options) -> Vec<Finding> {
    let model = model::ModuleModel::build(module);
    let mut out = Vec::new();
    model::check_structure(module, &model, &mut out);
    scope::check(module, &model, &mut out);
    feature::check(module, &model, &mut out);
    bounds::check(module, &model, &mut out);
    if let Some(dir) = &opts.std_dir {
        eval::check_typechecks(module, &model, dir, &mut out);
    }
    out.sort_by_key(|f| (f.span.start, f.span.end, f.rule));
    out.dedup();
    out
}
