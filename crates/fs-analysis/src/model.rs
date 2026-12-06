//! Module-level symbol model: top-level declarations and imports, plus the
//! structural rules that only need that model.

use crate::stdlib::{is_standard_type, StdIndex, StdSymbol};
use crate::Finding;
use fs_syntax::ast::*;
use fs_syntax::Span;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GKind {
    Function,
    Predicate,
    Operator,
    Const,
    Var,
    Enum,
    Type,
}

#[derive(Clone, Debug)]
pub struct Global<'a> {
    pub kind: GKind,
    pub span: Span,
    pub exported: bool,
    /// Parameter type constraints (subroutines).
    pub params: Vec<Option<String>>,
    pub members: Vec<String>,
    pub decl_ty: Option<String>,
    pub init: Option<&'a Expr>,
    pub item: &'a Item,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NsKind {
    Std,
    Opaque,
}

#[derive(Debug, Default)]
pub struct ModuleModel<'a> {
    pub globals: HashMap<String, Vec<Global<'a>>>,
    /// Some un-namespaced `onshape/std/...` import exists.
    pub std_visible: bool,
    /// Some un-namespaced import of a non-std tab exists: its exports are
    /// unknown, so unknown-identifier checks are suppressed.
    pub opaque_imports: bool,
    pub namespaces: HashMap<String, NsKind>,
}

fn sig_types(params: &[Param]) -> Vec<Option<String>> {
    params.iter().map(|p| p.ty.as_ref().map(|t| t.name.clone())).collect()
}

pub fn is_std_path(p: &str) -> bool {
    p.starts_with("onshape/std/")
}

impl<'a> ModuleModel<'a> {
    pub fn build(module: &'a Module) -> ModuleModel<'a> {
        let mut m = ModuleModel::default();
        for item in &module.items {
            let (name, g) = match &item.kind {
                ItemKind::Import(imp) => {
                    let std = imp.path().is_some_and(is_std_path);
                    match &imp.namespace {
                        Some(ns) => {
                            m.namespaces.insert(
                                ns.name.clone(),
                                if std { NsKind::Std } else { NsKind::Opaque },
                            );
                        }
                        None if std => m.std_visible = true,
                        None => m.opaque_imports = true,
                    }
                    continue;
                }
                ItemKind::Function(f) => (f.name.name.clone(), (GKind::Function, f.name.span, sig_types(&f.sig.params), vec![], None, None)),
                ItemKind::Predicate(p) => (p.name.name.clone(), (GKind::Predicate, p.name.span, sig_types(&p.params), vec![], None, None)),
                ItemKind::Operator(o) => (format!("operator{}", o.op), (GKind::Operator, o.span, sig_types(&o.sig.params), vec![], None, None)),
                ItemKind::Type(t) => (t.name.name.clone(), (GKind::Type, t.name.span, vec![], vec![], None, None)),
                ItemKind::Enum(e) => (
                    e.name.name.clone(),
                    (GKind::Enum, e.name.span, vec![], e.members.iter().map(|m| m.name.name.clone()).collect(), None, None),
                ),
                ItemKind::Const(v) => (v.name.name.clone(), (GKind::Const, v.name.span, vec![], vec![], v.ty.as_ref().map(|t| t.name.clone()), v.init.as_ref())),
                ItemKind::Var(v) => (v.name.name.clone(), (GKind::Var, v.name.span, vec![], vec![], v.ty.as_ref().map(|t| t.name.clone()), v.init.as_ref())),
            };
            let (kind, span, params, members, decl_ty, init) = g;
            m.globals.entry(name).or_default().push(Global {
                kind,
                span,
                exported: item.export,
                params,
                members,
                decl_ty,
                init,
                item,
            });
        }
        m
    }

    pub fn global(&self, name: &str) -> Option<&Global<'a>> {
        self.globals.get(name).and_then(|v| v.first())
    }

    pub fn global_kind(&self, name: &str) -> Option<GKind> {
        self.global(name).map(|g| g.kind)
    }

