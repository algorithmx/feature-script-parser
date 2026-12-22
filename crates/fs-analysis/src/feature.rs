//! Feature declarations and the feature-dialog (UI) schema.
//!
//! Source: <https://cad.onshape.com/FsDoc/uispec.html> ("Onshape creates the
//! feature dialog by doing a static analysis (rather than an execution) of
//! the feature declaration, primarily of the precondition"), plus
//! <https://cad.onshape.com/FsDoc/annotations.html>. The parameter kinds, the
//! annotation keys each kind documents, and the extra constraints are
//! tables below so new kinds are one row each.

use crate::facts_ir::{self, Applied, SpecKind};
use crate::model::{GKind, ModuleModel, TypeStatus};
use crate::scope::literal_key;
use crate::stdlib::is_standard_type;
use crate::Finding;
use fs_syntax::ast::*;
use fs_syntax::Severity::{Error, Info};
use fs_syntax::Span;
use std::collections::{HashMap, HashSet};

/// Feature annotation keys, uispec.html (Feature annotations).
pub const FEATURE_ANNOTATION_KEYS: &[&str] = &[
    "Feature Type Name",
    "Manipulator Change Function",
    "Editing Logic Function",
    "Filter Selector",
    "Feature Name Template",
    "Tooltip Template",
    "UIHint",
    "Feature Type Description",
    "Icon",
    "Description Image",
];

/// Enums a query "Filter" may combine values of: those of uispec.html (Queries) and, seen at
/// Onshape 3132, `QueryFilterCompound`, `SMApplicationType` and `InContextObject` (check 20h;
/// the std filters with them). Any other enum is "Unhandled enum type".
pub const QUERY_FILTER_ENUMS: &[&str] = &[
    "BodyType",
    "EntityType",
    "GeometryType",
    "ConstructionObject",
    "AllowMeshGeometry",
    "AllowFlattenedGeometry",
    "ActiveSheetMetal",
    "SheetMetalDefinitionEntityType",
    "ModifiableEntityOnly",
    "AllowEdgePoint",
    "SketchObject",
    "EdgeTopology",
    "QueryFilterCompound",
    "SMApplicationType",
    "InContextObject",
];

/// Group annotation keys, uispec.html (Parameter groups).
pub const GROUP_KEYS: &[&str] = &["Group Name", "Collapsed By Default", "Driving Parameter"];

#[derive(Clone, Debug, PartialEq)]
pub enum PKind {
    Boolean,
    Str,
    /// The enum name and the span of its use as the parameter type (the
    /// enum-export finding is reported there, inside `add_param`).
    Enum(String, Span),
    /// isLength / isAngle / isInteger / isReal
    Quantity(String),
    Anything,
    Query,
    LookupTable,
    Array,
    /// Other `is T` parameter (reference parameters, ...): keys not checked.
    Other(String),
}

impl PKind {
    /// Documented annotation keys, uispec.html sections Booleans, Strings,
    /// Enums, Quantities, Queries, Lookup tables, Arrays, Description,
    /// UIHints. `None` = not checked.
    fn keys(&self) -> Option<&'static [&'static str]> {
        Some(match self {
            PKind::Boolean => &["Name", "Default", "UIHint", "Description"],
            PKind::Str => &["Name", "Default", "MaxLength", "MinLength", "UIHint", "Description"],
            PKind::Enum(..) => &["Name", "Default", "Icon", "UIHint", "Description"],
            PKind::Quantity(_) => &["Name", "UIHint", "Icon", "Description"],
            PKind::Anything => &["Name", "Default", "UIHint", "Icon", "Description"],
            PKind::Query => &["Name", "Filter", "MaxNumberOfPicks", "UIHint", "Description"],
            PKind::LookupTable => &["Name", "Lookup Table", "UIHint", "Description"],
            PKind::Array => &["Name", "Item name", "Item label template", "Driven query", "Show labels only", "UIHint", "Description"],
            PKind::Other(_) => return None,
        })
    }
    fn label(&self) -> String {
        match self {
            PKind::Boolean => "boolean".into(),
            PKind::Str => "string".into(),
            PKind::Enum(e, _) => format!("enum {e}"),
            PKind::Quantity(p) => format!("{p} quantity"),
            PKind::Anything => "isAnything".into(),
            PKind::Query => "Query".into(),
            PKind::LookupTable => "LookupTablePath".into(),
            PKind::Array => "array".into(),
            PKind::Other(t) => t.clone(),
        }
    }
}

/// `is T` parameters Onshape 3132 accepts that are not enums: `FeatureList`
/// and `PartStudioData` (check 23), and the special hidden-parameter types the
/// Standard Library's own features use, which Onshape compiles cleanly
/// (`ImageData`, `CADImportData`, `ForeignId`, `TableData`, `BuildFunction`:
/// decal.fs, importForeign.fs, tabReferences.fs, importDerived.fs). Any other
/// user type is refused: "Cannot create parameter for non-enum user type T"
/// (check 23).
const REFERENCE_PARAMETER_TYPES: &[&str] =
    &["FeatureList", "PartStudioData", "ImageData", "CADImportData", "ForeignId", "TableData", "BuildFunction"];

/// Start of the expression of a statement: a parameter specification is
/// reported there, not at an annotation in front of it (Onshape 3132, check
/// 23b [E2]: 122:9).
fn spec_start(s: &Stmt) -> u32 {
    match &s.kind {
        StmtKind::Expr(e) => e.span.start,
        _ => s.span.start,
    }
}

/// How the compared-to operand of a comparison resolves (see
/// `FeatureCx::compared_to`).
#[derive(PartialEq, Eq)]
enum ComparedTo {
    Ok,
    /// An unknown name: not precomputable.
    UnknownName,
    /// `Enum.MEMBER` with a member that does not exist at the file's version.
    InvalidMember,
}

/// A parameter reference in a visibility condition (see
/// `FeatureCx::cond_ref`).
#[derive(PartialEq, Eq)]
enum CondRef {
    /// Not a reference to a parameter of the feature.
    NotAParam,
    /// A parameter that is defined there.
    Defined,
    /// A parameter that is not: never specified, specified later, or specified
    /// before with a failing specification.
    Undefined,
}

/// A finding of the array rules that gets its "definition.<p>: " prefix only
/// where Onshape 3132 shows one (see `FeatureCx::fix_array_prefixes`).
struct LaterPrefix {
    index: usize,
    param: String,
    /// Prefix it whatever follows: the parameter's own spec had the problem.
    always: bool,
}

struct FeatureCx<'m, 'a> {
    model: &'m ModuleModel<'a>,
    out: &'m mut Vec<Finding>,
    /// Every parameter name in the feature (top level and inner), for the
    /// "only once per feature" rule.
    all: HashMap<String, Span>,
    /// Top-level parameters (on `definition`) with kinds, in order.
    top: Vec<(String, PKind)>,
    /// A factored-out predicate we cannot see into was used.
    opaque: bool,
    visiting: HashSet<String>,
    /// Name of the `definition` parameter, for Onshape-style "definition.x: ..." messages.
    def: String,
    /// Array parameters by name; `true` when "MaxNumberOfPicks" without a
    /// "Driven query" made the specification fail (its loop is then "not
    /// defined", onshape-case 11 \[C]; check 23c \[A]).
    arrays: HashMap<String, bool>,
    /// Array-parameter spec statements, by start offset: the parameter.
    array_specs: HashMap<u32, String>,
    /// Array parameters whose spec statement is directly followed by a loop
    /// over them.
    array_has_loop: HashSet<String>,
    /// Depth of array-parameter loops around the statement being analysed:
    /// an array parameter in there is refused (check 23c \[F]).
    array_loop_depth: usize,
    /// Start of the statement analysed as a parameter specification (Onshape
    /// puts some parameter messages at its start), and the root it is
    /// specified on (`definition`, or the item of an array loop).
    spec_span: Span,
    spec_root: String,
    /// Start of the whole statement, an annotation in front included: where
    /// Onshape 3132 marks the Query and lookup-table parameter messages
    /// (checks 20e, 23).
    stmt_start: u32,
    /// A type the parameter being added cannot have: reported inside
    /// `add_param`, which adds the prefix.
    type_problem: Option<(&'static str, String, Span)>,
    /// The bounds argument of the quantity predicate being added is not a
    /// spec map: its analysis fails (checks 02c [C5], 16b).
    bounds_bad: bool,
    /// A parameter specification has failed so far in this precondition.
    any_failure: bool,
    /// Top-level parameters whose specification failed: a visibility condition
    /// on one of them is a condition on a parameter that is not defined
    /// (check 02e).
    failed: HashSet<String>,
    /// The Query parameter being added failed the filter check: Onshape 3132
    /// then shows only that message, not a UI hint it cannot convert (check 23d
    /// \[E] against \[K]).
    skip_uihint: bool,
    /// The last parameter specification failed: Onshape 3132 prefixes the
    /// messages of what follows it in the precondition with that parameter
    /// (checks 02b, 02c, onshape-case 41 \[C]).
    last_failed: bool,
    later_prefix: Vec<LaterPrefix>,
    /// Last parameter specified (Onshape prefixes statement errors with it).
    last: Option<String>,
}

fn ann_get<'e>(a: Option<&'e Annotation>, key: &str) -> Option<&'e MapEntry> {
    a?.entries.iter().find(|e| literal_key(&e.key).as_deref() == Some(key))
}

use crate::ast_util::strip_paren as strip;

/// `root[expr]` with a non-literal key, root one of `roots`.
fn dynamic_param(e: &Expr, roots: &[String]) -> bool {
    matches!(&e.kind, ExprKind::Index { object, index, .. }
        if matches!(&object.kind, ExprKind::Ident(r) if roots.contains(r)) && !matches!(index.kind, ExprKind::Str(_)))
}

/// `root.name` where root is one of `roots`.
fn param_ref<'e>(e: &'e Expr, roots: &[String]) -> Option<(&'e str, &'e str, Span)> {
    if let ExprKind::Member { object, name, safe: false } = &e.kind {
        if let ExprKind::Ident(r) = &object.kind {
            if roots.contains(r) {
                return Some((r.as_str(), name.name.as_str(), name.span));
            }
        }
    }
    None
}

