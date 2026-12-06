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

pub mod ast_util;
pub mod bounds;
pub mod eval;
pub mod feature;
pub mod imports;
pub mod model;
pub mod rules;
pub mod scope;
pub mod stdgraph;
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
    /// Per-finding basis override: `Some("std-source")` when the finding rests on
    /// facts read from the std-library source rather than the documentation.
    pub basis: Option<&'static str>,
    /// The finding is about the existence/shape of Standard Library API (a std
    /// name, enum member, type or signature), which may differ between the
    /// file's FeatureScript version and the loaded std copy.
    pub std_api: bool,
    /// The name the finding is about (unknown identifiers and types), for
    /// consumers that relate findings to declarations (recovered-tree filtering).
    pub subject: Option<String>,
}

impl Finding {
    pub fn new(rule: &'static str, span: Span, message: impl Into<String>) -> Finding {
        let severity = rules::rule(rule).map_or(Severity::Warning, |r| r.severity);
        Finding { rule, severity, span, message: message.into(), basis: None, std_api: false, subject: None }
    }

    /// Override the rule's default severity for this finding.
    pub fn with_severity(mut self, severity: Severity) -> Finding {
        self.severity = severity;
        self
    }

    /// Record the name this finding is about.
    pub fn about(mut self, name: &str) -> Finding {
        self.subject = Some(name.to_string());
        self
    }

    /// Mark as a Standard Library API finding when `std` holds.
    pub fn std_api_if(mut self, std: bool) -> Finding {
        self.std_api |= std;
        self
    }

    pub fn std_source(mut self) -> Finding {
        self.basis = Some("std-source");
        self
    }

    pub fn std_api(mut self) -> Finding {
        self.std_api = true;
        self
    }
}

#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Directory with the Onshape std-library `.fs` sources, enabling
    /// interpreter-backed typecheck evaluation.
    pub std_dir: Option<PathBuf>,
    /// Path of the linted file (for directory-based import resolution).
    pub file: Option<PathBuf>,
    /// `--import-map`: where imports of other Feature Studios live locally.
    pub import_map: Option<std::sync::Arc<imports::ImportMap>>,
    /// Override of the std copy's FeatureScript version (else detected).
    pub std_version: Option<u64>,
}

/// Rules whose findings are about the existence or shape of Standard Library
/// API. For a file whose `FeatureScript N;` header is older than the loaded std
/// copy they are at most warnings, with a note: the API may have existed then.
pub const STD_API_RULES: &[&str] =
    &["unknown-identifier", "unknown-enum-member", "unknown-type", "call-arity", "unknown-std-module", "unknown-std-symbol"];

/// Run every analysis pass over a parsed module.
/// Drop findings that a more specific finding within their span already
/// explains (`RuleInfo::explained_by`, e.g. a failed typecheck on a bound spec
/// that a `bound-spec-*` rule describes).
fn drop_explained(out: &mut Vec<Finding>) {
    let explains = |f: &Finding, by: &Finding| {
        rules::rule(f.rule).is_some_and(|r| r.explained_by.contains(&by.rule)) && by.span.start >= f.span.start && by.span.end <= f.span.end
    };
    let keep: Vec<bool> = out.iter().map(|f| !out.iter().any(|by| explains(f, by))).collect();
    let mut keep = keep.into_iter();
    out.retain(|_| keep.next().unwrap());
}

pub fn analyze(module: &Module, opts: &Options) -> Vec<Finding> {
    let graph = opts.std_dir.as_deref().and_then(stdgraph::StdGraph::load);
    let resolver =
        imports::Resolver { map: opts.import_map.as_deref(), dir: opts.file.as_deref().and_then(|f| f.parent()), graph: graph.as_deref() };
    let mut model = model::ModuleModel::build_full(module, graph.as_deref(), Some(resolver));
    model.graph = graph.clone();
    let mut out = Vec::new();
    model::check_structure(module, &model, graph.as_deref(), &mut out);
    scope::check(module, &model, &mut out);
    feature::check(module, &model, &mut out);
    bounds::check(module, &model, &mut out);
    if let Some(dir) = &opts.std_dir {
        eval::check_typechecks(module, &model, dir, &mut out);
    }
    drop_explained(&mut out);
    feature::summarize_precondition_failures(module, &mut out);
    for u in &model.unresolved_imports {
        let form = if u.external { "a tab of another document" } else { "another tab of this document" };
        out.push(Finding::new(
            "unresolved-import",
            u.span,
            format!(
                "import `{}` ({form}) could not be resolved: its exported names are unknown here, so unknown-name checks are relaxed in this file (map it with `--import-map` or put `<element id>.fs` next to this file)",
                u.path
            ),
        ));
    }
    let file_version = match module.header.as_ref().map(|h| &h.version) {
        Some(fs_syntax::ast::Version::Number(n)) => Some(*n),
        _ => None,
    };
    let std_version = opts.std_version.or(graph.as_ref().and_then(|g| g.version));
    if let (Some(fv), Some(sv)) = (file_version, std_version) {
        if fv < sv {
            for f in out.iter_mut().filter(|f| f.std_api) {
                if f.severity == Severity::Error {
                    f.severity = Severity::Warning;
                }
                f.message.push_str(&format!(" (file targets FeatureScript {fv}; std is {sv}: the API may have differed at version {fv})"));
            }
        }
    }
    out.sort_by_key(|f| (f.span.start, f.span.end, f.rule));
    out.dedup();
    out
}
