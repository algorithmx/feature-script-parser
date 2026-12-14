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
pub mod const_eval;
pub mod eval;
pub mod facts;
pub mod facts_ir;
pub mod feature;
pub mod geometry2d;
pub mod history;
pub mod imports;
pub mod model;
pub mod operations;
pub mod rules;
pub mod scope;
pub mod stdgraph;
pub mod stdlib;
pub mod units;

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
    /// The finding may not hold for a file written against an older
    /// FeatureScript version (a std name, enum member, type or module that may
    /// have existed then, or a form Onshape accepted then); see the registry's
    /// `when_older` and the version policy of [`analyze`].
    pub version_sensitive: bool,
    /// The file version from which this finding holds, where one was recorded
    /// for its subject (a std name with a known removal version,
    /// [`crate::facts::OnshapeFacts::removed_std_version`]); else the rule's
    /// cutoff, else the reference version applies.
    pub since: Option<u64>,
    /// The name the finding is about (unknown identifiers and types), for
    /// consumers that relate findings to declarations (recovered-tree filtering).
    pub subject: Option<String>,
}

impl Finding {
    pub fn new(rule: &'static str, span: Span, message: impl Into<String>) -> Finding {
        let severity = rules::rule(rule).map_or(Severity::Warning, |r| r.severity);
        let version_sensitive = rules::rule(rule).is_some_and(|r| r.since_version.is_some());
        Finding { rule, severity, span, message: message.into(), basis: None, version_sensitive, subject: None, since: None }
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
    pub fn version_sensitive_if(mut self, std: bool) -> Finding {
        self.version_sensitive |= std;
        self
    }

    pub fn std_source(mut self) -> Finding {
        self.basis = Some("std-source");
        self
    }

    pub fn version_sensitive(mut self) -> Finding {
        self.version_sensitive = true;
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
    /// The work budget of this file's analysis (a deadline and a total
    /// evaluation budget). Without one the analysis runs to the end.
    pub budget: Budget,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum StdMode {
    #[default]
    None,
    DocIndexFallback,
    StdSource,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct AnalysisCoverage {
    pub std_mode: StdMode,
    pub unresolved_imports: usize,
    pub opaque_operation_helpers: usize,
    pub unverified_kernel_ops: usize,
}

/// The work budget of one file's analysis.
///
/// The interpreter's own bounds (a call depth, a stack budget, a fuel budget
/// per evaluation site) keep a *single* evaluation finite; this budget bounds
/// the file as a whole, so that a file with very many evaluation sites cannot
/// make the linter take unbounded time.
#[derive(Clone, Debug, Default)]
pub struct Budget {
    /// When the analysis must stop (a wall-clock deadline).
    pub deadline: Option<std::time::Instant>,
    /// The interpreter steps left for the whole file (`None`: no limit).
    pub eval_steps: Option<u64>,
}

impl Budget {
    /// A budget with a deadline of `seconds` from now and a total of
    /// `eval_steps` interpreter steps.
    pub fn with_limits(seconds: u64, eval_steps: u64) -> Budget {
        let deadline = std::time::Instant::now().checked_add(std::time::Duration::from_secs(seconds));
        Budget { deadline, eval_steps: Some(eval_steps) }
    }

    /// Is the budget spent? The analysis stops and says so.
    pub fn exhausted(&self) -> bool {
        if let Some(d) = self.deadline {
            if std::time::Instant::now() >= d {
                return true;
            }
        }
        self.eval_steps == Some(0)
    }

    /// What the budget ran out of, for the message of the finding.
    pub fn spent_on(&self) -> &'static str {
        if self.deadline.is_some_and(|d| std::time::Instant::now() >= d) {
            return "the time budget";
        }
        "the evaluation budget"
    }
}

/// Run every analysis pass over a parsed module.
/// Drop findings that a more specific finding within their span already
/// explains (`RuleInfo::explained_by`, e.g. a failed typecheck on a bound spec
/// that a `bound-spec-*` rule describes).
fn drop_explained(out: &mut Vec<Finding>) {
    let explains = |f: &Finding, by: &Finding| {
        if !rules::rule(f.rule).is_some_and(|r| r.explained_by.contains(&by.rule)) {
            return false;
        }
        let within = |inner: &Finding, outer: &Finding| inner.span.start >= outer.span.start && inner.span.end <= outer.span.end;
        // The bounds pass marks an argument it refuses at the constant's
        // initializer (check 16e) and "Expected a range" at the call, which
        // encloses the argument Onshape shows nothing more for.
        within(by, f) || (by.message.ends_with("Expected a range") && within(f, by))
    };
    // Only a finding whose rule is named by another's `explained_by` can
    // explain it, and few rules are named: the findings are indexed by rule
    // instead of compared pairwise, so the pass costs the number of findings
    // times the number of explainers, not its square.
    let mut explainers: std::collections::HashSet<&'static str> = std::collections::HashSet::new();
    for r in rules::RULES {
        for e in r.explained_by {
            explainers.insert(e);
        }
    }
    let mut by_rule: std::collections::HashMap<&'static str, Vec<&Finding>> = std::collections::HashMap::new();
    for f in out.iter() {
        if explainers.contains(f.rule) {
            by_rule.entry(f.rule).or_default().push(f);
        }
    }
    let keep: Vec<bool> = out
        .iter()
        .map(|f| {
            let mut candidates: Vec<&Finding> = Vec::new();
            if let Some(r) = rules::rule(f.rule) {
                for rule in r.explained_by {
                    if let Some(list) = by_rule.get(rule) {
                        candidates.extend(list.iter().copied());
                    }
                }
            }
            !candidates.into_iter().any(|by| explains(f, by))
        })
        .collect();
    let mut keep = keep.into_iter();
    out.retain(|_| keep.next().unwrap_or(false));
}

pub fn analyze(module: &Module, opts: &Options) -> Vec<Finding> {
    analyze_with_coverage(module, opts).0
}

pub fn analyze_with_coverage(module: &Module, opts: &Options) -> (Vec<Finding>, AnalysisCoverage) {
    let graph = opts.std_dir.as_deref().and_then(stdgraph::StdGraph::load);
    // The import export cache lives exactly as long as this `analyze` call
    // (M07): bounded per linted file, and a target edited between runs is
    // re-read instead of served from a process-wide static.
    let import_cache = std::cell::RefCell::new(std::collections::HashMap::new());
    let resolver = imports::Resolver {
        map: opts.import_map.as_deref(),
        dir: opts.file.as_deref().and_then(|f| f.parent()),
        graph: graph.as_deref(),
        cache: &import_cache,
    };
    let mut model = model::ModuleModel::build_full(module, graph.as_deref(), Some(resolver));
    model.graph = graph.clone();
    let mut out = Vec::new();
    let mut budget = opts.budget.clone();
    let mut op_cov = operations::OperationCoverage::default();
    // Every pass checks the budget: a file that takes too long is reported as
    // incomplete rather than analysed to the end.
    let mut exhausted = false;
    model::check_structure(module, &model, graph.as_deref(), &mut out);
    exhausted |= budget.exhausted();
    // The fact spine: who calls whom and what the preconditions establish, read once for every pass.
    let facts = facts_ir::PreconditionFacts::build(module, &model);
    let calls = facts_ir::CallGraph::build(module, &model);
    if !exhausted {
        scope::check(module, &model, &facts, &calls, &mut out);
        exhausted |= budget.exhausted();
    }
    // What a local helper does to its IDs is computed once and shared: the operation pass applies it, the 2D pass reads which helpers only union.
    let helper_summaries = operations::helper_summaries(module, &model);
    if !exhausted {
        op_cov = operations::check_with_coverage(module, &model, &helper_summaries, &mut out);
        exhausted |= budget.exhausted();
    }
    if !exhausted {
        geometry2d::check(module, &model, &helper_summaries, &budget, &mut out);
        exhausted |= budget.exhausted();
    }
    if !exhausted {
        feature::check(module, &model, &mut out);
        exhausted |= budget.exhausted();
    }
    if !exhausted {
        bounds::check(module, &model, &mut out);
        exhausted |= budget.exhausted();
    }
    if !exhausted {
        if let Some(dir) = &opts.std_dir {
            eval::check_typechecks(module, &model, dir, &mut budget, &mut out);
            exhausted |= budget.exhausted();
        }
    }
    if exhausted {
        out.push(Finding::new(
            "analysis-budget-exhausted",
            Span::new(0, 0),
            format!("the analysis of this file stopped when {} ran out: its findings are incomplete", budget.spent_on()),
        ));
    }
    drop_explained(&mut out);
    apply_version_policy(module, &model, opts.std_version.or(graph.as_ref().and_then(|g| g.version)), &mut out);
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
    for m in &model.mismatched_imports {
        let held = match &m.held {
            Some(h) => format!("the file the linter read holds microversion `{h}`"),
            None => "the import map does not say which microversion the file holds".to_string(),
        };
        out.push(Finding::new(
            "import-microversion-unverified",
            m.span,
            format!(
                "import `{}` pins microversion `{}`, but {held}: the text the linter read may not be the text the importer meant",
                m.path, m.pinned
            ),
        ));
    }
    // The message is part of the key, so that the order of two findings of the
    // same rule at the same place does not depend on the order they were found.
    out.sort_by(|a, b| (a.span.start, a.span.end, a.rule, &a.message).cmp(&(b.span.start, b.span.end, b.rule, &b.message)));
    out.dedup();
    let std_mode = if graph.is_some() && !model.std_fallback {
        StdMode::StdSource
    } else if model.std_visible || model.std_fallback {
        StdMode::DocIndexFallback
    } else {
        StdMode::None
    };
    let coverage = AnalysisCoverage {
        std_mode,
        unresolved_imports: model.unresolved_imports.len(),
        opaque_operation_helpers: op_cov.opaque_operation_helpers,
        unverified_kernel_ops: op_cov.unverified_kernel_ops,
    };
    (out, coverage)
}

/// Version awareness. A file whose `FeatureScript N;` header is older than a
/// rule's cutoff gets each version-sensitive finding of that rule at the
/// severity declared in `when_older`, with a note. The cutoff is the rule's
/// `since_version` where a version search recorded one (the v6 plan: 442 for
/// the legacy bound-spec form, 275 for a Query parameter without filter), else
/// the reference version (the loaded std copy's, else
/// [`rules::REFERENCE_VERSION`]). Runs before the precondition summary, so a
/// finding lowered here no longer counts as hiding the feature.
fn apply_version_policy(module: &Module, model: &model::ModuleModel, std_version: Option<u64>, out: &mut [Finding]) {
    let Some(fs_syntax::ast::Version::Number(fv)) = module.header.as_ref().map(|h| &h.version) else { return };
    let fv = *fv;
    let (reference, what) = match std_version {
        Some(sv) => (sv, "std is"),
        None => (rules::REFERENCE_VERSION, "the reference version is"),
    };
    for f in out.iter_mut().filter(|f| f.version_sensitive) {
        let Some(rule) = rules::rule(f.rule) else { continue };
        let Some((severity, note)) = rule.when_older else { continue };
        if fv >= f.since.or(rule.since_version).unwrap_or(reference) {
            // A file newer than the std copy: a name the std exports at the file's
            // version, which the copy lacks (the public mirror stops at 2960; the std
            // gained `SMApplicationType` by 3132, check 20h), is an info that says so --
            // a name the copy has is reported as usual (check 18 [C1] [C3]: assigning to
            // a std function is "Variable isInteger not found.").
            let Some(name) = &f.subject else { continue };
            if !(reference < fv && rule.since_version.is_none() && model.std_name_missed_by_copy(name)) {
                continue;
            }
            if severity_rank(severity) < severity_rank(f.severity) {
                f.severity = severity;
            }
            f.message.push_str(&format!(
                " (file targets FeatureScript {fv}; {what} {reference}: the Standard Library exports `{name}` at version {fv}, and the std copy in use is older)"
            ));
            continue;
        }
        // A finding about a name the std never exported at the file's version is not
        // lowered: it was unknown then as it is now (checks 20c/20d: flagged at 1540). One
        // about a name the std exported then says so (check 11b: valid at 1420).
        let mut note = note.to_string();
        if let Some(name) = &f.subject {
            match crate::history::presence(name, fv) {
                crate::history::Presence::Never => continue,
                crate::history::Presence::Existed => {
                    note = format!("the Standard Library exported `{name}` at version {{N}} and no more");
                }
                crate::history::Presence::Unknown => {}
            }
        }
        if severity_rank(severity) < severity_rank(f.severity) {
            f.severity = severity;
        }
        let note = note.replace("{N}", &fv.to_string());
        if rule.since_version.is_some() {
            f.message.push_str(&format!(" (file targets FeatureScript {fv}: {note})"));
        } else {
            f.message.push_str(&format!(" (file targets FeatureScript {fv}; {what} {reference}: {note})"));
        }
    }
}

fn severity_rank(s: Severity) -> u8 {
    match s {
        Severity::Error => 2,
        Severity::Warning => 1,
        _ => 0,
    }
}
