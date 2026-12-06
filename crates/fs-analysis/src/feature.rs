//! Feature declarations and the feature-dialog (UI) schema.
//!
//! Source: https://cad.onshape.com/FsDoc/uispec.html ("Onshape creates the
//! feature dialog by doing a static analysis (rather than an execution) of
//! the feature declaration, primarily of the precondition"), plus
//! https://cad.onshape.com/FsDoc/annotations.html. The parameter kinds, the
//! annotation keys each kind documents, and the extra constraints are
//! tables below so new kinds are one row each.

use crate::model::{GKind, ModuleModel, TypeStatus};
use crate::scope::literal_key;
use crate::Finding;
use fs_syntax::ast::*;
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

/// Enums allowed in a query "Filter", uispec.html (Queries).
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
];

/// Group annotation keys, uispec.html (Parameter groups).
pub const GROUP_KEYS: &[&str] = &["Group Name", "Collapsed By Default", "Driving Parameter"];

#[derive(Clone, Debug, PartialEq)]
pub enum PKind {
    Boolean,
    Str,
    Enum(String),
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
            PKind::Enum(_) => &["Name", "Default", "Icon", "UIHint", "Description"],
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
            PKind::Enum(e) => format!("enum {e}"),
            PKind::Quantity(p) => format!("{p} quantity"),
            PKind::Anything => "isAnything".into(),
            PKind::Query => "Query".into(),
            PKind::LookupTable => "LookupTablePath".into(),
            PKind::Array => "array".into(),
            PKind::Other(t) => t.clone(),
        }
    }
}

const QUANTITY_PREDICATES: &[&str] = &["isLength", "isAngle", "isInteger", "isReal"];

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
    /// Array parameters whose specification Onshape rejects (their loop is then
    /// "not defined", onshape-cases 11).
    bad_arrays: HashSet<String>,
    /// Last parameter specified (Onshape prefixes statement errors with it).
    last: Option<String>,
}

fn ann_get<'e>(a: Option<&'e Annotation>, key: &str) -> Option<&'e MapEntry> {
    a?.entries.iter().find(|e| literal_key(&e.key).as_deref() == Some(key))
}

fn strip(e: &Expr) -> &Expr {
    match &e.kind {
        ExprKind::Paren(i) => strip(i),
        _ => e,
    }
}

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

/// Rules whose messages Onshape prefixes with "definition.<param>: ".
const PARAM_PREFIXED: &[&str] = &[
    "uihint-form",
    "query-filter-form",
    "parameter-default-type",
    "enum-parameter-not-exported",
    "lookup-table-not-identifier",
    "array-parameter-annotation",
];

/// Precondition findings that make Onshape hide the feature. Onshape 3132 shows
/// them as yellow warnings plus "Nonconforming feature function 'X': precondition
/// analysis failed", and does not offer the feature in the Part Studio
/// (onshape-cases 06, 07, 11, 34, 36-39, 41). `bound-spec-unit` hides the feature
/// too but Onshape reported it without the summary line (case 34).
pub const HIDES_FEATURE: &[&str] = &[
    "uihint-form",
    "query-filter-form",
    "parameter-default-type",
    "enum-parameter-not-exported",
    "lookup-table-not-identifier",
    "array-parameter-annotation",
    "array-parameter-loop",
    "precondition-no-matching-predicate",
    "condition-references-unspecified-parameter",
    "quantity-missing-bounds",
    "bound-spec-range",
    "bound-spec-shape",
    // PENDING checks 09/09b: an error only while the legacy form is treated as rejected.
    "bound-spec-legacy-minmax",
];