    /// Members of an enum named `name` (local first, then documented std).
    pub fn enum_members(&self, name: &str) -> Option<Vec<String>> {
        if let Some(g) = self.globals.get(name) {
            return g.iter().find(|g| g.kind == GKind::Enum).map(|g| g.members.clone());
        }
        if self.std_visible {
            return StdIndex::get().enum_members(name).map(|m| m.to_vec());
        }
        None
    }

    pub fn is_enum(&self, name: &str) -> bool {
        self.enum_members(name).is_some()
    }

    pub fn is_custom_type(&self, name: &str) -> bool {
        if let Some(g) = self.globals.get(name) {
            return g.iter().any(|g| matches!(g.kind, GKind::Type | GKind::Enum));
        }
        self.std_visible && StdIndex::get().is_type(name)
    }

    /// Is `name` usable after `is` / `as` / `returns`?
    pub fn type_known(&self, name: &str) -> TypeStatus {
        if is_standard_type(name) || self.is_custom_type(name) {
            return TypeStatus::Known;
        }
        if let Some((ns, inner)) = name.split_once("::") {
            return match self.namespaces.get(ns) {
                Some(NsKind::Std) if StdIndex::get().is_type(inner) => TypeStatus::Known,
                Some(NsKind::Std) => TypeStatus::Unknown,
                Some(NsKind::Opaque) => TypeStatus::Opaque,
                None => TypeStatus::UnknownNamespace,
            };
        }
        if self.opaque_imports {
            TypeStatus::Opaque
        } else {
            TypeStatus::Unknown
        }
    }

