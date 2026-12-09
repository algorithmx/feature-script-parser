//! Small AST queries shared by the passes.

use fs_syntax::ast::*;
use fs_syntax::visit::{self, Visitor};

/// A `value as T` expression: (the `as` expression, `T`, `value`).
pub type AsSite<'a> = (&'a Expr, &'a TypeRef, &'a Expr);

/// Which `as` expressions [`as_sites`] collects.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AsScope {
    /// Everywhere in the module.
    All,
    /// Where the value is closed over constants only: top-level constant
    /// initialisers and anything inside them, but of a function (or lambda)
    /// only its precondition (bound specs written inline).
    ConstantContexts,
}

/// Every `value as T` expression in `scope`, in source order.
pub fn as_sites(module: &Module, scope: AsScope) -> Vec<AsSite<'_>> {
    struct V<'a>(Vec<AsSite<'a>>, AsScope);
    impl<'a> Visitor<'a> for V<'a> {
        fn visit_item(&mut self, item: &'a Item) {
            match (&item.kind, self.1) {
                (_, AsScope::All) => visit::walk_item(self, item),
                (ItemKind::Const(d), AsScope::ConstantContexts) => {
                    if let Some(init) = &d.init {
                        self.visit_expr(init)
                    }
                }
                _ => {}
            }
        }
        fn visit_function_sig(&mut self, sig: &'a FunctionSig) {
            match (self.1, &sig.precondition) {
                (AsScope::All, _) => visit::walk_function_sig(self, sig),
                (AsScope::ConstantContexts, Some(pre)) => self.visit_block(pre),
                _ => {}
            }
        }
        fn visit_expr(&mut self, e: &'a Expr) {
            match &e.kind {
                ExprKind::As { expr, ty } => self.0.push((e, ty, expr)),
                ExprKind::Lambda { .. } if self.1 == AsScope::ConstantContexts => return,
                _ => {}
            }
            visit::walk_expr(self, e)
        }
    }
    let mut v = V(Vec::new(), scope);
    v.visit_module(module);
    v.0
}

/// `defineFeature(...)` call, possibly parenthesized.
/// The functions a feature constant calls: `defineFeature`, and the Standard
/// Library's `defineSheetMetalFeature`, which calls it (sheetMetalUtils.fs).
pub const FEATURE_DEFINERS: [&str; 2] = ["defineFeature", "defineSheetMetalFeature"];

/// Is `e` the name of one of [`FEATURE_DEFINERS`]?
pub fn is_feature_definer(e: &Expr) -> bool {
    matches!(&e.kind, ExprKind::Ident(n) if FEATURE_DEFINERS.contains(&n.as_str()))
}

/// `F(function(...) ..., defaults?)` written directly (library.html#defineFeature-function-map):
/// the callee, the feature function and the defaults argument.
pub fn feature_call(e: &Expr) -> Option<(&Expr, &FunctionSig, Option<&Expr>)> {
    let ExprKind::Call { callee, args } = &e.kind else { return None };
    if !matches!(&callee.kind, ExprKind::Ident(_)) {
        return None;
    }
    match args.first().map(|a| &a.kind) {
        Some(ExprKind::Function(sig)) => Some((callee, sig, args.get(1))),
        _ => None,
    }
}

/// Has the annotation a "Feature Type Name" entry (any value)?
pub fn has_feature_type_name(ann: Option<&Annotation>) -> bool {
    ann.is_some_and(|a| a.entries.iter().any(|e| crate::scope::literal_key(&e.key).as_deref() == Some("Feature Type Name")))
}