/// Add "Nonconforming feature function 'X': precondition analysis failed" for
/// every UI feature whose precondition has an error-level finding of a
/// rule flagged `hides_feature` in the registry (run after all passes, since bound specs are checked
/// separately).
pub fn summarize_precondition_failures(module: &Module, out: &mut Vec<Finding>) {
    // Top-level constants by name: a precondition that uses one (e.g. a bound
    // spec constant) fails with it (Onshape check 09: the legacy spec in
    // `LEGACY_INT_BOUNDS` hid the feature that used it).
    let consts: HashMap<&str, (&VarDecl, Span)> = module
        .items
        .iter()
        .filter_map(|i| match &i.kind {
            ItemKind::Const(v) => Some((v.name.name.as_str(), (v, i.span))),
            _ => None,
        })
        .collect();
    let mut extra = Vec::new();
    for (item, v, sig, _) in crate::ast_util::features(module) {
        if !crate::ast_util::has_feature_type_name(item.annotation.as_ref()) {
            continue;
        }
        let Some(pre) = &sig.precondition else { continue };
        let mut regions = vec![pre.span];
        // Constants the precondition names, and constants those name (a table
        // built from other table constants: check 23b [F5]).
        let mut queue: Vec<&str> = crate::ast_util::idents_in_block(pre).into_iter().collect();
        let mut seen: HashSet<&str> = queue.iter().copied().collect();
        while let Some(n) = queue.pop() {
            if let Some((decl, span)) = consts.get(n) {
                regions.push(*span);
                if let Some(init) = &decl.init {
                    for m in crate::ast_util::idents_in_expr(init) {
                        if seen.insert(m) {
                            queue.push(m);
                        }
                    }
                }
            }
        }
        let failed = out.iter().any(|f| {
            f.severity == fs_syntax::Severity::Error
                && crate::rules::rule(f.rule).is_some_and(|r| r.hides_feature)
                && regions.iter().any(|r| f.span.start >= r.start && f.span.end <= r.end)
        });
        if failed {
            extra.push(Finding::new(
                "precondition-analysis-failed",
                v.name.span,
                format!("Nonconforming feature function '{}': precondition analysis failed", v.name.name),
            ));
        }
    }
    out.extend(extra);
}

/// The kind of the dialog parameter a specification declares, from the kind
/// the precondition facts give it (`facts_ir::SpecKind`). `None` for the call
/// of a factored predicate, which declares no parameter of its own.
fn parameter_kind(spec: &SpecKind, model: &ModuleModel) -> Option<PKind> {
    Some(match *spec {
        SpecKind::Type { ty, span } => type_kind(ty, span, model),
        SpecKind::Quantity { predicate, .. } => PKind::Quantity(predicate.to_string()),
        SpecKind::Anything => PKind::Anything,
        SpecKind::Other(f) => PKind::Other(f.to_string()),
        SpecKind::Factored(_) => return None,
    })
}

/// The kind of the dialog parameter a type specification declares (uispec.html,
/// the parameter types), and where the type is written.
fn type_kind(ty: &str, span: Span, model: &ModuleModel) -> PKind {
    match ty {
        "boolean" => PKind::Boolean,
        "string" => PKind::Str,
        "Query" => PKind::Query,
        "LookupTablePath" => PKind::LookupTable,
        "array" => PKind::Array,
        t if model.is_enum(t) => PKind::Enum(t.to_string(), span),
        t => PKind::Other(t.to_string()),
    }
}

pub fn check(module: &Module, model: &ModuleModel, out: &mut Vec<Finding>) {
    for (item, v, sig, defaults) in crate::ast_util::features(module) {
        check_feature(item, v, sig, defaults, model, out);
    }
    // A constant with a "Feature Type Name" that is no feature call: Onshape
    // 3132 does not analyse it and reports "Nonconforming feature function
    // 'chk16gi': constant must be initialized with defineFeature(...)" (check
    // 16g [I]). Without that key, nothing is analysed (check 24c [E1]).
    for item in &module.items {
        if !ann_get(item.annotation.as_ref(), "Feature Type Name").is_some() {
            continue;
        }
        let ItemKind::Const(v) = &item.kind else { continue };
        let Some(init) = &v.init else { continue };
        // A call with a function literal is a feature (`features`): through another
        // function "Call must be to defineFeature", reported in `check_feature`.
        // A call of a definer without a function literal is not observed: not reported.
        let not_a_feature_call = crate::ast_util::feature_call(init).is_none()
            && !matches!(&init.kind, ExprKind::Call { callee, .. } if crate::ast_util::is_feature_definer(callee));
        if not_a_feature_call {
            out.push(Finding::new(
                "feature-initializer",
                v.name.span,
                format!("Nonconforming feature function '{}': constant must be initialized with defineFeature(...)", v.name.name),
            ));
        }
    }
}