/// Add "Nonconforming feature function 'X': precondition analysis failed" for
/// every UI feature whose precondition has an error-level finding of a
/// [`HIDES_FEATURE`] rule (run after all passes, since bound specs are checked
/// separately).
pub fn summarize_precondition_failures(module: &Module, out: &mut Vec<Finding>) {
    let mut extra = Vec::new();
    for item in &module.items {
        let ItemKind::Const(v) = &item.kind else { continue };
        if item.annotation.is_none() {
            continue;
        }
        let Some(Expr { kind: ExprKind::Call { callee, args }, .. }) = &v.init else { continue };
        if !matches!(&callee.kind, ExprKind::Ident(n) if n == "defineFeature") {
            continue;
        }
        let Some(ExprKind::Function(sig)) = args.first().map(|a| &a.kind) else { continue };
        let Some(pre) = &sig.precondition else { continue };
        let inside = |sp: Span| sp.start >= pre.span.start && sp.end <= pre.span.end;
        let failed = out.iter().any(|f| f.severity == fs_syntax::Severity::Error && HIDES_FEATURE.contains(&f.rule) && inside(f.span));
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

pub fn check(module: &Module, model: &ModuleModel, out: &mut Vec<Finding>) {
    for item in &module.items {
        let ItemKind::Const(v) = &item.kind else { continue };
        let Some(init) = &v.init else { continue };
        let ExprKind::Call { callee, args } = &init.kind else { continue };
        if !matches!(&callee.kind, ExprKind::Ident(n) if n == "defineFeature") {
            continue;
        }
        let Some(ExprKind::Function(sig)) = args.first().map(|a| &a.kind) else { continue };
        check_feature(item, v, sig, args.get(1), model, out);
    }
}

fn check_feature(item: &Item, v: &VarDecl, sig: &FunctionSig, defaults: Option<&Expr>, model: &ModuleModel, out: &mut Vec<Finding>) {
    // Annotation.
    let ann = item.annotation.as_ref();
    // Any annotation signals an intended dialog feature (a misspelt key is reported).
    let ui_feature = ann.is_some();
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
                        if model.local_overloads(f).is_empty() && !model.std_has(f) && !model.opaque_imports {
                            // Onshape 3132 (onshape-cases 38 [B]): "Nonconforming feature function
                            // 'ZZ38 typos': Editing logic function missingFn not found as a symbol".
                            let what = if k == "Editing Logic Function" { "Editing logic function" } else { "Manipulator change function" };
                            let fname = match ann_get(ann, "Feature Type Name").map(|e| &e.value.kind) {
                                Some(ExprKind::Str(t)) => t.clone(),
                                _ => v.name.name.clone(),
                            };
                            out.push(Finding::new(
                                "feature-callback-not-found",
                                e.value.span,
                                format!("Nonconforming feature function '{fname}': {what} {f} not found as a symbol"),
                            ));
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
                "UIHint" => uihint_form(&e.value, model, out),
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
    // Signature: function(context is Context, id is Id, definition is map)
    let want = [("Context"), ("Id"), ("map")];
    let types: Vec<Option<&str>> = sig.params.iter().map(|p| p.ty.as_ref().map(|t| t.name.as_str())).collect();
    if sig.params.len() != 3 {
        // Onshape 3132 wording (onshape-cases 40 [B]).
        out.push(Finding::new(
            "feature-signature",
            sig.span,
            format!("Nonconforming feature function '{fname}': must have three arguments: context, id, definition"),
        ));
    } else if types.iter().zip(want).any(|(t, w)| *t != Some(w)) {
        // Three arguments with other constraints: not verified against Onshape.
        out.push(Finding {
            severity: fs_syntax::Severity::Warning,
            ..Finding::new(
                "feature-signature",
                sig.span,
                "feature function should be `function(context is Context, id is Id, definition is map)`",
            )
        });
    }
    let def_name = sig.params.get(2).map(|p| p.name.name.clone()).unwrap_or_else(|| "definition".into());
    let Some(pre) = &sig.precondition else {
        if ui_feature {
            // Onshape 3132 wording (onshape-cases 40 [C]).
            out.push(Finding::new(
                "feature-missing-precondition",
                sig.span,
                format!("Nonconforming feature function '{fname}': Missing precondition"),
            ));
        }
        return;
    };
    if !ui_feature {
        // The dialog is built by static analysis of the precondition only for
        // constants processed as features (uispec.html, "Defining a feature
        // dialog"); otherwise the precondition is an ordinary precondition.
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
        bad_arrays: HashSet::new(),
        last: None,
    };
    let roots = vec![def_name.clone()];
    cx.block(pre, &roots, true);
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
                        out.push(Finding {
                            severity: fs_syntax::Severity::Info,
                            ..Finding::new("undeclared-definition-parameter", en.key.span, format!("default for `{k}`, which is not specified in the feature precondition (fine for a FeatureScript-only parameter; check for a typo)"))
                        });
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
fn uihint_form(e: &Expr, model: &ModuleModel, out: &mut Vec<Finding>) {
    let members = model.enum_members("UIHint");
    let mut check = |x: &Expr| match &strip(x).kind {
        ExprKind::Member { object, .. } if matches!(&object.kind, ExprKind::Ident(n) if n == "UIHint") => {}
        ExprKind::Str(s) => {
            if let Some(m) = &members {
                if !m.contains(s) {
                    // Onshape 3132 (onshape-cases 07 [D]): "definition.flip4: Can not
                    // convert OPPOSITE_DIRECTON to UIHint" (prefix added by the caller).
                    out.push(Finding::new("uihint-form", x.span, format!("Can not convert {s} to UIHint")));
                }
            }
        }
        // Computed hint lists (constants, concatenations) cannot be checked statically.
        ExprKind::Ident(_) | ExprKind::Call { .. } | ExprKind::Binary { .. } | ExprKind::Member { .. } => {}
        _ => out.push(Finding::new("uihint-form", x.span, "\"UIHint\" must be a `UIHint.X` value or an array of them")),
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

impl FeatureCx<'_, '_> {
    fn add_param(&mut self, name: &str, span: Span, kind: PKind, ann: Option<&Annotation>, top: bool) {
        self.last = Some(name.to_string());
        let before = self.out.len();
        self.add_param_inner(name, span, kind, ann, top);
        // Onshape prefixes per-parameter precondition errors with "definition.<name>: ".
        let prefix = format!("{}.{name}: ", self.def);
        for f in &mut self.out[before..] {
            if PARAM_PREFIXED.contains(&f.rule) && !f.message.starts_with(&prefix) {
                f.message = format!("{prefix}{}", f.message);
            }
        }
    }

    fn add_param_inner(&mut self, name: &str, span: Span, kind: PKind, ann: Option<&Annotation>, top: bool) {
        if kind == PKind::Array {
            // Onshape 3132 (onshape-cases 11): an array parameter needs "Item name",
            // and "MaxNumberOfPicks" on it needs a "Driven query" (uispec.html, Arrays).
            let has = |k: &str| ann.is_some_and(|a| a.entries.iter().any(|e| literal_key(&e.key).as_deref() == Some(k)));
            if let Some(a) = ann {
                if has("MaxNumberOfPicks") && !has("Driven query") {
                    let sp =
                        a.entries.iter().find(|e| literal_key(&e.key).as_deref() == Some("MaxNumberOfPicks")).map_or(span, |e| e.key.span);
                    self.out.push(Finding::new(
                        "array-parameter-annotation",
                        sp,
                        "Array parameter with MaxNumberOfPicks must have a driven query",
                    ));
                    self.bad_arrays.insert(name.to_string());
                }
            }
            if !has("Item name") {
                self.out.push(Finding::new("array-parameter-annotation", span, "Array parameter requires annotation field \"Item name\""));
                self.bad_arrays.insert(name.to_string());
            }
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
                    self.out.push(Finding {
                        severity: fs_syntax::Severity::Info,
                        ..Finding::new("annotation-value-type", v.span, format!("\"{k}\" should be a string (Onshape shows no marker)"))
                    })
                }
                "UIHint" => uihint_form(v, self.model, self.out),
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
                "MaxLength" | "MinLength" => {
                    if !matches!(v.kind, ExprKind::Number(n) if n.fract() == 0.0) {
                        self.out.push(Finding::new("annotation-value-type", v.span, format!("\"{k}\" must be an integer")));
                    }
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
            PKind::Boolean if !matches!(v.kind, ExprKind::Bool(_)) => self.out.push(Finding {
                severity: fs_syntax::Severity::Error,
                ..Finding::new("parameter-default-type", v.span, "Boolean parameter has non-boolean default")
            }),
            // Onshape 3132 shows no marker for a number default on a string (39 [E]).
            PKind::Str if !matches!(v.kind, ExprKind::Str(_)) => {
                bad(self, format!("\"Default\" of string parameter `{name}` must be a string"))
            }
            PKind::Anything if !matches!(v.kind, ExprKind::Str(_)) => {
                bad(self, format!("\"Default\" of isAnything parameter `{name}` must be a string containing a parameter expression"))
            }
            PKind::Enum(en) => {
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
        // The documented filter enums, plus any other enum the module can see
        // (the std library also uses e.g. InContextObject, transformCopy.fs).
        fn ok(e: &Expr, m: &ModuleModel) -> bool {
            match &e.kind {
                ExprKind::Paren(i) => ok(i, m),
                ExprKind::Unary { op: UnaryOp::Not, expr } => ok(expr, m),
                ExprKind::Binary { op: BinaryOp::And | BinaryOp::Or, lhs, rhs } => ok(lhs, m) && ok(rhs, m),
                ExprKind::Member { object, .. } => {
                    matches!(&object.kind, ExprKind::Ident(n) if QUERY_FILTER_ENUMS.contains(&n.as_str()) || m.is_enum(n))
                }
                _ => false,
            }
        }
        if !ok(e, self.model) {
            // Onshape 3132 (onshape-cases 38 [D], `"Filter" : "EDGE"`): "definition.edges:
            // Invalid filter expression string" and "definition.edges: Invalid filter".
            let msg = if matches!(strip(e).kind, ExprKind::Str(_)) {
                self.out.push(Finding::new("query-filter-form", e.span, "Invalid filter expression string"));
                "Invalid filter".to_string()
            } else {
                format!("Invalid filter (\"Filter\" may only combine values of {} with &&, ||, !)", QUERY_FILTER_ENUMS.join(", "))
            };
            self.out.push(Finding::new("query-filter-form", e.span, msg));
        }
    }

    fn lookup_table(&mut self, e: &Expr) {
        let node = match &e.kind {
            ExprKind::Ident(n) => self.model.global(n).and_then(|g| g.init),
            _ => {
                // Onshape 3132 (onshape-cases 41 [B]): "definition.t: Lookup table
                // expression is not an identifier" -- the table must be named by a
                // constant (uispec.html, Lookup tables, shows a constant).
                self.out.push(Finding::new("lookup-table-not-identifier", e.span, "Lookup table expression is not an identifier"));
                return;
            }
        };
        if let Some(node) = node {
            self.lookup_node(strip(node), 0);
        }
    }

    fn lookup_node(&mut self, e: &Expr, depth: u32) {
        let ExprKind::Map(entries) = &e.kind else { return };
        if depth > 32 {
            return;
        }
        let keys: HashMap<String, &MapEntry> = entries.iter().filter_map(|en| literal_key(&en.key).map(|k| (k, en))).collect();
        for req in ["name", "displayName", "entries"] {
            if !keys.contains_key(req) {
                self.out.push(Finding::new("lookup-table-form", e.span, format!("lookup table node is missing \"{req}\"")));
            }
        }
        if let Some(en) = keys.get("entries") {
            if let ExprKind::Map(children) = &en.value.kind {
                for c in children {
                    if let ExprKind::Map(inner) = &c.value.kind {
                        let is_node =
                            inner.iter().any(|x| matches!(literal_key(&x.key).as_deref(), Some("entries" | "name" | "displayName")));
                        if is_node {
                            self.lookup_node(&c.value, depth + 1);
                        }
                    }
                }
            } else {
                self.out.push(Finding::new("lookup-table-form", en.value.span, "\"entries\" must be a map"));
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

    fn cond_ref(&mut self, e: &Expr, roots: &[String], form_ok: &mut bool) -> bool {
        if let Some((root, name, span)) = param_ref(e, roots) {
            let is_top = root == roots[0];
            if is_top {
                match self.top.iter().find(|(n, _)| n == name) {
                    // Onshape 3132 wording (onshape-cases 39 [D]).
                    None if !self.opaque => self.out.push(Finding::new(
                        "condition-references-unspecified-parameter",
                        span,
                        format!("Condition must refer to existing parameter. (`{root}.{name}` is not specified before this point)"),
                    )),
                    // A parameter typed with a type we cannot resolve (an enum from an
                    // unresolved import or an old std) is not known to be a non-enum.
                    Some((_, PKind::Other(t))) if !matches!(self.model.type_known(t), TypeStatus::Known) || self.model.is_enum(t) => {}
                    Some((_, k)) if !matches!(k, PKind::Boolean | PKind::Enum(_)) => *form_ok = false,
                    _ => {}
                }
            }
            return true;
        }
        false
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
            ExprKind::Call { callee, .. } => {
                // Onshape 3132 (onshape-cases 06 [B]): a call to a function that is not a
                // predicate gives "No matching predicate declaration for flagIsOn" and
                // the feature fails precondition analysis. Predicate calls are accepted.
                if let ExprKind::Ident(f) = &callee.kind {
                    if self.known_non_predicate(f) {
                        self.out.push(Finding::new(
                            "precondition-no-matching-predicate",
                            callee.span,
                            format!("No matching predicate declaration for {f}"),
                        ));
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
                let r = if l { false } else { self.cond_ref(strip(rhs), roots, form_ok) };
                if !((l && fixed(rhs)) || (r && fixed(lhs))) {
                    *form_ok = false;
                }
            }
            _ => {
                if !self.cond_ref(e, roots, form_ok) {
                    *form_ok = false;
                }
            }
        }
    }

    fn block(&mut self, b: &Block, roots: &[String], top: bool) {
        for s in &b.stmts {
            self.stmt(s, roots, top);
        }
    }

    fn stmt(&mut self, s: &Stmt, roots: &[String], top: bool) {
        let ann = s.annotation.as_ref();
        match &s.kind {
            StmtKind::Expr(e) => self.spec(e, ann, roots, top),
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
                    let is_array = self.top.iter().any(|(n, k)| n == name && *k == PKind::Array);
                    if (!is_array || self.bad_arrays.contains(name)) && !self.opaque {
                        // Onshape 3132 (onshape-cases 11): "definition.items: Array parameter
                        // not defined before loop" (also when the array spec was rejected).
                        self.out.push(Finding::new(
                            "array-parameter-loop",
                            iter.span,
                            format!("{root}.{name}: Array parameter not defined before loop"),
                        ));
                    }
                    let inner = vec![roots[0].clone(), value.name.clone()];
                    self.stmt_inner(body, &inner);
                } else {
                    self.out.push(Finding::new(
                        "precondition-unrecognized-statement",
                        s.span,
                        "for-loop in a precondition that does not iterate an array parameter",
                    ));
                }
            }
            StmtKind::Empty => {}
            _ => self.out.push(Finding::new(
                "precondition-unrecognized-statement",
                s.span,
                "statement is not a documented feature-parameter form",
            )),
        }
    }

    /// Body of an array-parameter loop: specs on the item variable are inner params.
    fn stmt_inner(&mut self, s: &Stmt, roots: &[String]) {
        match &s.kind {
            StmtKind::Block(b) => {
                for st in &b.stmts {
                    self.stmt_inner(st, roots);
                }
            }
            StmtKind::Expr(e) => self.spec(e, s.annotation.as_ref(), &roots[1..], false),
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
                if let Some((_, name, span)) = param_ref(expr, roots) {
                    let kind = match ty.name.as_str() {
                        "boolean" => PKind::Boolean,
                        "string" => PKind::Str,
                        "Query" => PKind::Query,
                        "LookupTablePath" => PKind::LookupTable,
                        "array" => PKind::Array,
                        t if self.model.is_enum(t) => {
                            if let Some(g) = self.model.globals.get(t).and_then(|g| g.iter().find(|g| g.kind == GKind::Enum)) {
                                if !g.exported {
                                    // Onshape 3132 wording (onshape-cases 39 [B]); prefixed in add_param.
                                    self.out.push(Finding::new(
                                        "enum-parameter-not-exported",
                                        ty.span,
                                        format!("Enum used as parameter type must be exported (`{t}`)"),
                                    ));
                                }
                            }
                            PKind::Enum(t.to_string())
                        }
                        t => PKind::Other(t.to_string()),
                    };
                    self.add_param(name, span, kind, ann, top);
                    return;
                }
            }
            ExprKind::Call { callee, args } => {
                if let ExprKind::Ident(f) = &callee.kind {
                    if self.known_non_predicate(f) {
                        // Onshape 3132 (onshape-cases 41 [C], `println(...)` in a precondition):
                        // "definition.t: No matching predicate declaration for println".
                        let prefix = self.last.as_ref().map(|l| format!("{}.{l}: ", self.def)).unwrap_or_default();
                        self.out.push(Finding::new(
                            "precondition-no-matching-predicate",
                            callee.span,
                            format!("{prefix}No matching predicate declaration for {f}"),
                        ));
                        return;
                    }
                    if let Some((_, name, span)) = args.first().and_then(|a| param_ref(a, roots)) {
                        if QUANTITY_PREDICATES.contains(&f.as_str()) {
                            if args.len() < 2 {
                                // Onshape 3132 wording (onshape-cases 37 [C]).
                                self.out.push(Finding::new("quantity-missing-bounds", e.span, format!("Expected two arguments to function, the parameter id and the bounds (`{f}` parameter `{name}` needs a `{}`)", crate::bounds::bound_kind_for_predicate(f).map_or("bound spec", |k| k.ty))));
                            }
                            self.add_param(name, span, PKind::Quantity(f.clone()), ann, top);
                            return;
                        }
                        if f == "isAnything" {
                            self.add_param(name, span, PKind::Anything, ann, top);
                            return;
                        }
                        // Any other predicate applied to a parameter (e.g. std's
                        // `is3dLengthVector(definition.corner)`): a validity check that
                        // declares the parameter without a documented UI kind.
                        let is_pred = self.model.local_overloads(f).iter().any(|g| g.kind == GKind::Predicate)
                            || self.model.std_kinds(f).iter().any(|k| k == "predicate");
                        if is_pred {
                            self.add_param(name, span, PKind::Other(f.clone()), ann, top);
                            return;
                        }
                    }
                    if args.first().is_some_and(|a| dynamic_param(a, roots)) {
                        self.opaque = true;
                        return;
                    }
                    // Factored-out predicate taking `definition`.
                    if let Some(pos) = args.iter().position(|a| matches!(&a.kind, ExprKind::Ident(n) if roots.contains(n))) {
                        let local = self.model.globals.get(f).and_then(|g| g.iter().find(|g| g.kind == GKind::Predicate)).map(|g| g.item);
                        match local {
                            Some(Item { kind: ItemKind::Predicate(p), .. }) if self.visiting.insert(f.clone()) => {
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
        self.out.push(Finding::new(
            "precondition-unrecognized-statement",
            e.span,
            "expression is not a documented feature-parameter specification",
        ));
    }

    fn is_predicate(&self, f: &str) -> bool {
        self.model.local_overloads(f).iter().any(|g| g.kind == GKind::Predicate) || self.model.std_kinds(f).iter().any(|k| k == "predicate")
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
    impl fs_syntax::visit::Visitor for V<'_> {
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