    /// Callable overloads by name: local subroutines and (when visible) std.
    pub fn local_overloads(&self, name: &str) -> Vec<&Global<'a>> {
        self.globals
            .get(name)
            .map(|v| {
                v.iter()
                    .filter(|g| matches!(g.kind, GKind::Function | GKind::Predicate))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn std_overloads(&self, name: &str) -> Vec<&'static StdSymbol> {
        if self.std_visible {
            StdIndex::get().callables(name)
        } else {
            Vec::new()
        }
    }

    pub fn name_visible_globally(&self, name: &str) -> bool {
        self.globals.contains_key(name) || (self.std_visible && StdIndex::get().contains(name))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum TypeStatus {
    Known,
    Unknown,
    UnknownNamespace,
    Opaque,
}

fn contains_new(e: &Expr) -> Option<Span> {
    struct V(Option<Span>);
    impl fs_syntax::visit::Visitor for V {
        fn visit_expr(&mut self, e: &Expr) {
            if self.0.is_some() {
                return;
            }
            match &e.kind {
                // Lambdas are values; a box created inside one is not stored in the constant.
                ExprKind::Function(_) | ExprKind::Lambda { .. } => {}
                ExprKind::New(_) => self.0 = Some(e.span),
                _ => fs_syntax::visit::walk_expr(self, e),
            }
        }
    }
    let mut v = V(None);
    fs_syntax::visit::Visitor::visit_expr(&mut v, e);
    v.0
}

/// Structural rules on top-level declarations.
pub fn check_structure(module: &Module, model: &ModuleModel, out: &mut Vec<Finding>) {
    let std = StdIndex::get();
    for item in &module.items {
        match &item.kind {
            ItemKind::Var(v) => out.push(Finding::new(
                "top-level-var",
                v.name.span,
                format!("`var {}` at top level: only imports, functions, predicates, operators, constants, enums and types are top-level constructs", v.name.name),
            )),
            ItemKind::Const(v) => {
                if let Some(sp) = v.init.as_ref().and_then(contains_new) {
                    out.push(Finding::new("top-level-box", sp, format!("top-level constant `{}` may not contain a box", v.name.name)));
                }
            }
            ItemKind::Import(imp) => {
                let names: Vec<&str> = imp.args.iter().map(|a| a.name.name.as_str()).collect();
                let well_formed = names.len() == 2
                    && names.contains(&"path")
                    && names.contains(&"version")
                    && imp.args.iter().all(|a| matches!(a.value.kind, ExprKind::Str(_)));
                if !well_formed {
                    out.push(Finding::new("import-form", imp.span, "import must be `import(path : \"...\", version : \"...\");` with two string arguments"));
                }
                if let Some(p) = imp.path() {
                    if let Some(file) = p.strip_prefix("onshape/std/") {
                        if !std.module_documented(file) {
                            out.push(Finding::new("unknown-std-module", imp.span, format!("`{p}` is not a module in the Standard Library documentation")));
                        }
                    }
                }
            }
            ItemKind::Type(t) => match &t.typecheck {
                None => out.push(Finding::new("type-without-typecheck", t.name.span, format!("type `{}` has no `typecheck` predicate", t.name.name))),
                Some(tc) => {
                    let local = model.globals.get(&tc.name);
                    if let Some(gs) = local {
                        if !gs.iter().any(|g| g.kind == GKind::Predicate) {
                            out.push(Finding::new("typecheck-not-predicate", tc.span, format!("typecheck `{}` must be a predicate", tc.name)));
                        }
                    } else if model.std_visible {
                        let syms = std.lookup(&tc.name);
                        if !syms.is_empty() && !syms.iter().any(|s| s.kind == "predicate") {
                            out.push(Finding::new("typecheck-not-predicate", tc.span, format!("typecheck `{}` must be a predicate", tc.name)));
                        } else if syms.is_empty() && !model.opaque_imports {
                            out.push(Finding::new("unknown-identifier", tc.span, format!("unknown typecheck predicate `{}`", tc.name)));
                        }
                    } else if !model.opaque_imports {
                        out.push(Finding::new("unknown-identifier", tc.span, format!("unknown typecheck predicate `{}`", tc.name)));
                    }
                }
            },
            ItemKind::Operator(o) => {
                let n = o.sig.params.len();
                if !(n == 2 || (n == 1 && o.op == "-")) {
                    out.push(Finding::new("operator-arity", o.span, format!("operator{} must take two arguments{}", o.op, if o.op == "-" { " (or one, for negation)" } else { "" })));
                }
                let custom = o.sig.params.iter().any(|p| {
                    p.ty.as_ref().is_some_and(|t| !is_standard_type(&t.name))
                });
                if !custom {
                    out.push(Finding::new("operator-needs-custom-type", o.span, format!("operator{}: at least one argument needs a custom type or enum constraint", o.op)));
                }
                if o.op == "<" && o.sig.returns.as_ref().map(|t| t.name.as_str()) != Some("boolean") {
                    out.push(Finding::new("operator-lt-returns-boolean", o.span, "operator< must be declared `returns boolean`"));
                }
            }
            ItemKind::Enum(e) => {
                let mut seen: HashMap<&str, Span> = HashMap::new();
                for m in &e.members {
                    if seen.insert(&m.name.name, m.name.span).is_some() {
                        out.push(Finding::new("duplicate-enum-member", m.name.span, format!("enum member `{}` declared twice in `{}`", m.name.name, e.name.name)));
                    }
                }
            }
            _ => {}
        }
    }
    // Name-level rules.
    let mut names: Vec<_> = model.globals.keys().collect();
    names.sort();
    for name in names {
        let gs = &model.globals[name];
        let has_fn = gs.iter().any(|g| g.kind == GKind::Function);
        let has_pred = gs.iter().any(|g| g.kind == GKind::Predicate);
        if has_fn && has_pred {
            let sp = gs.iter().find(|g| g.kind == GKind::Predicate).unwrap().span;
            out.push(Finding::new("predicate-function-name-clash", sp, format!("predicate `{name}` has the same name as a function")));
        }
        let singles: Vec<_> = gs.iter().filter(|g| matches!(g.kind, GKind::Const | GKind::Var | GKind::Enum | GKind::Type)).collect();
        if singles.len() > 1 || (!singles.is_empty() && singles.len() != gs.len()) {
            for g in gs.iter().skip(1) {
                out.push(Finding::new("duplicate-top-level", g.span, format!("`{name}` is declared more than once at top level")));
            }
        }
        let subs: Vec<_> = gs.iter().filter(|g| matches!(g.kind, GKind::Function | GKind::Predicate | GKind::Operator)).collect();
        for (i, a) in subs.iter().enumerate() {
            for b in &subs[i + 1..] {
                if a.params == b.params {
                    out.push(Finding::new("ambiguous-overload", b.span, format!("`{name}` overload with the same argument count and constraints as an earlier one")));
                }
            }
        }
    }
}