fn check_feature(item: &Item, v: &VarDecl, sig: &FunctionSig, defaults: Option<&Expr>, model: &ModuleModel, out: &mut Vec<Finding>) {
    // Annotation.
    let ann = item.annotation.as_ref();
    // A "Feature Type Name" makes the constant a dialog feature whose
    // precondition Onshape 3132 analyses; an annotation without that key does
    // not: a bad parameter in it draws nothing (check 16g [M]; 24c [E1]). A
    // misspelt key is reported below.
    let ui_feature = crate::ast_util::has_feature_type_name(ann);
    if ann_get(ann, "Feature Type Name").is_some() {
        if let Some((callee, _, _)) = v.init.as_ref().and_then(crate::ast_util::feature_call) {
            if !crate::ast_util::is_feature_definer(callee) {
                // Onshape 3132 (check 16g [G]): the precondition is analysed as a
                // feature precondition all the same.
                out.push(Finding::new(
                    "feature-initializer",
                    callee.span,
                    format!("Nonconforming feature function '{}': Call must be to defineFeature", v.name.name),
                ));
            }
        }
    }
    match ann_get(ann, "Feature Type Name") {
        // uispec.html: "A constant needs a "Feature Type Name" to be processed as a
        // feature". Without any annotation this is a FeatureScript-callable feature
        // function (the std library has many, e.g. fCylinder): info only.
        // Onshape 3132 shows no marker either way (onshape-cases 08 [A] [B], 38 [F]);
        // without any annotation nothing is reported at all.
        None if ann.is_none() => {}
        None => out.push(Finding::new(
            "feature-missing-type-name",
            v.name.span,
            format!(
                "feature `{}` has an annotation but no \"Feature Type Name\", so it is not offered as a feature (Onshape shows no marker)",
                v.name.name
            ),
        )),
        Some(e) if !matches!(e.value.kind, ExprKind::Str(_)) => {
            out.push(Finding::new("annotation-value-type", e.value.span, "\"Feature Type Name\" must be a string"))
        }
        _ => {}
    }
    if let Some(a) = ann {
        for e in &a.entries {
            let Some(k) = literal_key(&e.key) else { continue };
            if !FEATURE_ANNOTATION_KEYS.contains(&k.as_str()) {
                out.push(Finding::new(
                    "unknown-feature-annotation-key",
                    e.key.span,
                    format!("\"{k}\" is not a documented feature annotation key"),
                ));
            }
            match k.as_str() {
                "Manipulator Change Function" | "Editing Logic Function" => match &e.value.kind {
                    ExprKind::Str(f) => {
                        // Not for a name an unresolved import may declare.
                        if model.local_overloads(f).is_empty() && !model.std_has(f) && !model.opaque_imports {
                            // Onshape 3132 (onshape-cases 38 [B]): "Nonconforming feature function
                            // 'ZZ38 typos': Editing logic function missingFn not found as a symbol".
                            let what = if k == "Editing Logic Function" { "Editing logic function" } else { "Manipulator change function" };
                            let fname = match ann_get(ann, "Feature Type Name").map(|e| &e.value.kind) {
                                Some(ExprKind::Str(t)) => t.clone(),
                                _ => v.name.name.clone(),
                            };
                            let mut text = format!("Nonconforming feature function '{fname}': {what} {f} not found as a symbol");
                            let mut finding = Finding::new("feature-callback-not-found", e.value.span, text.clone());
                            if model.std_index_only() {
                                // With the documentation index alone the std library's undocumented
                                // functions are not visible (corpus: `extrudeManipulatorChange`, the
                                // callback of a copy of the std's extrudeVertex), so, as for
                                // `unknown-identifier`, an unresolved name is only info here --
                                // unless it is a near miss of a known function, a likely typo.
                                let mut candidates: Vec<&str> = model.globals.keys().map(|k| k.as_str()).collect();
                                candidates.extend(crate::stdlib::StdIndex::get().names());
                                if crate::imports::near_miss(f, candidates).is_none() {
                                    text.push_str(" (not in the Standard Library documentation index; lint with the std-library source (--std) to resolve it)");
                                    finding.message = text;
                                    finding = finding.with_severity(fs_syntax::Severity::Info);
                                }
                            }
                            out.push(finding);
                        }
                    }
                    _ => {
                        out.push(Finding::new("annotation-value-type", e.value.span, format!("\"{k}\" must be a string naming a function")))
                    }
                },
                "Filter Selector" => {
                    let ok = match &e.value.kind {
                        ExprKind::Str(_) => true,
                        ExprKind::Array(items) => items.iter().all(|i| matches!(i.kind, ExprKind::Str(_))),
                        _ => false,
                    };
                    if !ok {
                        out.push(Finding::new(
                            "annotation-value-type",
                            e.value.span,
                            "\"Filter Selector\" must be a string or an array of strings",
                        ));
                    }
                }
                "UIHint" => uihint_form(&e.value, model, e.value.span, out),
                _ => {}
            }
        }
    }
    let fname = &v.name.name;
    // Onshape 3132 (onshape-cases 08 [D], 40 [A]): "Nonconforming feature function
    // 'c08NotExp': Missing export" -- only for annotated features (08 [A], with no
    // annotation, gets only "Unused declaration").
    if !item.export && ann_get(ann, "Feature Type Name").is_some() {
        out.push(Finding::new("feature-not-exported", v.name.span, format!("Nonconforming feature function '{fname}': Missing export")));
    }
    // Signature: function(context is Context, id is Id, definition is map). Checked for a
    // constant with a "Feature Type Name" only: without that key nothing is shown, whatever
    // the constraints (Onshape 3132, check 40b [M] [N] [P] -- the std's
    // `offsetSheetMetalFacesLegacy` has an untyped third argument and draws nothing).
    // The `function` keyword: where Onshape 3132 puts the notices on the
    // function's shape (onshape-cases 40 [B] [C]; check 40b [O]).
    let fn_span = match v.init.as_ref().map(|i| &i.kind) {
        Some(ExprKind::Call { args, .. }) => args.first().map_or(sig.span, |f| Span::new(f.span.start, f.span.start.saturating_add(1))),
        _ => sig.span,
    };
    let mut nonconforming = false;
    if ui_feature {
        let want = ["Context", "Id", "map"];
        let types: Vec<Option<&str>> = sig.params.iter().map(|p| p.ty.as_ref().map(|t| t.name.as_str())).collect();
        let first_bad = types.iter().zip(want).position(|(t, w)| *t != Some(w));
        nonconforming = sig.params.len() != 3;
        match (sig.params.len() != 3, first_bad) {
            // Onshape 3132 wording (onshape-cases 40 [B]); yellow there, but the feature is hidden.
            (true, _) => out.push(Finding::new(
                "feature-signature",
                fn_span,
                format!("Nonconforming feature function '{fname}': must have three arguments: context, id, definition"),
            )),
            // Onshape 3132 (check 40b): a yellow warning at the first argument whose
            // constraint is not the expected one, whatever the arguments are named ([C] [D]);
            // the argument count comes first ([O]).
            (false, Some(i)) => {
                let must =
                    ["first argument must be a context", "second argument must be an Id", "third argument (the definition) must be a map"];
                nonconforming = true;
                out.push(
                    Finding::new(
                        "feature-signature",
                        sig.params.get(i).map_or(sig.span, |p| p.name.span),
                        must.get(i).map_or_else(String::new, |m| format!("Nonconforming feature function '{fname}': {m}")),
                    )
                    .with_severity(fs_syntax::Severity::Warning),
                );
            }
            (false, None) => {}
        }
    }
    let def_name = sig.params.get(2).map(|p| p.name.name.clone()).unwrap_or_else(|| "definition".into());
    let Some(pre) = &sig.precondition else {
        if ui_feature {
            // Onshape 3132 wording (onshape-cases 40 [C]).
            out.push(Finding::new(
                "feature-missing-precondition",
                fn_span,
                format!("Nonconforming feature function '{fname}': Missing precondition"),
            ));
        }
        return;
    };
    if !ui_feature || nonconforming {
        // The dialog is built by static analysis of the precondition only for
        // constants processed as features (uispec.html, "Defining a feature
        // dialog"); otherwise the precondition is an ordinary precondition. The
        // same for a nonconforming signature: Onshape 3132 then shows no
        // "Unexpected statement" and no summary, and a variable of the precondition is
        // not visible in the body (check 40b [B] [O]).
        return;
    }
    let mut cx = FeatureCx {
        model,
        out,
        all: HashMap::new(),
        top: Vec::new(),
        opaque: false,
        visiting: HashSet::new(),
        def: def_name.clone(),
        arrays: HashMap::new(),
        array_specs: HashMap::new(),
        array_has_loop: HashSet::new(),
        array_loop_depth: 0,
        spec_span: Span::new(0, 0),
        spec_root: String::new(),
        stmt_start: 0,
        type_problem: None,
        bounds_bad: false,
        any_failure: false,
        failed: HashSet::new(),
        skip_uihint: false,
        last_failed: false,
        later_prefix: Vec::new(),
        last: None,
    };
    let roots = vec![def_name.clone()];
    cx.block(pre, &roots, true);
    cx.fix_array_prefixes();
    let declared: HashSet<String> = cx.top.iter().map(|(n, _)| n.clone()).collect();
    let opaque = cx.opaque;
    // Body references.
    if !opaque {
        let mut assigned = HashSet::new();
        let mut reads = Vec::new();
        collect_def_refs_block(&sig.body, &def_name, &mut assigned, &mut reads);
        let mut reported = HashSet::new();
        let defaulted: HashSet<String> = match defaults {
            Some(Expr { kind: ExprKind::Map(entries), .. }) => entries.iter().filter_map(|en| literal_key(&en.key)).collect(),
            _ => HashSet::new(),
        };
        for (name, span) in reads {
            if !declared.contains(&name) && !defaulted.contains(&name) && !assigned.contains(&name) && reported.insert(name.clone()) {
                out.push(Finding::new(
                    "undeclared-definition-parameter",
                    span,
                    format!("`{def_name}.{name}` is not specified in the feature precondition"),
                ));
            }
        }
        if let Some(Expr { kind: ExprKind::Map(entries), .. }) = defaults {
            for en in entries {
                if let Some(k) = literal_key(&en.key) {
                    if !declared.contains(&k) {
                        // defineFeature's defaults apply "when this feature is called in
                        // FeatureScript" (library.html#defineFeature-function-map), so a
                        // default for a hidden, FeatureScript-only parameter is legitimate:
                        // reported as info (possible typo) only.
                        out.push(Finding::new("undeclared-definition-parameter", en.key.span, format!("default for `{k}`, which is not specified in the feature precondition (fine for a FeatureScript-only parameter; check for a typo)")).with_severity(fs_syntax::Severity::Info));
                    }
                }
            }
        }
    }
}

/// `UIHint.X` or an array of them (uispec.html, UIHints). The std library also
/// writes hints as strings (`["DISPLAY_SHORT", "FIRST_IN_ROW"]`, e.g. extrude.fs);
/// that form is undocumented, so it is accepted when the string names a UIHint
/// member and reported otherwise (see GRAMMAR_AUDIT.md).
fn uihint_form(e: &Expr, model: &ModuleModel, at: Span, out: &mut Vec<Finding>) {
    let members = model.enum_members("UIHint");
    let mut check = |x: &Expr| match &strip(x).kind {
        ExprKind::Member { object, .. } if matches!(&object.kind, ExprKind::Ident(n) if n == "UIHint") => {}
        ExprKind::Str(s) => {
            if let Some(m) = &members {
                if !m.contains(s) {
                    // Onshape 3132 (onshape-case 07 [D]; check 23d [J] [K]):
                    // "definition.flip4: Can not convert OPPOSITE_DIRECTON to UIHint" at
                    // the specification (prefix added by the caller).
                    out.push(Finding::new("uihint-form", at, format!("Can not convert {s} to UIHint")));
                }
            }
        }
        // Computed hint lists (constants, concatenations) cannot be checked statically.
        ExprKind::Ident(_) | ExprKind::Call { .. } | ExprKind::Binary { .. } | ExprKind::Member { .. } => {}
        _ => out.push(Finding::new("uihint-form", at, "\"UIHint\" must be a `UIHint.X` value or an array of them")),
    };
    match &strip(e).kind {
        ExprKind::Array(items) => items.iter().for_each(&mut check),
        _ => check(e),
    }
}

/// A literal that is certainly not a string.
fn non_string_literal(e: &Expr) -> bool {
    matches!(strip(e).kind, ExprKind::Number(_) | ExprKind::Bool(_) | ExprKind::Array(_) | ExprKind::Map(_) | ExprKind::Undefined)
}

impl<'m, 'a> FeatureCx<'m, 'a> {
    fn add_param(&mut self, name: &str, span: Span, kind: PKind, ann: Option<&Annotation>, top: bool) {
        self.last = Some(name.to_string());
        let failed_before = self.any_failure;
        let before = self.out.len();
        let marks = self.later_prefix.len();
        if let Some((rule, msg, at)) = self.type_problem.take() {
            self.out.push(Finding::new(rule, at, msg));
        }
        self.add_param_inner(name, span, kind, ann, top);
        // Onshape prefixes per-parameter precondition errors with "definition.<name>: ".
        let prefix = format!("{}.{name}: ", self.def);
        let mut failed = std::mem::take(&mut self.bounds_bad);
        for f in self.out.get_mut(before..).unwrap_or_default() {
            if crate::rules::rule(f.rule).is_some_and(|r| r.hides_feature) && f.severity == Error {
                failed = true;
            }
            if crate::rules::rule(f.rule).is_some_and(|r| r.param_prefixed) && !f.message.starts_with(&prefix) {
                f.message = format!("{prefix}{}", f.message);
            }
        }
        self.last_failed = failed;
        self.any_failure |= failed;
        if failed {
            self.failed.insert(name.to_string());
        }
        for lp in self.later_prefix.get_mut(marks..).unwrap_or_default().iter_mut() {
            lp.always |= failed || failed_before;
        }
    }

    /// The "definition.<p>: " prefix of the array-parameter messages that do
    /// not always carry one. Onshape 3132 shows it when the parameter's own
    /// specification had the "MaxNumberOfPicks" problem (onshape-case 11 \[C];
    /// check 23c \[A]), when a loop over the parameter follows its
    /// specification (check 23c \[E]), or when an earlier parameter of the
    /// precondition failed (check 23c \[D]); not for a plain specification that
    /// lacks "Item name" and nothing else (check 23). The rule is inferred
    /// from these five observations.
    fn fix_array_prefixes(&mut self) {
        let mut keep = Vec::new();
        for lp in std::mem::take(&mut self.later_prefix) {
            if lp.always || self.array_has_loop.contains(&lp.param) {
                let Some(f) = self.out.get_mut(lp.index) else { continue };
                f.message = format!("{}.{}: {}", self.def, lp.param, f.message);
            } else {
                keep.push(lp);
            }
        }
        self.later_prefix = keep;
    }

