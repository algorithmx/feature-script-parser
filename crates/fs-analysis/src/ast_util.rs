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
pub fn is_define_feature_call(e: &Expr) -> bool {
    matches!(&strip_paren(e).kind, ExprKind::Call { callee, .. } if matches!(&callee.kind, ExprKind::Ident(n) if n == "defineFeature"))
}

/// `defineFeature(function(...) ..., defaults?)` written directly (library.html#defineFeature-function-map):
/// the feature function and the defaults argument.
pub fn define_feature(e: &Expr) -> Option<(&FunctionSig, Option<&Expr>)> {
    let ExprKind::Call { callee, args } = &e.kind else { return None };
    if !matches!(&callee.kind, ExprKind::Ident(n) if n == "defineFeature") {
        return None;
    }
    match args.first().map(|a| &a.kind) {
        Some(ExprKind::Function(sig)) => Some((sig, args.get(1))),
        _ => None,
    }
}

/// Top-level `const X = defineFeature(function ..., defaults?)` items: the
/// features the feature pass checks.
pub fn features(module: &Module) -> impl Iterator<Item = (&Item, &VarDecl, &FunctionSig, Option<&Expr>)> {
    module.items.iter().filter_map(|item| {
        let ItemKind::Const(v) = &item.kind else { return None };
        let (sig, defaults) = v.init.as_ref().and_then(define_feature)?;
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

/// Strip any number of parentheses.
pub fn strip_paren(e: &Expr) -> &Expr {
    match &e.kind {
        ExprKind::Paren(i) => strip_paren(i),
        _ => e,
    }
}
