//! Feature declarations and the feature-dialog (UI) schema.
//!
//! Source: https://cad.onshape.com/FsDoc/uispec.html ("Onshape creates the
//! feature dialog by doing a static analysis (rather than an execution) of
//! the feature declaration, primarily of the precondition"), plus
//! https://cad.onshape.com/FsDoc/annotations.html. The parameter kinds, the
//! annotation keys each kind documents, and the extra constraints are
//! tables below so new kinds are one row each.

use crate::model::{GKind, ModuleModel};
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
        None if ann.is_none() => out.push(Finding {
            severity: fs_syntax::Severity::Info,
            ..Finding::new("feature-missing-type-name", v.name.span, format!("`{}` has no \"Feature Type Name\" annotation, so it is not processed as a feature (no dialog; callable from FeatureScript only)", v.name.name))
        }),
        None => out.push(Finding::new("feature-missing-type-name", v.name.span, format!("feature `{}` needs annotation {{ \"Feature Type Name\" : \"...\" }}", v.name.name))),
        Some(e) if !matches!(e.value.kind, ExprKind::Str(_)) => out.push(Finding::new("annotation-value-type", e.value.span, "\"Feature Type Name\" must be a string")),
        _ => {}
    }
    if let Some(a) = ann {
        for e in &a.entries {
            let Some(k) = literal_key(&e.key) else { continue };
            if !FEATURE_ANNOTATION_KEYS.contains(&k.as_str()) {
                out.push(Finding::new("unknown-feature-annotation-key", e.key.span, format!("\"{k}\" is not a documented feature annotation key")));
            }
            match k.as_str() {
                "Manipulator Change Function" | "Editing Logic Function" => match &e.value.kind {
                    ExprKind::Str(f) => {
                        if model.local_overloads(f).is_empty() && !model.std_has(f) && !model.opaque_imports {
                            out.push(Finding::new("feature-callback-not-found", e.value.span, format!("\"{k}\" names `{f}`, which is not a function in this module")));
                        }
                    }
                    _ => out.push(Finding::new("annotation-value-type", e.value.span, format!("\"{k}\" must be a string naming a function"))),
                },
                "Filter Selector" => {
                    let ok = match &e.value.kind {
                        ExprKind::Str(_) => true,
                        ExprKind::Array(items) => items.iter().all(|i| matches!(i.kind, ExprKind::Str(_))),
                        _ => false,
                    };
                    if !ok {
                        out.push(Finding::new("annotation-value-type", e.value.span, "\"Filter Selector\" must be a string or an array of strings"));
                    }
                }
                "UIHint" => uihint_form(&e.value, model, out),
                _ => {}
            }
        }
    }
    if !item.export {
        out.push(Finding::new("feature-not-exported", v.name.span, format!("feature `{}` is not exported (the documented form is `export const`)", v.name.name)));
    }
    // Signature: function(context is Context, id is Id, definition is map)
    let want = [("Context"), ("Id"), ("map")];
    let types: Vec<Option<&str>> = sig.params.iter().map(|p| p.ty.as_ref().map(|t| t.name.as_str())).collect();
    if sig.params.len() != 3 || types.iter().zip(want).any(|(t, w)| *t != Some(w)) {
        out.push(Finding::new("feature-signature", sig.span, "feature function should be `function(context is Context, id is Id, definition is map)`"));
    }
    let def_name = sig.params.get(2).map(|p| p.name.name.clone()).unwrap_or_else(|| "definition".into());
    let Some(pre) = &sig.precondition else {
        if ui_feature {
            out.push(Finding::new("feature-missing-precondition", sig.span, "feature function has no `precondition` block defining its parameters"));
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
                out.push(Finding::new("undeclared-definition-parameter", span, format!("`{def_name}.{name}` is not specified in the feature precondition")));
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
                    out.push(Finding::new("uihint-form", x.span, format!("\"{s}\" is not a UIHint member")));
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

impl<'m, 'a> FeatureCx<'m, 'a> {
    fn add_param(&mut self, name: &str, span: Span, kind: PKind, ann: Option<&Annotation>, top: bool) {
        if let Some(_prev) = self.all.insert(name.to_string(), span) {
            self.out.push(Finding::new("duplicate-parameter", span, format!("parameter `{name}` is specified more than once in this feature")));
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
                    self.out.push(Finding::new("unknown-parameter-annotation-key", e.key.span, format!("\"{k}\" is not documented for {} parameter `{name}`{extra}", kind.label())));
                }
            }
            let v = &e.value;
            match k.as_str() {
                "Name" | "Description" | "Item name" | "Item label template" | "Driven query" | "Group Name" if non_string_literal(v) => {
                    self.out.push(Finding::new("annotation-value-type", v.span, format!("\"{k}\" must be a string")))
                }
                "UIHint" => uihint_form(v, self.model, self.out),
                "MaxNumberOfPicks" => {
                    if !matches!(v.kind, ExprKind::Number(n) if n.fract() == 0.0 && n.is_finite()) {
                        self.out.push(Finding::new("max-picks-not-integer-literal", v.span, "\"MaxNumberOfPicks\" must be an integer literal"));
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
            PKind::Boolean if !matches!(v.kind, ExprKind::Bool(_)) => bad(self, format!("\"Default\" of boolean parameter `{name}` must be true or false")),
            PKind::Str if !matches!(v.kind, ExprKind::Str(_)) => bad(self, format!("\"Default\" of string parameter `{name}` must be a string")),
            PKind::Anything if !matches!(v.kind, ExprKind::Str(_)) => bad(self, format!("\"Default\" of isAnything parameter `{name}` must be a string containing a parameter expression")),
            PKind::Enum(en) => {
                let members = self.model.enum_members(en);
                match (&v.kind, members) {
                    (ExprKind::Str(s), Some(m)) if !m.contains(s) => bad(self, format!("\"Default\" \"{s}\" is not a member of enum `{en}`")),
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
                ExprKind::Member { object, .. } => matches!(&object.kind, ExprKind::Ident(n) if QUERY_FILTER_ENUMS.contains(&n.as_str()) || m.is_enum(n)),
                _ => false,
            }
        }
        if !ok(e, self.model) {
            self.out.push(Finding::new(
                "query-filter-form",
                e.span,
                format!("\"Filter\" may only combine values of {} with &&, ||, !", QUERY_FILTER_ENUMS.join(", ")),
            ));
        }
    }

    fn lookup_table(&mut self, e: &Expr) {
        let node = match &e.kind {
            ExprKind::Ident(n) => self.model.global(n).and_then(|g| g.init),
            ExprKind::Map(_) => Some(e),
            _ => None,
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
                        let is_node = inner.iter().any(|x| matches!(literal_key(&x.key).as_deref(), Some("entries" | "name" | "displayName")));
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
                    None if !self.opaque => self.out.push(Finding::new("condition-references-unspecified-parameter", span, format!("condition uses `{root}.{name}`, which is not specified before this point"))),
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
                // condition form, but it does not require `x` to be specified earlier.
                *form_ok = false;
            }
            ExprKind::Binary { op: BinaryOp::Eq | BinaryOp::Ne, lhs, rhs } => {
                let fixed = |x: &Expr| matches!(strip(x).kind, ExprKind::Member { .. } | ExprKind::Bool(_) | ExprKind::Str(_) | ExprKind::Number(_));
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
                                self.out.push(Finding::new("unknown-parameter-annotation-key", e.key.span, format!("\"{k}\" is not a documented parameter-group key")));
                            }
                            if k == "Driving Parameter" {
                                if let ExprKind::Str(p) = &e.value.kind {
                                    if !matches!(self.top.iter().find(|(n, _)| n == p), Some((_, PKind::Boolean))) && !self.opaque {
                                        self.out.push(Finding::new("condition-references-unspecified-parameter", e.value.span, format!("\"Driving Parameter\" `{p}` is not a boolean parameter specified before this group")));
                                    }
                                }
                            }
                        }
                    }
                }
                self.block(b, roots, top)
            }
            StmtKind::ForIn { value, iter, body, .. } => {
                if let Some((_, name, _)) = param_ref(iter, roots) {
                    let is_array = self.top.iter().any(|(n, k)| n == name && *k == PKind::Array);
                    if !is_array && !self.opaque {
                        self.out.push(Finding::new("precondition-unrecognized-statement", iter.span, format!("loop over `{name}`, which is not an array parameter specified before it")));
                    }
                    let inner = vec![roots[0].clone(), value.name.clone()];
                    self.stmt_inner(body, &inner);
                } else {
                    self.out.push(Finding::new("precondition-unrecognized-statement", s.span, "for-loop in a precondition that does not iterate an array parameter"));
                }
            }
            StmtKind::Empty => {}
            _ => self.out.push(Finding::new("precondition-unrecognized-statement", s.span, "statement is not a documented feature-parameter form")),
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
                                    self.out.push(Finding::new("enum-parameter-not-exported", ty.span, format!("enum parameter type `{t}` must be an enum this module exports")));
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
                    if let Some((_, name, span)) = args.first().and_then(|a| param_ref(a, roots)) {
                        if QUANTITY_PREDICATES.contains(&f.as_str()) {
                            if args.len() < 2 {
                                self.out.push(Finding::new("quantity-missing-bounds", e.span, format!("`{f}` parameter `{name}` needs a bounds argument (e.g. a `{}`)", crate::bounds::bound_kind_for_predicate(f).map_or("bound spec", |k| k.ty))));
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
        self.out.push(Finding::new("precondition-unrecognized-statement", e.span, "expression is not a documented feature-parameter specification"));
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