    fn add_param_inner(&mut self, name: &str, span: Span, kind: PKind, ann: Option<&Annotation>, top: bool) {
        if let PKind::Enum(en, ty_span) = &kind {
            // Reported here, not at the `is T` spec, so that add_param applies
            // Onshape's "definition.<param>: " prefix to it (checks 11, 39 [B]).
            self.enum_export_check(en, *ty_span);
        }
        if kind == PKind::Array {
            // Onshape 3132 (onshape-cases 11; checks 23, 23c): an array parameter
            // needs "Item name", and "MaxNumberOfPicks" on it needs a "Driven
            // query" (uispec.html, Arrays).
            self.array_specs.insert(self.spec_span.start, name.to_string());
            let has = |k: &str| ann.is_some_and(|a| a.entries.iter().any(|e| literal_key(&e.key).as_deref() == Some(k)));
            let mut picks = false;
            if let Some(a) = ann {
                if has("MaxNumberOfPicks") && !has("Driven query") {
                    let sp =
                        a.entries.iter().find(|e| literal_key(&e.key).as_deref() == Some("MaxNumberOfPicks")).map_or(span, |e| e.key.span);
                    self.out.push(Finding::new(
                        "array-parameter-annotation",
                        sp,
                        format!("{}.{name}: Array parameter with MaxNumberOfPicks must have a driven query", self.def),
                    ));
                    picks = true;
                }
            }
            self.arrays.insert(name.to_string(), picks);
            if !has("Item name") {
                // At the start of the statement, with the prefix only in some
                // contexts (`fix_array_prefixes`).
                self.out.push(Finding::new(
                    "array-parameter-annotation",
                    self.spec_span,
                    "Array parameter requires annotation field \"Item name\"",
                ));
                let index = self.out.len().saturating_sub(1);
                self.later_prefix.push(LaterPrefix { index, param: name.to_string(), always: picks });
            }
        }
        if kind == PKind::Query {
            // Onshape 3132 (checks 20e, 23, 23b): a Query parameter needs a
            // "Filter" or the UIHint ALWAYS_HIDDEN. The hint counts as the
            // literal `UIHint.ALWAYS_HIDDEN` or as the string "ALWAYS_HIDDEN",
            // alone or in an array (the std library's form; check 23d [A]-[C],
            // [G], [I]); a constant that holds the string does not count: the
            // analysis reads the literal only (check 23d [H]).
            let has = |k: &str| ann.is_some_and(|a| a.entries.iter().any(|e| literal_key(&e.key).as_deref() == Some(k)));
            let hidden = ann.is_some_and(|a| {
                a.entries.iter().filter(|e| literal_key(&e.key).as_deref() == Some("UIHint")).any(|e| {
                    let hints: Vec<&Expr> = match &strip(&e.value).kind {
                        ExprKind::Array(items) => items.iter().collect(),
                        _ => vec![&e.value],
                    };
                    hints.iter().any(|h| match &strip(h).kind {
                        ExprKind::Member { object, name, .. }
                            if matches!(&object.kind, ExprKind::Ident(n) if n == "UIHint") && name.name == "ALWAYS_HIDDEN" =>
                        {
                            true
                        }
                        ExprKind::Str(s) => s == "ALWAYS_HIDDEN",
                        _ => false,
                    })
                })
            });
            if !has("Filter") && !hidden {
                self.skip_uihint = true;
                self.out.push(Finding::new(
                    "query-parameter-missing-filter",
                    Span::new(self.stmt_start, self.spec_span.end),
                    "Missing filter and no ALWAYS_HIDDEN UI hint",
                ));
            }
        }
        if kind == PKind::LookupTable
            && !ann.is_some_and(|a| a.entries.iter().any(|e| literal_key(&e.key).as_deref() == Some("Lookup Table")))
        {
            // Onshape 3132 (check 23).
            self.out.push(Finding::new(
                "lookup-table-missing-annotation",
                Span::new(self.stmt_start, self.spec_span.end),
                "Lookup table has no 'Lookup Table' annotation",
            ));
        }
        if kind == PKind::Array && self.array_loop_depth > 0 {
            // Onshape 3132 (check 23c [F]): named by the root of the specification (`group.inner`).
            let root = self.spec_root.clone();
            self.out.push(Finding::new(
                "array-parameter-nested",
                self.spec_span,
                format!("{root}.{name}: Cannot define an array parameter within the loop of another array parameter"),
            ));
        }
        if let Some(_prev) = self.all.insert(name.to_string(), span) {
            self.out.push(Finding::new(
                "duplicate-parameter",
                span,
                format!("parameter `{name}` is specified more than once in this feature"),
            ));
        }
        self.check_annotation(name, &kind, ann);
        if top {
            self.top.push((name.to_string(), kind));
        }
    }

    /// uispec.html (Enums): an enum parameter type "must refer to an enum that
    /// this module exports". A same-module enum must carry `export`; one
    /// supplied by the std library or a resolved import must be in the module's
    /// export closure (own `export` items plus transitive `export import`:
    /// Onshape check 11 flags `definition.endBound is BoundingType;` under a
    /// plain import of geometry.fs, which re-exports the enum from
    /// boundingtype.gen.fs through extrudeCommon.fs without exporting it).
    /// Silent when the closure is unknown (no std copy loaded, or an export
    /// import that cannot be resolved).
    fn enum_export_check(&mut self, en: &str, ty_span: Span) {
        // The enum of a namespaced import of another tab of the document is never
        // in this module's export closure: a namespaced import does not put it
        // there (check 46e).
        if let Some((ns, inner)) = en.split_once("::") {
            if self.model.ns_enum_members(ns, inner).is_some() {
                // Onshape 3132 wording (onshape-cases 39 [B]); prefixed in add_param.
                self.out.push(Finding::new(
                    "enum-parameter-not-exported",
                    ty_span,
                    format!("Enum used as parameter type must be exported (`{en}`)"),
                ));
            }
            return;
        }
        let exported = match self.model.globals.get(en).and_then(|gs| gs.iter().find(|g| g.kind == GKind::Enum)) {
            Some(g) => g.exported,
            None => match &self.model.export_closure {
                Some(closure) => closure.contains(en),
                None => return,
            },
        };
        if !exported {
            // Onshape 3132 wording (onshape-cases 39 [B]); prefixed in add_param.
            self.out.push(Finding::new(
                "enum-parameter-not-exported",
                ty_span,
                format!("Enum used as parameter type must be exported (`{en}`)"),
            ));
        }
    }

    fn check_annotation(&mut self, name: &str, kind: &PKind, ann: Option<&Annotation>) {
        let Some(a) = ann else { return };
        let keys = kind.keys();
        for e in &a.entries {
            let Some(k) = literal_key(&e.key) else { continue };
            if let Some(keys) = keys {
                if !keys.contains(&k.as_str()) {
                    let extra = if k == "Default" && matches!(kind, PKind::Quantity(_)) {
                        " (quantity defaults come from the bound spec)"
                    } else {
                        ""
                    };
                    self.out.push(Finding::new(
                        "unknown-parameter-annotation-key",
                        e.key.span,
                        format!("\"{k}\" is not documented for {} parameter `{name}`{extra}", kind.label()),
                    ));
                }
            }
            let v = &e.value;
            match k.as_str() {
                // Onshape 3132 accepts a non-string "Name" silently (onshape-cases 41 [A]): info.
                "Name" | "Description" | "Item name" | "Item label template" | "Driven query" | "Group Name" if non_string_literal(v) => {
                    self.out.push(
                        Finding::new("annotation-value-type", v.span, format!("\"{k}\" should be a string (Onshape shows no marker)"))
                            .with_severity(fs_syntax::Severity::Info),
                    )
                }
                // Onshape 3132 shows the filter problem alone (check 23d [E], [K])
                // and marks the hint on the specification line, the annotation
                // in front excluded (check 23d [J], [K]).
                "UIHint" if !self.skip_uihint => uihint_form(v, self.model, self.spec_span, self.out),
                "MaxNumberOfPicks" => {
                    if !matches!(v.kind, ExprKind::Number(n) if n.fract() == 0.0 && n.is_finite()) {
                        self.out.push(Finding::new(
                            "max-picks-not-integer-literal",
                            v.span,
                            "\"MaxNumberOfPicks\" must be an integer literal",
                        ));
                    }
                }
                "Filter" if *kind == PKind::Query => self.query_filter(v),
                "Default" => self.default_value(name, kind, v),
                "Lookup Table" => self.lookup_table(v),
                "MaxLength" | "MinLength" if !matches!(v.kind, ExprKind::Number(n) if n.fract() == 0.0) => {
                    self.out.push(Finding::new("annotation-value-type", v.span, format!("\"{k}\" must be an integer")));
                }
                _ => {}
            }
        }
    }

    fn default_value(&mut self, name: &str, kind: &PKind, v: &Expr) {
        let bad = |s: &mut Self, msg: String| s.out.push(Finding::new("parameter-default-type", v.span, msg));
        match kind {
            // Onshape 3132 (onshape-cases 39 [A]): "definition.flag: Boolean parameter has
            // non-boolean default"; hides the feature.
            PKind::Boolean if !matches!(v.kind, ExprKind::Bool(_)) => self.out.push(
                Finding::new("parameter-default-type", v.span, "Boolean parameter has non-boolean default")
                    .with_severity(fs_syntax::Severity::Error),
            ),
            // Onshape 3132 shows no marker for a number default on a string (39 [E]).
            PKind::Str if !matches!(v.kind, ExprKind::Str(_)) => {
                bad(self, format!("\"Default\" of string parameter `{name}` must be a string"))
            }
            PKind::Anything if !matches!(v.kind, ExprKind::Str(_)) => {
                bad(self, format!("\"Default\" of isAnything parameter `{name}` must be a string containing a parameter expression"))
            }
            PKind::Enum(en, _) => {
                let members = self.model.enum_members(en);
                match (&v.kind, members) {
                    (ExprKind::Str(s), Some(m)) if !m.contains(s) => {
                        bad(self, format!("\"Default\" \"{s}\" is not a member of enum `{en}`"))
                    }
                    (ExprKind::Member { object, name: mem, .. }, Some(m)) => {
                        if let ExprKind::Ident(obj) = &object.kind {
                            if obj != en {
                                bad(self, format!("\"Default\" is a `{obj}` value but parameter `{name}` is enum `{en}`"));
                            } else if !m.contains(&mem.name) {
                                bad(self, format!("\"Default\" `{}` is not a member of enum `{en}`", mem.name));
                            }
                        }
                    }
                    (ExprKind::Str(_) | ExprKind::Member { .. }, _) => {}
                    _ => bad(self, format!("\"Default\" of enum parameter `{name}` must name a member of `{en}`")),
                }
            }
            _ => {}
        }
    }