/// Top-level `const X = F(function ..., defaults?)` items: the features the
/// feature pass checks. Through `defineFeature` with or without an annotation;
/// through any other function only when the constant has a "Feature Type
/// Name", for Onshape 3132 analyses that precondition as a feature
/// precondition too and reports the call (check 16g \[G]); without that key it
/// analyses nothing (check 16g \[H], \[L]).
pub fn features(module: &Module) -> impl Iterator<Item = (&Item, &VarDecl, &FunctionSig, Option<&Expr>)> {
    module.items.iter().filter_map(|item| {
        let ItemKind::Const(v) = &item.kind else { return None };
        let (callee, sig, defaults) = v.init.as_ref().and_then(feature_call)?;
        if !is_feature_definer(callee) && !has_feature_type_name(item.annotation.as_ref()) {
            return None;
        }
        Some((item, v, sig, defaults))
    })
}

/// Signature spans of [`features`] (their preconditions are feature preconditions).
pub fn feature_sig_spans(module: &Module) -> std::collections::HashSet<(u32, u32)> {
    features(module).map(|(_, _, sig, _)| (sig.span.start, sig.span.end)).collect()
}

/// Names used as plain identifiers anywhere in `b`.
pub fn idents_in_block(b: &Block) -> std::collections::HashSet<&str> {
    struct V<'a>(std::collections::HashSet<&'a str>);
    impl<'a> Visitor<'a> for V<'a> {
        fn visit_expr(&mut self, e: &'a Expr) {
            if let ExprKind::Ident(n) = &e.kind {
                self.0.insert(n.as_str());
            }
            visit::walk_expr(self, e)
        }
    }
    let mut v = V(Default::default());
    v.visit_block(b);
    v.0
}

/// Names used as plain identifiers anywhere in `e`.
pub fn idents_in_expr(e: &Expr) -> std::collections::HashSet<&str> {
    struct V<'a>(std::collections::HashSet<&'a str>);
    impl<'a> Visitor<'a> for V<'a> {
        fn visit_expr(&mut self, e: &'a Expr) {
            if let ExprKind::Ident(n) = &e.kind {
                self.0.insert(n.as_str());
            }
            visit::walk_expr(self, e)
        }
    }
    let mut v = V(Default::default());
    v.visit_expr(e);
    v.0
}

/// The uses of a namespace of the module: plain identifiers anywhere in `m` and, per
/// namespace, the members it is used with (`NS::member`). An import of an element that is no
/// Feature Studio (an uploaded image, CSV, JSON or TEXT tab; imports.html, "Importing external
/// data") provides the constant `BLOB_DATA`: `data::import(...)`, then `data::BLOB_DATA`.
#[derive(Debug, Default)]
pub struct NsUses<'a> {
    /// Names used as plain identifiers.
    pub idents: std::collections::HashSet<&'a str>,
    /// Namespace -> the members it is used with.
    pub members: std::collections::HashMap<&'a str, std::collections::HashSet<&'a str>>,
}

impl<'a> NsUses<'a> {
    /// Is `ns` used, and only as an uploaded tab is: as a value, or with `BLOB_DATA` only?
    pub fn is_uploaded_tab(&self, ns: &str) -> bool {
        let others = self.members.get(ns).is_some_and(|ms| ms.iter().any(|m| *m != "BLOB_DATA"));
        !others && (self.idents.contains(ns) || self.members.get(ns).is_some_and(|ms| ms.contains("BLOB_DATA")))
    }
}

pub fn ns_uses(m: &Module) -> NsUses<'_> {
    struct V<'a>(NsUses<'a>);
    impl<'a> Visitor<'a> for V<'a> {
        fn visit_expr(&mut self, e: &'a Expr) {
            match &e.kind {
                ExprKind::Ident(n) => {
                    self.0.idents.insert(n.as_str());
                }
                ExprKind::Qualified { namespace, name, .. } => {
                    self.0.members.entry(namespace.name.as_str()).or_default().insert(name.name.as_str());
                }
                _ => {}
            }
            visit::walk_expr(self, e)
        }
    }
    let mut v = V(NsUses::default());
    v.visit_module(m);
    v.0
}

/// Strip any number of parentheses.
pub fn strip_paren(e: &Expr) -> &Expr {
    match &e.kind {
        ExprKind::Paren(i) => strip_paren(i),
        _ => e,
    }
}