    fn query_filter(&mut self, e: &Expr) {
        // Onshape 3132 (check 20h; onshape-cases 38 [D]). A filter combines values of the
        // enums of QUERY_FILTER_ENUMS with &&, || and !. Any other operand is reported at
        // itself -- "Unhandled enum type X" for a value of another enum, a module's own
        // included, or of a name that is not known; "Invalid filter expression <kind>" for a
        // literal or a variable -- and gets "Failed operand conversion." when it is part of a
        // compound filter; the whole filter gets "Invalid filter". A member that does not
        // exist is `unknown-enum-member`; for EntityType and BodyType, which also take their
        // members as strings, and for QueryFilterCompound it fails the filter too, with its
        // own message ([G1] [G2] [G5]); for the other enums seen it does not ([G3] [G4] [G6] [G7]).
        #[derive(Clone, Copy, PartialEq)]
        enum Bad<'e> {
            Enum(&'e str),
            Member(&'e str, &'e str, bool),
            Literal(&'static str),
            Other,
        }
        fn walk<'e>(e: &'e Expr, m: &ModuleModel, nested: bool, bad: &mut Vec<(Span, Bad<'e>, bool)>) {
            match &e.kind {
                ExprKind::Paren(i) => walk(i, m, nested, bad),
                ExprKind::Unary { op: UnaryOp::Not, expr } => walk(expr, m, true, bad),
                ExprKind::Binary { op: BinaryOp::And | BinaryOp::Or, lhs, rhs } => {
                    walk(lhs, m, true, bad);
                    walk(rhs, m, true, bad);
                }
                ExprKind::Member { object, name, .. } if matches!(&object.kind, ExprKind::Ident(n) if QUERY_FILTER_ENUMS.contains(&n.as_str())) => {
                    if let ExprKind::Ident(obj) = &object.kind {
                        let known = m.enum_members(obj).is_some_and(|ms| ms.contains(&name.name));
                        let as_string = matches!(obj.as_str(), "EntityType" | "BodyType");
                        if !known && (as_string || obj == "QueryFilterCompound") {
                            bad.push((e.span, Bad::Member(obj.as_str(), name.name.as_str(), as_string), nested));
                        }
                    }
                }
                ExprKind::Member { object, .. } => match &object.kind {
                    ExprKind::Ident(n) => bad.push((e.span, Bad::Enum(n.as_str()), nested)),
                    _ => bad.push((e.span, Bad::Other, nested)),
                },
                ExprKind::Str(_) => bad.push((e.span, Bad::Literal("string"), nested)),
                ExprKind::Number(_) => bad.push((e.span, Bad::Literal("number"), nested)),
                ExprKind::Array(_) => bad.push((e.span, Bad::Literal("array literal"), nested)),
                ExprKind::Bool(b) => bad.push((e.span, Bad::Literal(if *b { "true" } else { "false" }), nested)),
                // A filter has to be written out: a constant holding one is not accepted ([N]).
                ExprKind::Ident(_) => bad.push((e.span, Bad::Literal("variable reference"), nested)),
                _ => bad.push((e.span, Bad::Other, nested)),
            }
        }
        let mut bad = Vec::new();
        walk(e, self.model, false, &mut bad);
        let any = !bad.is_empty();
        for (span, what, nested) in bad {
            let msg = match what {
                // Reported at the operand, like the other operands of a compound filter ([M] [O]).
                Bad::Enum(n) => format!("Unhandled enum type {n}"),
                Bad::Member(obj, member, as_string) => {
                    if as_string {
                        format!("Invalid string ({member}) for {obj} enum found")
                    } else {
                        format!("Unhandled enum value {obj}.{member}")
                    }
                }
                Bad::Literal(kind) => format!("Invalid filter expression {kind}"),
                Bad::Other => String::new(),
            };
            if !msg.is_empty() {
                self.out.push(Finding::new("query-filter-form", span, msg));
            }
            if nested {
                self.out.push(Finding::new("query-filter-form", span, "Failed operand conversion."));
            }
        }
        if any {
            self.out.push(Finding::new("query-filter-form", e.span, "Invalid filter"));
        }
    }

    fn lookup_table(&mut self, e: &Expr) {
        // Onshape 3132 (onshape-cases 41 [B]; checks 02c [C3], 23b): the table
        // must be named by a constant; a node without "name"/"displayName" or
        // without "entries" fails the precondition analysis, at the node's own
        // map. Unknown keys are ignored (check 23b [F4]).
        let node = match &e.kind {
            ExprKind::Ident(n) => self.model.effective_global(n).and_then(|g| g.init),
            _ => {
                self.out.push(Finding::new("lookup-table-not-identifier", e.span, "Lookup table expression is not an identifier"));
                return;
            }
        };
        if let Some(node) = node {
            self.lookup_node(strip(node), 0);
        }
    }

    /// The table node `e` names, when `e` is a constant of this module.
    fn table_node(&self, e: &Expr) -> Option<&'a Expr> {
        match &e.kind {
            ExprKind::Map(_) => None,
            ExprKind::Ident(n) => self.model.effective_global(n).and_then(|g| g.init).map(strip),
            _ => None,
        }
    }

    fn lookup_node(&mut self, e: &Expr, depth: u32) {
        let ExprKind::Map(entries) = &e.kind else { return };
        if depth > 32 {
            return;
        }
        let keys: HashMap<String, &MapEntry> = entries.iter().filter_map(|en| literal_key(&en.key).map(|k| (k, en))).collect();
        let metadata = keys.contains_key("name") && keys.contains_key("displayName");
        if !metadata {
            self.out.push(Finding::new("lookup-table-form", e.span, "Lookup table missing metadata"));
        }
        let Some(en) = keys.get("entries") else {
            // A node with neither metadata nor entries is not a table (not observed: unreported).
            if keys.contains_key("name") || keys.contains_key("displayName") {
                self.out.push(Finding::new("lookup-table-form", e.span, "Lookup table missing entries entry"));
            }
            return;
        };
        if let ExprKind::Map(children) = &en.value.kind {
            for c in children {
                if let Some(node) = self.table_node(&c.value) {
                    let is_node = match &node.kind {
                        ExprKind::Map(inner) => {
                            inner.iter().any(|x| matches!(literal_key(&x.key).as_deref(), Some("entries" | "name" | "displayName")))
                        }
                        _ => false,
                    };
                    if is_node {
                        self.lookup_node(node, depth.saturating_add(1));
                    }
                }
            }
        }
    }

    /// Visibility condition: refs to already-specified boolean/enum params,
    /// compared with ==/!= to fixed values, combined with && || !.
    fn condition(&mut self, e: &Expr, roots: &[String]) {
        let mut form_ok = true;
        self.cond_walk(e, roots, &mut form_ok);
        if !form_ok {
            self.out.push(Finding::new(
                "precondition-condition-form",
                e.span,
                "visibility conditions may only compare boolean/enum parameters with == / != to fixed values and combine them with &&, ||, !",
            ));
        }
    }

    /// A parameter reference in a visibility condition: is the parameter
    /// defined there (specified before, and its specification did not fail)?
    fn cond_ref(&mut self, e: &Expr, roots: &[String], form_ok: &mut bool) -> CondRef {
        // `definition["mo" ~ "de"]`: a parameter reference by a computed key.
        // Onshape 3132 accepts it as a visibility condition (check 12); the
        // parameter it names is not known statically, so it is not checked.
        if let ExprKind::Index { object, .. } = &e.kind {
            if matches!(&object.kind, ExprKind::Ident(r) if roots.contains(r)) {
                return CondRef::Defined;
            }
        }
        let Some((root, name, _)) = param_ref(e, roots) else { return CondRef::NotAParam };
        if roots.first().map(String::as_str) == Some(root) {
            let known = self.top.iter().find(|(n, _)| n == name);
            let undefined = match known {
                Some(_) => self.failed.contains(name),
                None => !self.opaque,
            };
            if undefined {
                return CondRef::Undefined;
            }
            if let Some((_, k)) = known {
                match k {
                    // A parameter typed with a type we cannot resolve (an enum from an
                    // unresolved import or an old std) is not known to be a non-enum.
                    PKind::Other(t) if !matches!(self.model.type_known(t), TypeStatus::Known) || self.model.is_enum(t) => {}
                    PKind::Boolean | PKind::Enum(..) => {}
                    _ => *form_ok = false,
                }
            }
        }
        CondRef::Defined
    }

    /// "Condition must refer to existing parameter." for a parameter that is
    /// not defined where the condition refers to it (Onshape 3132, at the start
    /// of the reference; onshape-case 39 \[D]; check 02e \[A]-\[C], \[F], \[I]).
    fn undefined_condition(&mut self, at: Span, root: &str, name: &str) {
        // A parameter that is not specified at all (`root` is not one of the
        // names specified): the message names where it should have been.
        let specified = self.all.contains_key(name);
        let why =
            if specified { "is specified before this point, but that specification failed" } else { "is not specified before this point" };
        self.out.push(Finding::new(
            "condition-references-unspecified-parameter",
            at,
            format!("{}Condition must refer to existing parameter. (`{root}.{name}` {why})", self.failure_prefix()),
        ));
    }

    /// The compared-to operand of a comparison as Onshape 3132 judges it. A
    /// value that does not resolve (an unknown name) gets "Operand that is
    /// compared to must be precomputable." beside its unknown-name error (check
    /// 02e \[M], \[N]). An invalid enum member access gets its own message only
    /// (check 11: `definition.endBound != BoundingType.SYMMETRIC` after a failed
    /// specification): then the compared parameter is not judged either.
    fn compared_to(&self, rhs: &Expr) -> ComparedTo {
        let unknown =
            |n: &str| !self.model.name_visible_globally(n) && !self.model.unseen_source() && !self.model.std_name_missed_by_copy(n);
        match &strip(rhs).kind {
            ExprKind::Ident(n) if unknown(n) => ComparedTo::UnknownName,
            ExprKind::Member { object, name, .. } => match &strip(object).kind {
                ExprKind::Ident(o) if unknown(o) => ComparedTo::UnknownName,
                // A member the file's version still has is valid there (check 20g, header 1521).
                // `BoundingType.SYMMETRIC`: valid again below version 1540.
                ExprKind::Ident(o)
                    if self.model.enum_members(o).is_some_and(|m| !m.contains(&name.name))
                        && !self.model.std_name_existed(&format!("{o}.{}", name.name)) =>
                {
                    ComparedTo::InvalidMember
                }
                _ => ComparedTo::Ok,
            },
            _ => ComparedTo::Ok,
        }
    }

    fn cond_walk(&mut self, e: &Expr, roots: &[String], form_ok: &mut bool) {
        match &e.kind {
            ExprKind::Paren(i) => self.cond_walk(i, roots, form_ok),
            ExprKind::Unary { op: UnaryOp::Not, expr } => self.cond_walk(expr, roots, form_ok),
            ExprKind::Binary { op: BinaryOp::And | BinaryOp::Or, lhs, rhs } => {
                self.cond_walk(lhs, roots, form_ok);
                self.cond_walk(rhs, roots, form_ok);
            }
            ExprKind::Binary { op: BinaryOp::Eq | BinaryOp::Ne, lhs, rhs }
                if matches!(strip(lhs).kind, ExprKind::Undefined) || matches!(strip(rhs).kind, ExprKind::Undefined) =>
            {
                // `definition.x != undefined`: a presence test (common in the std
                // library for parameters added in later versions). Not a documented
                // condition form; Onshape 3132 accepts it silently (onshape-cases 06 [C]),
                // and it does not require `x` to be specified earlier.
            }
            // `definition.x->pred()` is the call `pred(definition.x)` (syntax.html: "x->f(y, z) is equivalent to f(x, y, z)").
            ExprKind::Pipe { .. } => self.cond_walk(&e.desugar_pipe(), roots, form_ok),
            ExprKind::Call { callee, args } => {
                // Onshape 3132: "No matching predicate declaration for X" for an
                // unknown callee (onshape-case 06 [B]; check 02c [C6]) and for a known
                // non-predicate (onshape-case 41 [C]), and "Invalid predicate in if
                // statement condition." for a predicate called with an argument
                // count no overload takes (check 02c [C8]); the feature fails
                // precondition analysis. Other predicate calls are accepted.
                let prefix = self.failure_prefix();
                if let ExprKind::Ident(f) = &callee.kind {
                    if !self.model.name_visible_globally(f) && (self.model.unseen_source() || self.model.std_name_missed_by_copy(f)) {
                        // Onshape resolves it (a std predicate whose source is
                        // not here, a declaration of an unresolved import): what
                        // it specifies is not known.
                        self.opaque = true;
                        return;
                    }
                    let unknown = !self.model.name_visible_globally(f);
                    if unknown || self.known_non_predicate(f) {
                        self.out.push(Finding::new(
                            "precondition-no-matching-predicate",
                            callee.span,
                            format!("{prefix}No matching predicate declaration for {f}"),
                        ));
                    } else if self.is_predicate(f) && !self.predicate_arity_ok(f, args.len()) {
                        self.out.push(
                            Finding::new(
                                "precondition-condition-form",
                                callee.span,
                                format!("{prefix}Invalid predicate in if statement condition."),
                            )
                            .with_severity(Error),
                        );
                    } else if !self.is_predicate(f) {
                        *form_ok = false;
                    }
                } else {
                    *form_ok = false;
                }
            }
            ExprKind::Binary { op: BinaryOp::Eq | BinaryOp::Ne, lhs, rhs } => {
                let fixed = |x: &Expr| {
                    matches!(strip(x).kind, ExprKind::Member { .. } | ExprKind::Bool(_) | ExprKind::Str(_) | ExprKind::Number(_))
                };
                let l = self.cond_ref(strip(lhs), roots, form_ok);
                let r = self.cond_ref(strip(rhs), roots, form_ok);
                // Onshape 3132 judges the compared-to operand (the second) first
                // (check 02e [L], [M]): "Operand that is compared to must be
                // precomputable." at it. Only when that is fine is the compared
                // parameter (the first) judged: "Only previously defined
                // parameters allowed in comparisons." at the comparison (check
                // 02e [D], [H], [K]).
                let prefix = self.failure_prefix();
                let compared_to = match r {
                    CondRef::Undefined => ComparedTo::UnknownName,
                    CondRef::NotAParam => self.compared_to(rhs),
                    CondRef::Defined => ComparedTo::Ok,
                };
                if compared_to == ComparedTo::UnknownName {
                    self.out.push(Finding::new(
                        "condition-references-unspecified-parameter",
                        strip(rhs).span,
                        format!("{prefix}Operand that is compared to must be precomputable."),
                    ));
                }
                if compared_to == ComparedTo::Ok && matches!(l, CondRef::Undefined) {
                    self.out.push(Finding::new(
                        "condition-references-unspecified-parameter",
                        e.span,
                        format!("{prefix}Only previously defined parameters allowed in comparisons."),
                    ));
                }
                let (l, r) = (l != CondRef::NotAParam, r != CondRef::NotAParam);
                if !l && !r {
                    // Onshape 3132 (check 02c [C7] [C9]): a comparison that names
                    // no parameter in either operand.
                    let prefix = self.failure_prefix();
                    self.out.push(
                        Finding::new(
                            "precondition-condition-form",
                            e.span,
                            format!("{prefix}Could not identify parameter id in either operand of comparison in if."),
                        )
                        .with_severity(Error),
                    );
                } else if !((l && fixed(rhs)) || (r && fixed(lhs))) {
                    *form_ok = false;
                }
            }
            _ => match self.cond_ref(e, roots, form_ok) {
                CondRef::NotAParam => *form_ok = false,
                CondRef::Undefined => {
                    // Onshape 3132 marks the start of the reference (`if (definition.x)`: at `definition.x`).
                    let Some((root, name, _)) = param_ref(e, roots) else { return };
                    let at = strip(e).span;
                    self.undefined_condition(at, root, name);
                }
                CondRef::Defined => {}
            },
        }
    }

    fn block(&mut self, b: &Block, roots: &[String], top: bool) {
        let stmts: Vec<&Stmt> = b.stmts.iter().collect();
        for (i, s) in stmts.iter().enumerate() {
            self.loop_position(s, i.checked_sub(1).and_then(|k| stmts.get(k)).copied(), roots);
            self.stmt(s, roots, top);
            self.spec_position(s, stmts.get(i.saturating_add(1)).copied(), roots);
        }
    }

    /// After an array-parameter spec statement: Onshape 3132 needs the loop
    /// over the parameter right after it, "Array parameter must be followed by
    /// a for loop over its items" (check 23; check 23b [E2] [E3]).
    fn spec_position(&mut self, s: &Stmt, next: Option<&Stmt>, roots: &[String]) {
        let Some(name) = self.array_specs.get(&spec_start(s)) else { return };
        let name = name.clone();
        let loops_over_it = next
            .is_some_and(|n| matches!(&n.kind, StmtKind::ForIn { iter, .. } if param_ref(iter, roots).is_some_and(|(_, p, _)| p == name)));
        if loops_over_it {
            self.array_has_loop.insert(name);
        } else {
            // At the expression, an annotation in front excluded (check 23: 43:9).
            self.out.push(Finding::new(
                "array-parameter-without-loop",
                Span::new(spec_start(s), s.span.end),
                "Array parameter must be followed by a for loop over its items",
            ));
        }
    }

    /// Before a for-in statement: a loop over an array parameter is "defined"
    /// only right after that parameter's own specification; after the
    /// "MaxNumberOfPicks" problem the parameter is never defined (Onshape 3132,
    /// checks 23b [E3], 23c \[A] \[E] \[F]).
    fn loop_position(&mut self, s: &Stmt, prev: Option<&Stmt>, roots: &[String]) {
        let StmtKind::ForIn { iter, .. } = &s.kind else { return };
        let Some((_, name, _)) = param_ref(iter, roots) else { return };
        let name = name.to_string();
        // At the start of the iterated expression (check 23b [E3]: 136:26).
        let iter_span = iter.span;
        let Some(&picks) = self.arrays.get(&name) else { return };
        let own = prev.is_some_and(|p| self.array_specs.get(&spec_start(p)) == Some(&name));
        if !(own && !picks) {
            let prefix = if own { format!("{}.{name}: ", self.def) } else { String::new() };
            self.out.push(Finding::new("array-parameter-loop", iter_span, format!("{prefix}Array parameter not defined before loop")));
        }
    }

    /// "definition.<p>: " when the last parameter specification failed:
    /// Onshape 3132 prefixes the messages of what follows it with that
    /// parameter (checks 02b, 02c).
    fn failure_prefix(&self) -> String {
        if self.last_failed {
            self.last.as_ref().map(|l| format!("{}.{l}: ", self.def)).unwrap_or_default()
        } else {
            String::new()
        }
    }

    /// Does a predicate overload of `f` take `n` arguments (local, documented or declared in the std copy)?
    fn predicate_arity_ok(&self, f: &str, n: usize) -> bool {
        self.model.local_overloads(f).iter().filter(|g| g.kind == GKind::Predicate).any(|g| g.params.len() == n)
            || self.model.std_overloads(f).iter().any(|s| s.params.as_ref().is_some_and(|p| p.len() == n))
            || self.model.std_source_overloads(f).iter().any(|s| s.kind == GKind::Predicate && s.params.len() == n)
    }

    fn stmt(&mut self, s: &Stmt, roots: &[String], top: bool) {
        let ann = s.annotation.as_ref();
        match &s.kind {
            // Onshape 3132 (check 02): yellow "Unexpected statement type (variable
            // declaration)" / "(assignment)", and the feature fails precondition
            // analysis and is not offered.
            StmtKind::Var(_) | StmtKind::Const(_) => self.unexpected_statement(s.span, "variable declaration"),
            StmtKind::Expr(Expr { kind: ExprKind::Assign { .. }, .. }) => self.unexpected_statement(s.span, "assignment"),
            StmtKind::Expr(e) => {
                self.stmt_start = s.span.start;
                self.spec(e, ann, roots, top);
            }
            // Onshape 3132 (check 02b): every other statement is refused by kind.
            StmtKind::Try { .. } => self.unexpected_statement(s.span, "try"),
            StmtKind::While { .. } => self.unexpected_statement(s.span, "loop"),
            StmtKind::Throw(_) => self.unexpected_statement(s.span, "throw"),
            StmtKind::For { .. } => self.unexpected_statement(s.span, "loop"),
            StmtKind::If { cond, then, else_ } => {
                self.condition(cond, roots);
                self.stmt(then, roots, top);
                if let Some(e) = else_ {
                    self.stmt(e, roots, top);
                }
            }
            StmtKind::Block(b) => {
                if let Some(a) = ann {
                    for e in &a.entries {
                        if let Some(k) = literal_key(&e.key) {
                            if !GROUP_KEYS.contains(&k.as_str()) {
                                self.out.push(Finding::new(
                                    "unknown-parameter-annotation-key",
                                    e.key.span,
                                    format!("\"{k}\" is not a documented parameter-group key"),
                                ));
                            }
                            if k == "Driving Parameter" {
                                if let ExprKind::Str(p) = &e.value.kind {
                                    if !matches!(self.top.iter().find(|(n, _)| n == p), Some((_, PKind::Boolean))) && !self.opaque {
                                        self.out.push(Finding::new(
                                            "condition-references-unspecified-parameter",
                                            e.value.span,
                                            format!("\"Driving Parameter\" `{p}` is not a boolean parameter specified before this group"),
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
                self.block(b, roots, top)
            }
            StmtKind::ForIn { value, iter, body, .. } => {
                if let Some((root, name, _)) = param_ref(iter, roots) {
                    if self.array_loop_depth > 0 && self.arrays.contains_key(name) {
                        // Onshape 3132 (check 23c [F]), named by the root of the loop (`group.inner`).
                        self.out.push(Finding::new(
                            "array-parameter-nested",
                            s.span,
                            format!("{root}.{name}: Cannot define an array parameter loop inside the loop of another array parameter."),
                        ));
                    }
                    if self.arrays.contains_key(name) || self.opaque {
                        self.array_loop_depth = self.array_loop_depth.saturating_add(1);
                        let inner = roots.first().cloned().map(|r| vec![r, value.name.clone()]).unwrap_or_default();
                        self.stmt_inner(body, &inner);
                        self.array_loop_depth = self.array_loop_depth.saturating_sub(1);
                    } else {
                        // Not a loop over an array parameter (the place of the
                        // loop relative to its array is judged in `loop_position`).
                        self.unexpected_statement(s.span, "loop");
                    }
                } else {
                    self.unexpected_statement(s.span, "loop");
                }
            }
            StmtKind::Empty => {}
            _ => self.unexpected_statement(s.span, "return"),
        }
    }

    fn unexpected_statement(&mut self, span: Span, what: &str) {
        self.out.push(Finding::new("precondition-unexpected-statement", span, format!("Unexpected statement type ({what})")));
    }

    /// Body of an array-parameter loop: specs on the item variable are inner params.
    fn stmt_inner(&mut self, s: &Stmt, roots: &[String]) {
        match &s.kind {
            StmtKind::Block(b) => {
                for st in &b.stmts {
                    self.stmt_inner(st, roots);
                }
            }
            StmtKind::Expr(e) => self.spec(e, s.annotation.as_ref(), roots.get(1..).unwrap_or_default(), false),
            StmtKind::If { cond, then, else_ } => {
                self.condition(cond, roots);
                self.stmt_inner(then, roots);
                if let Some(e) = else_ {
                    self.stmt_inner(e, roots);
                }
            }
            _ => self.stmt(s, roots, false),
        }
    }

    fn spec(&mut self, e: &Expr, ann: Option<&Annotation>, roots: &[String], top: bool) {
        if let ExprKind::Pipe { .. } = &e.kind {
            // `definition.x->isLength(B);` is `isLength(definition.x, B);`
            // (syntax.html, Function call expressions: "x->f(y, z) is equivalent to f(x, y, z)").
            let d = e.desugar_pipe();
            if !matches!(d.kind, ExprKind::Pipe { .. }) {
                return self.spec(&d, ann, roots, top);
            }
        }
        match &e.kind {
            ExprKind::Is { expr, .. } if dynamic_param(expr, roots) => {
                // `profile[uOrV ~ CONDITION] is T` (bsurf.fs): a parameter whose name
                // is computed; its identity is unknown statically.
                self.opaque = true;
                return;
            }
            ExprKind::Is { expr, ty } => {
                if let Some((root, name, span)) = param_ref(expr, roots) {
                    self.spec_span = e.span;
                    self.spec_root = root.to_string();
                    // Onshape 3132 refuses a type that is not a parameter kind
                    // (checks 19, 23, 23b, 02c [C8]): "Unrecognized type" for a
                    // standard type other than boolean/string/array and for an
                    // unknown name, "Cannot create parameter for non-enum user
                    // type T" for a declared type that is not an enum.
                    self.type_problem = match ty.name.as_str() {
                        t if matches!(t, "boolean" | "string" | "Query" | "LookupTablePath" | "array")
                            || REFERENCE_PARAMETER_TYPES.contains(&t) =>
                        {
                            None
                        }
                        t if self.model.is_enum(t) => None,
                        t if is_standard_type(t) => Some(("parameter-unrecognized-type", "Unrecognized type".to_string(), ty.span)),
                        t => match self.model.type_known(t) {
                            TypeStatus::Known => {
                                Some(("parameter-non-enum-type", format!("Cannot create parameter for non-enum user type {t}"), ty.span))
                            }
                            // An unresolved import may declare it.
                            TypeStatus::Opaque => None,
                            // A std name that a later version removes exists at
                            // the file's version (check 20g, header 1521).
                            TypeStatus::Unknown if self.model.std_name_existed(t) => None,
                            // The std library without its source declares types
                            // the documentation index does not list.
                            TypeStatus::Unknown if self.model.std_index_only() => None,
                            _ => Some(("parameter-unrecognized-type", "Unrecognized type".to_string(), ty.span)),
                        },
                    };
                    let kind = type_kind(ty.name.as_str(), ty.span, self.model);
                    self.add_param(name, span, kind, ann, top);
                    return;
                }
            }
            ExprKind::Call { callee, args } => {
                if let ExprKind::Ident(f) = &callee.kind {
                    // Onshape 3132: "No matching predicate declaration for println"
                    // for a known non-predicate (onshape-case 41 [C]; checks 02b,
                    // 02c) and for an unknown callee, beside the resolver's
                    // "Function f with N argument(s) not found" (checks 02b, 02c
                    // [C6], 24b [B]). The parameter prefix appears only after a
                    // parameter specification that failed (check 02c).
                    let prefix = self.failure_prefix();
                    if !self.model.name_visible_globally(f) && (self.model.unseen_source() || self.model.std_name_missed_by_copy(f)) {
                        // Onshape resolves it (a std predicate whose source is
                        // not here, a declaration of an unresolved import); it
                        // may specify parameters, as std's
                        // `extrudeBoundParametersPredicate(definition)` does.
                        self.opaque = true;
                        return;
                    }
                    if self.known_non_predicate(f) || !self.model.name_visible_globally(f) {
                        self.out.push(Finding::new(
                            "precondition-no-matching-predicate",
                            callee.span,
                            format!("{prefix}No matching predicate declaration for {f}"),
                        ));
                        return;
                    }
                    if let Some((_, name, span)) = args.first().and_then(|a| param_ref(a, roots)) {
                        // What the predicate declares is read once, for the
                        // precondition facts and here (`facts_ir::applied`).
                        let all: Vec<&Expr> = args.iter().collect();
                        match facts_ir::applied(self.model, f.as_str(), &all) {
                            Some(Applied::Quantity { kind, .. }) => {
                                // The bounds pass analyses the bounds with Onshape's
                                // messages; an argument that is not a spec map fails
                                // that analysis (checks 16b, 02c [C5]).
                                self.bounds_bad = args.get(1).is_some_and(|b| !crate::bounds::is_spec_map(self.model, b, kind));
                                if args.len() < 2 {
                                    // Onshape 3132 wording (onshape-cases 37 [C]).
                                    self.out.push(Finding::new(
                                        "quantity-missing-bounds",
                                        e.span,
                                        format!(
                                            "Expected two arguments to function, the parameter id and the bounds (`{}` parameter `{name}` needs a `{}`)",
                                            kind.predicate, kind.ty
                                        ),
                                    ));
                                }
                                self.add_param(name, span, PKind::Quantity(kind.predicate.to_string()), ann, top);
                                return;
                            }
                            // `isAnything`, and any other predicate applied to a
                            // parameter (e.g. std's `is3dLengthVector(definition.corner)`):
                            // a validity check that declares the parameter.
                            Some(applied) => {
                                if let Some(kind) = parameter_kind(&applied.spec(), self.model) {
                                    self.add_param(name, span, kind, ann, top);
                                    return;
                                }
                            }
                            None => {}
                        }
                    }
                    if args.first().is_some_and(|a| dynamic_param(a, roots)) {
                        self.opaque = true;
                        return;
                    }
                    // Factored-out predicate taking `definition`.
                    if let Some(pos) = args.iter().position(|a| matches!(&a.kind, ExprKind::Ident(n) if roots.contains(n))) {
                        match facts_ir::module_predicate(self.model, f) {
                            Some(p) if self.visiting.insert(f.clone()) => {
                                if let Some(param) = p.params.get(pos) {
                                    let inner_roots = vec![param.name.name.clone()];
                                    // Specs inside the predicate apply to this feature's definition.
                                    self.block_as(&p.body, &inner_roots);
                                }
                                self.visiting.remove(f);
                            }
                            // A std predicate (e.g. one documented as adding parameters) or an
                            // imported one: its parameters are unknown to us.
                            _ => self.opaque = true,
                        }
                        return;
                    }
                }
            }
            _ => {}
        }
        // Onshape 3132 (check 02b): an expression that is not a parameter
        // specification is refused by its kind, "Unexpected expression type
        // (string)". A call that is not a specification is left to the call
        // rules (not observed in Onshape: info).
        let kind = match &e.kind {
            ExprKind::Str(_) => "string",
            ExprKind::Number(_) => "number",
            ExprKind::Bool(_) => "boolean",
            ExprKind::Array(_) => "array",
            ExprKind::Map(_) => "map",
            ExprKind::Function(_) | ExprKind::Lambda { .. } => "function",
            // Parameters are boxes in the precondition analysis.
            ExprKind::Ident(_) | ExprKind::Member { .. } | ExprKind::Index { .. } | ExprKind::Deref(_) | ExprKind::SafeDeref(_) => {
                "box reference"
            }
            ExprKind::Call { .. } => {
                self.out.push(
                    Finding::new(
                        "precondition-unrecognized-statement",
                        e.span,
                        "call is not a parameter specification [not observed in Onshape]",
                    )
                    .with_severity(Info),
                );
                return;
            }
            _ => "expression",
        };
        self.out.push(Finding::new("precondition-unrecognized-statement", e.span, format!("Unexpected expression type ({kind})")));
    }

    fn is_predicate(&self, f: &str) -> bool {
        facts_ir::is_predicate(self.model, f)
    }

    /// `f` is known (local or std) and has no predicate overload.
    fn known_non_predicate(&self, f: &str) -> bool {
        if self.is_predicate(f) {
            return false;
        }
        !self.model.local_overloads(f).is_empty() || !self.model.std_kinds(f).is_empty()
    }

    /// Walk a factored-out predicate body whose parameter stands for `definition`.
    fn block_as(&mut self, b: &Block, roots: &[String]) {
        for s in &b.stmts {
            self.stmt(s, roots, true);
        }
    }
}

fn collect_def_refs_block(b: &Block, def: &str, assigned: &mut HashSet<String>, reads: &mut Vec<(String, Span)>) {
    struct V<'x> {
        def: &'x str,
        assigned: &'x mut HashSet<String>,
        reads: &'x mut Vec<(String, Span)>,
    }
    impl fs_syntax::visit::Visitor<'_> for V<'_> {
        fn visit_expr(&mut self, e: &Expr) {
            match &e.kind {
                ExprKind::Assign { target, value, .. } => {
                    if let ExprKind::Member { object, name, .. } = &target.kind {
                        if matches!(&object.kind, ExprKind::Ident(n) if n == self.def) {
                            self.assigned.insert(name.name.clone());
                            self.visit_expr(value);
                            return;
                        }
                    }
                    fs_syntax::visit::walk_expr(self, e)
                }
                ExprKind::Member { object, name, .. } => {
                    if matches!(&object.kind, ExprKind::Ident(n) if n == self.def) {
                        self.reads.push((name.name.clone(), name.span));
                    } else {
                        fs_syntax::visit::walk_expr(self, e)
                    }
                }
                _ => fs_syntax::visit::walk_expr(self, e),
            }
        }
    }
    let mut v = V { def, assigned, reads };
    fs_syntax::visit::Visitor::visit_block(&mut v, b);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A dialog feature whose precondition states every form a parameter
    /// specification takes, each under an annotation with an undocumented key.
    const KINDS: &str = r#"FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");
const B = { (meter) : [0, 1, 10] };
export enum Wave { SMALL, BIG }
predicate depthOf(definition is map)
{
    annotation { "Bogus" : 1 }
    isLength(definition.depth, B);
}
annotation { "Feature Type Name" : "F" }
export const f = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Bogus" : 1 }
        definition.a is boolean;
        depthOf(definition);
        annotation { "Bogus" : 1 }
        definition.b is string;
        annotation { "Bogus" : 1, "Name" : "C", "Filter" : EntityType.FACE }
        definition.c is Query;
        annotation { "Bogus" : 1, "Name" : "D", "Item name" : "D" }
        definition.d is array;
        for (var di in definition.d) { }
        annotation { "Bogus" : 1 }
        definition.h is Wave;
        annotation { "Bogus" : 1 }
        isLength(definition.l, B);
        annotation { "Bogus" : 1 }
        isAngle(definition.n, { (degree) : [0, 1, 360] });
        annotation { "Bogus" : 1 }
        isInteger(definition.i, { (unitless) : [0, 1, 10] });
        annotation { "Bogus" : 1 }
        isReal(definition.r, { (unitless) : [0, 1, 10] });
        annotation { "Bogus" : 1 }
        isAnything(definition.any);
        annotation { "Bogus" : 1 }
        is3dLengthVector(definition.origin);
        annotation { "Bogus" : 1, "Name" : "P", "Item name" : "Profile" }
        definition.profiles is array;
        for (var profile in definition.profiles)
        {
            annotation { "Bogus" : 1 }
            isLength(profile.width, B);
            annotation { "Bogus" : 1 }
            profile.isSquare is boolean;
        }
    }
    { });
"#;

    /// The kind the pass gives each parameter: its label, as the pass names it
    /// for an undocumented annotation key, and the parameter's name.
    fn labels(src: &str) -> Vec<(String, String)> {
        let module = fs_syntax::parse_module(src).unwrap();
        let model = ModuleModel::build(&module);
        let mut out = Vec::new();
        check(&module, &model, &mut out);
        out.iter()
            .filter(|f| f.rule == "unknown-parameter-annotation-key")
            .map(|f| {
                let rest = f.message.strip_prefix(r#""Bogus" is not documented for "#).unwrap();
                let (kind, rest) = rest.split_once(" parameter `").unwrap();
                (kind.to_string(), rest.split('`').next().unwrap().to_string())
            })
            .collect()
    }

    #[test]
    fn every_form_of_parameter_specification_keeps_its_kind() {
        assert_eq!(
            labels(KINDS),
            [
                ("boolean", "a"),
                // Specified in the body of the predicate the precondition calls.
                ("isLength quantity", "depth"),
                ("string", "b"),
                ("Query", "c"),
                ("array", "d"),
                ("enum Wave", "h"),
                ("isLength quantity", "l"),
                ("isAngle quantity", "n"),
                ("isInteger quantity", "i"),
                ("isReal quantity", "r"),
                ("isAnything", "any"),
                // Over the loop of an array parameter.
                ("array", "profiles"),
                ("isLength quantity", "width"),
                ("boolean", "isSquare"),
            ]
            .map(|(k, n)| (k.to_string(), n.to_string()))
        );
    }

    #[test]
    fn a_bounds_argument_that_is_no_specification_fails_its_parameter() {
        // Onshape 3132 (checks 02c [C5], 16b): the parameter's analysis fails, and the messages
        // of what follows it in the precondition are prefixed by the parameter. Nothing follows
        // a specification that holds prefixed.
        const SRC: &str = r#"FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");
const B = { (meter) : [0, 1, 10] };
annotation { "Feature Type Name" : "F" }
export const f = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        isLength(definition.a, B);
        println("after a specification that holds");
        isLength(definition.b, 5);
        println("after one that fails");
    }
    { });
"#;
        let module = fs_syntax::parse_module(SRC).unwrap();
        let model = ModuleModel::build(&module);
        let mut out = Vec::new();
        check(&module, &model, &mut out);
        let said: Vec<String> = out.iter().filter(|f| f.rule == "precondition-no-matching-predicate").map(|f| f.message.clone()).collect();
        assert_eq!(said, ["No matching predicate declaration for println", "definition.b: No matching predicate declaration for println"]);
    }

    #[test]
    fn the_pass_and_the_facts_give_one_specification_one_kind() {
        let module = fs_syntax::parse_module(KINDS).unwrap();
        let model = ModuleModel::build(&module);
        let facts = crate::facts_ir::PreconditionFacts::build(&module, &model);
        let (_, _, sig, _) = crate::ast_util::features(&module).next().unwrap();
        // Every site of a parameter has a kind, those read through a predicate the precondition calls included; where the kind has documented keys, it is the kind the pass gives that parameter.
        let mut from_facts = Vec::new();
        let mut factored = 0;
        for site in facts.of(sig).unwrap().specs() {
            let Some(kind) = parameter_kind(&site.kind, &model) else {
                // The call of a factored predicate names no parameter.
                assert!(matches!(site.kind, SpecKind::Factored(_)) && site.param.is_none() && site.through.is_none(), "{site:?}");
                factored += 1;
                continue;
            };
            let Some(param) = site.param else { panic!("a site of no parameter has a kind: {site:?}") };
            if kind.keys().is_some() {
                from_facts.push((kind.label(), site.member.unwrap_or(param).to_string()));
            }
        }
        assert_eq!(factored, 1, "the call of the factored predicate");
        assert_eq!(from_facts, labels(KINDS));
    }

    #[test]
    fn every_kind_of_site_maps_to_the_parameter_kind_it_declares() {
        let module = fs_syntax::parse_module(KINDS).unwrap();
        let model = ModuleModel::build(&module);
        let span = Span { start: 0, end: 0 };
        let at = Span { start: 3, end: 7 };
        let table = [
            (SpecKind::Type { ty: "boolean", span }, PKind::Boolean),
            (SpecKind::Type { ty: "string", span }, PKind::Str),
            (SpecKind::Type { ty: "Query", span }, PKind::Query),
            (SpecKind::Type { ty: "LookupTablePath", span }, PKind::LookupTable),
            (SpecKind::Type { ty: "array", span }, PKind::Array),
            // An enum of the module keeps the span of its use as the type.
            (SpecKind::Type { ty: "Wave", span: at }, PKind::Enum("Wave".into(), at)),
            // Any other type: a reference parameter, whose keys are not checked.
            (SpecKind::Type { ty: "Vector", span }, PKind::Other("Vector".into())),
            (SpecKind::Quantity { predicate: "isReal", bounds: None }, PKind::Quantity("isReal".into())),
            (SpecKind::Anything, PKind::Anything),
            (SpecKind::Other("is3dLengthVector"), PKind::Other("is3dLengthVector".into())),
        ];
        for (spec, want) in table {
            assert_eq!(parameter_kind(&spec, &model), Some(want), "{spec:?}");
        }
        // The call of a factored predicate declares no parameter of its own.
        assert_eq!(parameter_kind(&SpecKind::Factored("depthOf"), &model), None);
    }
}
