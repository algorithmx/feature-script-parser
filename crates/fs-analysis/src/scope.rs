//! Scope resolution and the AST rules that depend on it.
//!
//! Scoping follows https://cad.onshape.com/FsDoc/variables.html (Statement
//! blocks): "A statement block defines a variable scope. Variables and
//! constants are only visible inside the scope where they are defined."
//! Top-level declarations are visible throughout the module
//! (https://cad.onshape.com/FsDoc/top-level.html); std-library symbols are
//! visible when an `onshape/std/...` module is imported. Because the docs do
//! not say which module re-exports what, any std import makes every
//! documented std symbol visible (documented limitation).

use crate::model::{GKind, ModuleModel, NsKind, TypeStatus};
use crate::stdlib::{is_standard_type, StdIndex, StdSymbol};
use crate::Finding;
use fs_syntax::ast::*;
use fs_syntax::Span;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
struct Local {
    span: Span,
    is_const: bool,
    used: bool,
    /// Parameters and loop variables are not reported as unused.
    silent: bool,
    ty: Option<String>,
}

#[derive(Debug, Default)]
struct Scope {
    vars: HashMap<String, Local>,
    /// Names declared later in this block (for use-before-declaration).
    pending: HashMap<String, Span>,
    /// Function boundary (lambda / subroutine body).
    #[allow(dead_code)]
    function: bool,
}

/// Why a name may be unknown in doc-index-only mode (no std source loaded).
const NOT_IN_DOC_INDEX: &str = "not in the Standard Library documentation index";

pub struct Resolver<'m, 'a> {
    model: &'m ModuleModel<'a>,
    scopes: Vec<Scope>,
    out: &'m mut Vec<Finding>,
    /// Inside a predicate body or a precondition (predicate semantics).
    predicate_depth: usize,
    /// Inside a C-style `for (init; cond; step)` header: Onshape 3132 does not
    /// apply the predicate declaration/assignment restriction there (onshape-cases 04 [C]).
    for_header: usize,
    /// Top-level names referenced anywhere (for unused-private-symbol).
    pub used_globals: HashSet<String>,
    /// Locals hidden while resolving an annotation value.
    annotation_hidden: HashSet<String>,
    /// `returns T` of the enclosing subroutines/lambdas (innermost last).
    returns: Vec<Option<TypeRef>>,
}

pub fn check(module: &Module, model: &ModuleModel, out: &mut Vec<Finding>) {
    let mut r = Resolver {
        model,
        scopes: Vec::new(),
        out,
        predicate_depth: 0,
        for_header: 0,
        used_globals: HashSet::new(),
        annotation_hidden: HashSet::new(),
        returns: Vec::new(),
    };
    for item in &module.items {
        r.item(item);
    }
    // Names referenced from annotations as strings (feature callbacks).
    for item in &module.items {
        if let Some(a) = &item.annotation {
            for e in &a.entries {
                if let (ExprKind::Str(k), ExprKind::Str(v)) = (&e.key.kind, &e.value.kind) {
                    if k == "Manipulator Change Function" || k == "Editing Logic Function" {
                        r.used_globals.insert(v.clone());
                    }
                }
            }
        }
        if let ItemKind::Type(t) = &item.kind {
            if let Some(tc) = &t.typecheck {
                r.used_globals.insert(tc.name.clone());
            }
        }
    }
    let used = std::mem::take(&mut r.used_globals);
    for item in &module.items {
        if item.export {
            continue;
        }
        let Some(name) = item.name() else { continue };
        if matches!(item.kind, ItemKind::Operator(_)) || used.contains(name) {
            continue;
        }
        let span = match &item.kind {
            ItemKind::Function(f) => f.name.span,
            ItemKind::Predicate(p) => p.name.span,
            ItemKind::Const(v) | ItemKind::Var(v) => v.name.span,
            ItemKind::Enum(e) => e.name.span,
            ItemKind::Type(t) => t.name.span,
            _ => item.span,
        };
        let is_feature_const = match &item.kind {
            ItemKind::Const(v) => v.init.as_ref().is_some_and(is_define_feature_call),
            _ => false,
        };
        if is_feature_const {
            // Onshape 3132: yellow "Unused declaration: c08None" on non-exported
            // `defineFeature` constants (onshape-cases 08, 40). Unused plain constants
            // get no Onshape marker (cases 21 [K], 25 [E] [F], 27, 36 [B] [D] [F]).
            r.out.push(Finding::new("unused-declaration", span, format!("Unused declaration: {name}")));
        } else {
            r.out.push(Finding::new("unused-private-symbol", span, format!("`{name}` is not exported and not used in this module")));
        }
    }
}

use crate::ast_util::is_define_feature_call;

/// Definition fields the docs list without an "Optional" note but that Onshape
/// 3132 does not require (onshape-cases 10): `getAttributes` without `name`
/// returned `[]`; `setAttribute`'s precondition is "definition.name is string ||
/// definition.attribute != undefined", so either field suffices.
fn observed_optional(function: &str, field: &str, present: &HashSet<String>) -> bool {
    match (function, field) {
        ("getAttributes", "name") => true,
        ("setAttribute", "name") => present.contains("attribute"),
        ("setAttribute", "attribute") => present.contains("name"),
        _ => false,
    }
}

fn is_terminator(s: &Stmt) -> bool {
    match &s.kind {
        StmtKind::Return(_) | StmtKind::Throw(_) | StmtKind::Break | StmtKind::Continue => true,
        StmtKind::Block(b) => b.stmts.iter().any(is_terminator),
        StmtKind::If { then, else_: Some(e), .. } => is_terminator(then) && is_terminator(e),
        _ => false,
    }
}

fn literal_kind(e: &Expr) -> Option<&'static str> {
    match &e.kind {
        ExprKind::Number(_) => Some("number"),
        ExprKind::Str(_) => Some("string"),
        ExprKind::Array(_) => Some("array"),
        ExprKind::Map(_) => Some("map"),
        ExprKind::Undefined => Some("undefined"),
        ExprKind::Function(_) | ExprKind::Lambda { .. } => Some("function"),
        ExprKind::Paren(i) => literal_kind(i),
        _ => None,
    }
}

/// Static key of a map-literal key expression, when it is a literal.
pub fn literal_key(e: &Expr) -> Option<String> {
    match &e.kind {
        ExprKind::Str(s) | ExprKind::Ident(s) => Some(s.clone()),
        ExprKind::Number(n) => Some(format!("#{n}")),
        _ => None,
    }
}

impl Resolver<'_, '_> {
    /// Report a finding that is version-sensitive when `std` holds (it is about
    /// the existence of Standard Library API; see `apply_version_policy`).
    fn report_api(&mut self, rule: &'static str, span: Span, msg: String, std: bool) {
        self.out.push(Finding::new(rule, span, msg).version_sensitive_if(std));
    }

    fn report(&mut self, rule: &'static str, span: Span, msg: String) {
        self.out.push(Finding::new(rule, span, msg));
    }

    // ---------------- scopes ----------------

    fn push(&mut self, function: bool) {
        self.scopes.push(Scope { function, ..Default::default() });
    }

    fn pop(&mut self) {
        if let Some(s) = self.scopes.pop() {
            let mut unused: Vec<_> = s.vars.into_iter().filter(|(n, l)| !l.used && !l.silent && !n.starts_with('_')).collect();
            unused.sort_by_key(|(_, l)| l.span.start);
            for (n, l) in unused {
                self.report(
                    "unused-variable",
                    l.span,
                    // Onshape 3132 wording, info (onshape-cases 28 [D]).
                    format!("Variable {n} set but not used"),
                );
            }
        }
    }

    fn declare(&mut self, id: &Ident, is_const: bool, silent: bool, ty: Option<String>) {
        let scope = self.scopes.last_mut().expect("scope");
        scope.pending.remove(&id.name);
        if let Some(prev) = scope.vars.get(&id.name) {
            if !prev.silent || !silent {
                // Onshape 3132 wording (onshape-cases 28 [A]).
                let msg = format!("Variable {} already declared in this scope.", id.name);
                self.out.push(Finding::new("redeclared-variable", id.span, msg));
            }
        }
        let scope = self.scopes.last_mut().unwrap();
        scope.vars.insert(id.name.clone(), Local { span: id.span, is_const, used: false, silent, ty });
    }

    fn lookup_local(&mut self, name: &str) -> Option<&mut Local> {
        self.scopes.iter_mut().rev().find_map(|s| s.vars.get_mut(name))
    }

    fn local_visible(&self, name: &str) -> bool {
        self.scopes.iter().any(|s| s.vars.contains_key(name))
    }

    fn pending_decl(&self, name: &str) -> Option<Span> {
        self.scopes.iter().rev().find_map(|s| s.pending.get(name).copied())
    }

    /// Resolve a value reference.
    fn reference(&mut self, name: &str, span: Span) {
        if name.starts_with('@') {
            self.report("builtin-identifier", span, format!("`{name}`: identifiers prefixed with @ are reserved for the runtime"));
            return;
        }
        if let Some(l) = self.lookup_local(name) {
            l.used = true;
            return;
        }
        // A name declared later in this block, but also bound outside it (global or
        // std), refers to the outer binding here: the std library compiles e.g.
        // `const line = line(p, d);` (bridgingCurve.fs).
        let outer = self.model.globals.contains_key(name) || self.model.std_has(name);
        if !outer && self.pending_decl(name).is_some() {
            self.report(
                "use-before-declaration",
                span,
                // Onshape 3132 wording (onshape-cases 09 [C], 28 [B]).
                format!("Variable {name} not found. (used before its declaration in this scope)"),
            );
            return;
        }
        if self.model.globals.contains_key(name) {
            self.used_globals.insert(name.to_string());
            return;
        }
        if self.model.std_has(name) {
            return;
        }
        if self.model.opaque_imports {
            // Unresolved imports may export this name. Still report a name that is
            // a near miss of a known local or std symbol (likely a typo).
            // A near miss is a likely typo in any version: not version-sensitive.
            if let Some(c) = self.near_miss(name) {
                let msg = format!(
                    "Variable {name} not found. Did you mean `{c}`? (this file has unresolved imports, which might export `{name}`)"
                );
                self.unknown_name("unknown-identifier", span, name, msg, false, None);
            }
            return;
        }
        if self.annotation_hidden.contains(name) {
            self.report(
                "annotation-local-variable",
                span,
                format!(
                    "annotation value uses local `{name}`; the docs say annotation values do not have access to function local variables"
                ),
            );
            return;
        }
        let hint = if !self.model.std_visible && StdIndex::get().contains(name) {
            " (it is a Standard Library symbol: add `import(path : \"onshape/std/common.fs\", version : \"...\");` or the module that documents it)"
        } else {
            ""
        };
        if self.model.std_index_only() {
            if let Some(c) = self.near_miss(name) {
                self.unknown_name("unknown-identifier", span, name, format!("Variable {name} not found. Did you mean `{c}`?"), false, None);
                return;
            }
            // Doc-index-only mode: the std library exports undocumented symbols
            // too (corpus run: 3,112 false positives such as ErrorStringEnum), so
            // an unresolved name is only info here.
            let msg = format!("Variable {name} not found. ({NOT_IN_DOC_INDEX}; lint with the std-library source (--std) to resolve it)");
            self.unknown_name("unknown-identifier", span, name, msg, true, Some(fs_syntax::Severity::Info));
            return;
        }
        // Onshape 3132: yellow "Variable undefinedThing36 not found." (onshape-cases 28 [E]).
        let (hint, std) = match (hint.is_empty(), self.near_miss(name)) {
            (true, Some(c)) => (format!(" Did you mean `{c}`?"), false),
            _ => (hint.to_string(), self.model.std_visible),
        };
        self.unknown_name("unknown-identifier", span, name, format!("Variable {name} not found.{hint}"), std, None);
    }

    /// Report an unknown name (`unknown-identifier` / `unknown-type`), recording
    /// the name and whether it would be Standard Library API.
    fn unknown_name(&mut self, rule: &'static str, span: Span, name: &str, msg: String, std: bool, severity: Option<fs_syntax::Severity>) {
        let f = Finding::new(rule, span, msg).about(name).version_sensitive_if(std);
        self.out.push(match severity {
            Some(s) => f.with_severity(s),
            None => f,
        });
    }

    /// A visible local, module or std name within the near-miss distance of `name`.
    fn near_miss(&self, name: &str) -> Option<String> {
        let mut cands: Vec<&str> = self.scopes.iter().flat_map(|s| s.vars.keys().map(|k| k.as_str())).collect();
        cands.extend(self.model.globals.keys().map(|k| k.as_str()));
        if let Some(sc) = &self.model.std_scope {
            cands.extend(sc.keys().map(|k| k.as_str()));
        }
        if self.model.std_fallback || (self.model.std_scope.is_none() && self.model.std_visible) {
            cands.extend(StdIndex::get().names());
        }
        cands.sort_unstable();
        cands.dedup();
        crate::imports::near_miss(name, cands).map(|c| c.to_string())
    }

    fn type_ref(&mut self, t: &TypeRef) {
        match self.model.type_known(&t.name) {
            TypeStatus::Known => {
                self.used_globals.insert(t.name.clone());
            }
            TypeStatus::Opaque => {}
            TypeStatus::UnknownNamespace if self.model.any_unresolved() => {}
            TypeStatus::UnknownNamespace => {
                self.report("unknown-namespace", t.span, format!("`{}`: no namespaced import with that name", t.name))
            }
            // Onshape 3132: yellow "Expected type declaration vector." for the std
            // function `vector` used as a type; the code runs (check 15 [A]).
            TypeStatus::Unknown if self.names_value(&t.name) => {
                self.report("expected-type-declaration", t.span, format!("Expected type declaration {}.", t.name))
            }
            TypeStatus::Unknown if self.model.std_index_only() => {
                let msg = format!("unknown type `{}` ({NOT_IN_DOC_INDEX}; lint with --std to resolve it)", t.name);
                self.unknown_name("unknown-type", t.span, &t.name, msg, true, Some(fs_syntax::Severity::Info))
            }
            TypeStatus::Unknown => {
                let std = self.model.std_visible;
                self.unknown_name("unknown-type", t.span, &t.name, format!("unknown type `{}`", t.name), std, None)
            }
        }
    }

    // ---------------- items ----------------

    fn item(&mut self, item: &Item) {
        if let Some(a) = &item.annotation {
            self.annotation(a);
        }
        match &item.kind {
            ItemKind::Import(_) | ItemKind::Type(_) => {}
            ItemKind::Function(f) => self.sig(&f.sig, false),
            ItemKind::Operator(o) => self.sig(&o.sig, false),
            ItemKind::Predicate(p) => {
                self.push(true);
                self.params(&p.params);
                if let Some(pre) = &p.precondition {
                    self.predicate_block(pre);
                }
                self.predicate_block(&p.body);
                self.pop();
            }
            ItemKind::Enum(e) => {
                for m in &e.members {
                    if let Some(a) = &m.annotation {
                        self.annotation(a);
                    }
                }
            }
            ItemKind::Const(v) | ItemKind::Var(v) => {
                if let Some(t) = &v.ty {
                    self.type_ref(t);
                }
                if let Some(init) = &v.init {
                    self.push(true);
                    self.expr(init, true);
                    self.pop();
                }
            }
        }
    }

    fn annotation(&mut self, a: &Annotation) {
        // Annotation values "do not have access to function local variables".
        let saved = std::mem::take(&mut self.scopes);
        self.annotation_hidden = saved.iter().flat_map(|s| s.vars.keys().cloned()).collect();
        self.push(true);
        for e in &a.entries {
            if !matches!(e.key.kind, ExprKind::Str(_) | ExprKind::Ident(_)) {
                self.expr(&e.key, false);
            }
            self.expr(&e.value, false);
        }
        self.scopes.pop();
        self.scopes = saved;
        self.annotation_hidden.clear();
    }

    fn params(&mut self, params: &[Param]) {
        for p in params {
            if let Some(t) = &p.ty {
                self.type_ref(t);
            }
            self.declare(&p.name, false, true, p.ty.as_ref().map(|t| declared(&t.name)));
        }
    }

    fn sig(&mut self, sig: &FunctionSig, _lambda: bool) {
        self.push(true);
        self.params(&sig.params);
        if let Some(t) = &sig.returns {
            self.type_ref(t);
        }
        if let Some(pre) = &sig.precondition {
            self.predicate_block(pre);
        }
        self.returns.push(sig.returns.clone());
        self.block(&sig.body);
        self.check_fall_off(&sig.body);
        self.returns.pop();
        self.pop();
    }

    /// top-level.html (Functions): "If a function executes a return without a
    /// value or reaches the closing brace without returning, it returns
    /// undefined", and a return type constraint "triggers an error if a value
    /// that does not satisfy the type constraint is returned".
    fn check_return_value(&mut self, value: Option<&Expr>, span: Span) {
        let Some(Some(t)) = self.returns.last().cloned() else { return };
        let ty = match value {
            None => Some("undefined".to_string()),
            Some(e) => self.infer(e),
        };
        if !self.compatible(ty.as_deref(), Some(&t.name)) {
            let shown = ty.as_deref().map(base).unwrap_or("?").to_string();
            self.report("return-type-mismatch", span, format!("returns `{shown}`, which cannot satisfy the declared `returns {}`", t.name));
        }
    }

    fn check_fall_off(&mut self, body: &Block) {
        let Some(Some(t)) = self.returns.last().cloned() else { return };
        // Only when the body never returns a value: with value-returning paths,
        // whether the remaining paths are reachable is not statically known
        // (e.g. a final call that always throws).
        if !block_terminates(body) && !returns_value(body) && !self.compatible(Some("undefined"), Some(&t.name)) {
            let end = Span::new(body.span.end.saturating_sub(1), body.span.end);
            self.report(
                "return-type-mismatch",
                end,
                format!("can reach the end without returning (the result is undefined), but the declared type is `returns {}`", t.name),
            );
        }
    }

    fn predicate_block(&mut self, b: &Block) {
        self.predicate_depth += 1;
        self.block(b);
        self.predicate_depth -= 1;
    }

    // ---------------- statements ----------------

    fn block(&mut self, b: &Block) {
        self.push(false);
        // Record names declared directly in this block, for use-before-declaration.
        for s in &b.stmts {
            if let StmtKind::Var(v) | StmtKind::Const(v) = &s.kind {
                self.scopes.last_mut().unwrap().pending.entry(v.name.name.clone()).or_insert(v.name.span);
            }
        }
        let mut terminated = false;
        for s in &b.stmts {
            if terminated && !matches!(s.kind, StmtKind::Empty) {
                self.report("unreachable-code", s.span, "unreachable statement".into());
                terminated = false; // report once per block
            }
            self.stmt(s);
            if is_terminator(s) {
                terminated = true;
            }
        }
        self.pop();
    }

    fn cond(&mut self, e: &Expr) {
        if let Some(k) = literal_kind(e) {
            self.report(
                "non-boolean-condition",
                e.span,
                format!("condition is a {k} literal; a boolean is required (no implicit conversion)"),
            );
        } else if let Some(t) = self.infer(e) {
            // Statically known non-boolean type (declared parameter/variable type,
            // constant, documented return type).
            let t = base(&t);
            if t != "boolean" {
                self.report(
                    "non-boolean-condition",
                    e.span,
                    format!("condition has type `{t}`; a boolean is required (no implicit conversion)"),
                );
            }
        }
        self.expr(e, false);
    }

    fn stmt(&mut self, s: &Stmt) {
        if let Some(a) = &s.annotation {
            self.annotation(a);
        }
        match &s.kind {
            StmtKind::Var(v) | StmtKind::Const(v) => {
                let is_const = matches!(s.kind, StmtKind::Const(_));
                if self.predicate_depth > 0 {
                    // Onshape 3132: red, wording quoted (onshape-cases 04 [A]).
                    self.report(
                        "predicate-declaration",
                        v.name.span,
                        "Variable declarations are not allowed within predicates or preconditions.".into(),
                    );
                }
                if let Some(t) = &v.ty {
                    self.type_ref(t);
                }
                if let Some(init) = &v.init {
                    self.expr(init, false);
                }
                let ty =
                    v.ty.as_ref()
                        .map(|t| declared(&t.name))
                        // An unconstrained `var` may later hold any type, so only constants
                        // keep their initializer's inferred type.
                        .or_else(|| if is_const { v.init.as_ref().and_then(|e| self.infer(e)) } else { None });
                self.declare(&v.name, is_const, false, ty);
            }
            StmtKind::Expr(e) => {
                if self.predicate_depth == 0 {
                    // Any call or assignment inside (e.g. a `switch` whose selected
                    // entry calls a function) can have an effect.
                    let effect = has_effect(e);
                    if !effect {
                        self.report(
                            "expression-statement-no-effect",
                            e.span,
                            "expression statement has no effect (not a call or assignment)".into(),
                        );
                    }
                }
                self.expr(e, true);
            }
            StmtKind::Block(b) => self.block(b),
            StmtKind::If { cond, then, else_ } => {
                self.cond(cond);
                self.sub_stmt(then);
                if let Some(e) = else_ {
                    self.sub_stmt(e);
                }
            }
            StmtKind::For { init, cond, step, body } => {
                self.push(false);
                match init {
                    Some(ForInit::Var(v)) => {
                        if let Some(e) = &v.init {
                            self.expr(e, false);
                        }
                        // No predicate-declaration here: Onshape 3132 accepts a C-style
                        // `for` in a predicate (onshape-cases 04 [C]).
                        self.declare(&v.name, false, true, None);
                    }
                    Some(ForInit::Expr(e)) => {
                        self.for_header += 1;
                        self.expr(e, true);
                        self.for_header -= 1;
                    }
                    None => {}
                }
                if let Some(c) = cond {
                    self.cond(c);
                }
                if let Some(st) = step {
                    if !matches!(st.kind, ExprKind::Call { .. } | ExprKind::Assign { .. } | ExprKind::Pipe { .. }) {
                        // Onshape 3132: "no viable alternative at input 'i)'" (onshape-cases 30 [C]).
                        let text = fs_syntax::print::print_expr(st);
                        self.report(
                            "for-increment-form",
                            st.span,
                            format!("no viable alternative at input '{text})' (the for-loop step must be a call or an assignment)"),
                        );
                    }
                    self.for_header += 1;
                    self.expr(st, true);
                    self.for_header -= 1;
                }
                self.sub_stmt(body);
                self.pop();
            }
            StmtKind::ForIn { declared, key, value, iter, body } => {
                self.expr(iter, false);
                self.push(false);
                if *declared {
                    if let Some(k) = key {
                        self.declare(k, false, true, None);
                    }
                    self.declare(value, false, true, None);
                } else {
                    // "The var keyword may be omitted; then a previously-declared
                    // variable from the surrounding scope is used." (syntax.html).
                    // Predicates show `for (element in y)` creating the variable
                    // (top-level.html), so an unknown name is declared, not reported.
                    //
                    // Onshape 3132 does not create the variable: `for (element in y)`
                    // with no `element` in scope gives a yellow "Variable element not
                    // found or is not a variable." (onshape-cases 45). Mirrored as a
                    // warning; the name is then declared to avoid cascades.
                    for id in key.iter().chain(std::iter::once(value)) {
                        let is_var = self.lookup_local(&id.name).map(|l| !l.is_const);
                        match is_var {
                            Some(true) => self.reference(&id.name, id.span),
                            _ => {
                                self.report(
                                    "for-in-undeclared-variable",
                                    id.span,
                                    format!("Variable {} not found or is not a variable.", id.name),
                                );
                                if is_var.is_none() {
                                    self.declare(id, false, true, None);
                                }
                            }
                        }
                    }
                }
                self.sub_stmt(body);
                self.pop();
            }
            StmtKind::While { cond, body } => {
                self.cond(cond);
                self.sub_stmt(body);
            }
            StmtKind::Return(e) => {
                if let Some(e) = e {
                    self.expr(e, false);
                }
                if self.predicate_depth == 0 {
                    self.check_return_value(e.as_ref(), s.span);
                }
            }
            StmtKind::Throw(e) => {
                if let Some(e) = e {
                    self.expr(e, false);
                }
            }
            StmtKind::Try { body, catch, .. } => {
                self.block(body);
                if let Some(c) = catch {
                    self.push(false);
                    if let Some(p) = &c.param {
                        self.declare(p, false, true, None);
                    }
                    self.block(&c.body);
                    self.pop();
                }
            }
            StmtKind::Break | StmtKind::Continue | StmtKind::Empty => {}
        }
    }

    /// A statement in a nested position (if/loop body): its own scope.
    fn sub_stmt(&mut self, s: &Stmt) {
        if matches!(s.kind, StmtKind::Block(_)) {
            self.stmt(s);
        } else {
            self.push(false);
            self.stmt(s);
            self.pop();
        }
    }

    // ---------------- expressions ----------------

    fn root_ident(e: &Expr) -> Option<(&str, Span)> {
        match &e.kind {
            ExprKind::Ident(n) => Some((n, e.span)),
            ExprKind::Member { object, .. } | ExprKind::Index { object, .. } => Self::root_ident(object),
            ExprKind::Deref(o) | ExprKind::SafeDeref(o) | ExprKind::Paren(o) => Self::root_ident(o),
            _ => None,
        }
    }

    fn assign(&mut self, op: AssignOp, target: &Expr, value: &Expr) {
        if self.predicate_depth > 0 && self.for_header == 0 {
            // Onshape 3132: red, wording quoted (onshape-cases 04 [B]); not applied
            // inside a C-style for header (04 [C]).
            self.report(
                "predicate-side-effect",
                target.span,
                "Assignment statements are not allowed within predicates or preconditions.".into(),
            );
        }
        if let Some((name, span)) = Self::root_ident(target) {
            let is_box = matches!(target.kind, ExprKind::Deref(_) | ExprKind::SafeDeref(_));
            let local_const = self.lookup_local(name).map(|l| l.is_const);
            let is_const = match local_const {
                Some(c) => c,
                None => self.model.global_kind(name) == Some(GKind::Const),
            };
            // Writing through a box held in a constant mutates the box, not the constant.
            let through_box = is_box || !matches!(target.kind, ExprKind::Ident(_)) && Self::has_deref(target);
            if is_const && !through_box {
                // Onshape 3132: yellow "Cannot assign to constant c." (onshape-cases 28 [C]).
                self.report("assign-to-constant", span, format!("Cannot assign to constant {name}."));
            }
        }
        // A plain `x = v` does not read x; anything else does.
        match (&target.kind, op) {
            (ExprKind::Ident(n), AssignOp::Assign) => {
                if self.lookup_local(n).is_none() {
                    self.reference(n, target.span);
                }
            }
            _ => self.expr(target, false),
        }
        self.expr(value, false);
    }

    fn has_deref(e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Deref(_) | ExprKind::SafeDeref(_) => true,
            ExprKind::Member { object, .. } | ExprKind::Index { object, .. } => Self::has_deref(object),
            _ => false,
        }
    }

    /// Does `name` denote a value here: a visible local, or a module or std
    /// constant, variable, function or predicate (functions are constants in
    /// FeatureScript; Onshape rejects the std function `flip` as a bare map
    /// key, check 11)? Enum and type names are left out [unverified].
    fn names_value(&self, name: &str) -> bool {
        self.local_visible(name)
            || match self.model.global_kind(name) {
                Some(k) => matches!(k, GKind::Const | GKind::Var | GKind::Function | GKind::Predicate),
                None => self.model.std_kinds(name).iter().any(|k| matches!(k.as_str(), "const" | "function" | "predicate")),
            }
    }

    fn map_entries(&mut self, entries: &[MapEntry], check_shadow: bool) {
        let mut seen: HashMap<String, Span> = HashMap::new();
        for en in entries {
            match &en.key.kind {
                ExprKind::Ident(name) => {
                    // Onshape 3132 reports no "set but not used" for `var one = 1;
                    // { one : 5 }` (onshape-cases 30 [D]): the key counts as a use.
                    if check_shadow {
                        if let Some(l) = self.lookup_local(name) {
                            l.used = true;
                        }
                    }
                    if check_shadow && self.names_value(name) {
                        // Onshape 3132: red, the std function `flip` as a key (check 11).
                        self.report(
                            "map-key-shadows-variable",
                            en.key.span,
                            format!("Cannot use {name} as map key because there is a variable or constant with that name.  Use ({name}) or '{name}' to disambiguate."),
                        );
                    }
                }
                ExprKind::Str(_) | ExprKind::Number(_) => {}
                _ => self.expr(&en.key, false),
            }
            if let Some(k) = literal_key(&en.key) {
                if seen.insert(k.clone(), en.key.span).is_some() {
                    self.report("duplicate-map-key", en.key.span, format!("duplicate map key `{}`", k.trim_start_matches('#')));
                }
            }
            self.expr(&en.value, false);
        }
    }

    /// `stmt_root`: the expression is the whole of an expression statement /
    /// for-clause (where assignment is documented).
    fn expr(&mut self, e: &Expr, stmt_root: bool) {
        use ExprKind as K;
        match &e.kind {
            K::Number(_) | K::Str(_) | K::Bool(_) | K::Undefined => {}
            K::Ident(n) => self.reference(n, e.span),
            K::Qualified { namespace, name } => match self.model.namespaces.get(&namespace.name) {
                // An unresolved import may `export import` a namespaced module.
                None if self.model.any_unresolved() => {}
                None => {
                    self.report("unknown-namespace", namespace.span, format!("`{}::`: no namespaced import with that name", namespace.name))
                }
                Some(NsKind::Std) if !self.model.ns_has(&namespace.name, &name.name) => self.report_api(
                    "unknown-std-symbol",
                    name.span,
                    format!("`{}` is not a Standard Library symbol exported by `{}::`", name.name, namespace.name),
                    true,
                ),
                _ => {}
            },
            K::Array(items) => {
                for i in items {
                    self.expr(i, false);
                }
            }
            K::Map(entries) => self.map_entries(entries, true),
            K::Switch { scrutinee, cases } => {
                self.expr(scrutinee, false);
                self.map_entries(cases, false);
            }
            // `new box(value)`: `box` is part of the construct, not an identifier
            // (variables.html "Boxes"; type-tags.html "box").
            K::New(i) => match &i.kind {
                K::Call { callee, args } if matches!(&callee.kind, K::Ident(n) if n == "box") => {
                    for a in args {
                        self.expr(a, false);
                    }
                }
                // `new map()`: Onshape 3132 rejects it as a parse error (reported by
                // fs-syntax, onshape-cases 22 [E]); the name after `new` is not
                // resolved as an identifier.
                K::Call { args, .. } => {
                    for a in args {
                        self.expr(a, false);
                    }
                }
                _ => {}
            },
            K::Paren(i) | K::Deref(i) | K::SafeDeref(i) => self.expr(i, false),
            K::Unary { op, expr } => {
                if *op == UnaryOp::Not {
                    if let Some(k) = literal_kind(expr) {
                        self.report("non-boolean-condition", expr.span, format!("`!` applied to a {k} literal"));
                    }
                }
                self.expr(expr, false)
            }
            K::Binary { op, lhs, rhs } => {
                if matches!(op, BinaryOp::And | BinaryOp::Or) {
                    for side in [lhs, rhs] {
                        if let Some(k) = literal_kind(side) {
                            // Onshape 3132: yellow "Non-boolean operand" (onshape-cases 14).
                            self.report(
                                "non-boolean-condition",
                                side.span,
                                format!("Non-boolean operand (`{}` operand is a {k} literal)", op.symbol()),
                            );
                        }
                    }
                }
                self.expr(lhs, false);
                self.expr(rhs, false);
            }
            K::Assign { op, target, value } => {
                if !stmt_root {
                    // Onshape 3132: parse error "mismatched input '=' ..." for
                    // `if (b = true)` (onshape-cases 30 [F]).
                    self.report(
                        "assignment-in-expression",
                        e.span,
                        format!("mismatched input '{}' (assignment is a statement, not an expression)", op.symbol()),
                    );
                }
                self.assign(*op, target, value);
            }
            K::Ternary { cond, then, else_ } => {
                self.cond(cond);
                self.expr(then, false);
                self.expr(else_, false);
            }
            K::Is { expr, ty } => {
                self.expr(expr, false);
                self.type_ref(ty);
            }
            K::As { expr, ty } => {
                self.expr(expr, false);
                self.type_ref(ty);
                self.enum_cast(expr, ty);
            }
            K::Member { object, name, .. } => {
                if let K::Ident(obj) = &object.kind {
                    if !self.local_visible(obj) {
                        if let Some(members) = self.model.enum_members(obj) {
                            if !members.iter().any(|m| m == &name.name) {
                                let std = self.model.is_std_symbol(obj);
                                // Onshape 3132: yellow "Invalid enum access: BoundingType.SYMMETRIC"
                                // at the start of the member expression (check 11 [A]; cases 33 [A] [B]).
                                self.report_api("unknown-enum-member", e.span, format!("Invalid enum access: {obj}.{}", name.name), std);
                            }
                        }
                    }
                }
                self.expr(object, false);
            }
            K::Index { object, index, .. } => {
                self.expr(object, false);
                self.expr(index, false);
            }
            K::Call { callee, args } => {
                self.call(e.span, callee, args, None);
            }
            K::Pipe { receiver, call } => {
                if let K::Call { callee, args } = &call.kind {
                    if !matches!(callee.kind, K::Ident(_) | K::Qualified { .. }) {
                        // Onshape 3132: "mismatched input '->' expecting SEMI" (onshape-cases 22 [G]).
                        self.report(
                            "pipe-callee-not-identifier",
                            callee.span,
                            "mismatched input '->' expecting SEMI (in `x->f(...)` the function name must be an identifier)".into(),
                        );
                    }
                    self.expr(receiver, false);
                    self.call(call.span, callee, args, Some(receiver));
                } else {
                    self.expr(receiver, false);
                    self.expr(call, false);
                }
            }
            K::Lambda { params, returns, body } => {
                self.push(true);
                self.params(params);
                if let Some(t) = returns {
                    self.type_ref(t);
                }
                let saved = self.predicate_depth;
                self.predicate_depth = 0;
                self.returns.push(returns.clone());
                match &**body {
                    LambdaBody::Expr(x) => {
                        self.expr(x, false);
                        self.check_return_value(Some(x), x.span);
                    }
                    LambdaBody::Block(b) => {
                        self.block(b);
                        self.check_fall_off(b);
                    }
                }
                self.returns.pop();
                self.predicate_depth = saved;
                self.pop();
            }
            K::Function(sig) => {
                let saved = self.predicate_depth;
                self.predicate_depth = 0;
                self.sig(sig, true);
                self.predicate_depth = saved;
            }
            K::Try { expr, .. } => self.expr(expr, false),
        }
    }

    fn enum_cast(&mut self, expr: &Expr, ty: &TypeRef) {
        let Some(members) = self.model.enum_members(&ty.name) else { return };
        match &expr.kind {
            ExprKind::Str(s) if !members.iter().any(|m| m == s) => self.report(
                "invalid-enum-cast",
                expr.span,
                // Onshape 3132 wording (onshape-cases 33 [C]).
                format!("Type error: value \"{s}\" cannot be enum {}", ty.name),
            ),
            ExprKind::Number(_) | ExprKind::Bool(_) | ExprKind::Array(_) | ExprKind::Map(_) => {
                self.report("invalid-enum-cast", expr.span, format!("only strings can be tagged as enum `{}`", ty.name))
            }
            _ => {}
        }
    }

    // ---------------- calls (schema-driven) ----------------

    fn call(&mut self, span: Span, callee: &Expr, args: &[Expr], receiver: Option<&Expr>) {
        self.expr(callee, false);
        for a in args {
            self.expr(a, false);
        }
        let (name, ns) = match &callee.kind {
            ExprKind::Ident(n) => (n.as_str(), None),
            ExprKind::Qualified { namespace, name } if self.model.namespaces.get(&namespace.name) == Some(&NsKind::Std) => {
                (name.name.as_str(), Some(namespace.name.as_str()))
            }
            _ => return,
        };
        let std_only = ns.is_some();
        if !std_only && self.local_visible(name) {
            return; // calling a lambda held in a variable: no static signature
        }
        let all_args: Vec<&Expr> = receiver.into_iter().chain(args.iter()).collect();
        let n = all_args.len();
        let local: Vec<Vec<Option<String>>> =
            if std_only { vec![] } else { self.model.local_overloads(name).iter().map(|g| g.params.clone()).collect() };
        let (std, source): (Vec<&StdSymbol>, Vec<_>) = match ns {
            Some(ns) => self.model.ns_overloads(ns, name),
            None => (self.model.std_overloads(name), self.model.std_source_overloads(name)),
        };
        // Undocumented std callables are checked against the signatures declared
        // in the std copy (basis std-source), when one is loaded.
        let source_only = local.is_empty() && std.is_empty();
        if source_only && source.is_empty() {
            return;
        }
        let src_module = source.first().map(|s| s.module.clone()).unwrap_or_default();
        let mut sigs: Vec<(Vec<Option<String>>, Option<&StdSymbol>)> = local.into_iter().map(|p| (p, None)).collect();
        for s in &std {
            if let Some(p) = &s.params {
                sigs.push((p.iter().map(|p| p.ty.clone()).collect(), Some(*s)));
            }
        }
        // Overloads present in the std copy but missing from the docs exist
        // nonetheless; accept calls that match them (never reported against).
        let n_documented = sigs.len();
        for s in &source {
            let p = s.params.clone();
            if !sigs[..n_documented].iter().any(|(q, _)| *q == p) {
                sigs.push((p, None));
            }
        }
        let arity_ok: Vec<_> = sigs.iter().filter(|(p, _)| p.len() == n).collect();
        if arity_ok.is_empty() {
            let mut arities: Vec<usize> = sigs.iter().map(|(p, _)| p.len()).collect();
            arities.sort();
            arities.dedup();
            let doc = match std.first() {
                Some(s) => format!(" (documented at {})", s.url()),
                None if source_only => format!(" (std-source: {src_module})"),
                None => String::new(),
            };
            // Onshape 3132: yellow "Function twoArgs with 1 argument(s) not found"
            // (onshape-cases 31 [A] [C]).
            let f = Finding::new(
                "call-arity",
                span,
                format!(
                    "Function {name} with {n} argument(s) not found (overloads take {}){doc}",
                    arities.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(" or ")
                ),
            );
            // Not version-sensitive: Onshape still reports a removed std overload
            // at the file's old header, and the call throws (check 11b).
            self.out.push(if source_only { f.std_source() } else { f });
            return;
        }
        // Argument type constraints.
        let inferred: Vec<Option<String>> = all_args.iter().map(|a| self.infer(a)).collect();
        let satisfied: Vec<_> = arity_ok
            .iter()
            .filter(|(params, _)| params.iter().zip(&inferred).all(|(p, a)| self.compatible(a.as_deref(), p.as_deref())))
            .collect();
        if satisfied.is_empty() {
            // Name the first offending argument of the closest overload (fewest
            // incompatible arguments; documented order breaks ties).
            let mismatches = |params: &Vec<Option<String>>| {
                params.iter().zip(&inferred).filter(|(p, a)| !self.compatible(a.as_deref(), p.as_deref())).count()
            };
            let (params, sym) = *arity_ok.iter().min_by_key(|(p, _)| mismatches(p)).unwrap();
            let several = arity_ok.len() > 1;
            if let Some((i, (p, a))) =
                params.iter().zip(&inferred).enumerate().find(|(_, (p, a))| !self.compatible(a.as_deref(), p.as_deref()))
            {
                let doc = match sym {
                    Some(s) => format!(" (documented at {})", s.url()),
                    None if source_only => format!(" (std-source: {src_module})"),
                    None => String::new(),
                };
                let got = a.as_deref().map(base).unwrap_or("?");
                let want = p.as_deref().unwrap_or("?");
                // Onshape 3132 reports these only at runtime: "Call typed(string) does
                // not match typed(number)" (onshape-cases 31 [D]); "Call isLength(...,
                // AngleBoundSpec (map)) does not match isLength(<any>, LengthBoundSpec)"
                // (onshape-cases 37 [A] [B]).
                let show = |ts: Vec<String>| ts.join(", ");
                let call_types = show(inferred.iter().map(|t| t.as_deref().map(base).unwrap_or("<any>").to_string()).collect());
                let sig_types = show(params.iter().map(|t| t.as_deref().map(base).unwrap_or("<any>").to_string()).collect());
                let rule = if want.ends_with("BoundSpec") && got.ends_with("BoundSpec") { "bound-spec-kind" } else { "call-argument-type" };
                let closest = if several { " (closest overload)" } else { "" };
                let f = Finding::new(
                    rule,
                    all_args[i].span,
                    format!(
                        "Call {name}({call_types}) does not match {name}({sig_types}){closest}: argument {} is `{got}`, expected `is {want}`{doc}",
                        i + 1,
                    ),
                );
                self.out.push(if source_only { f.std_source() } else { f });
            }
            return;
        }
        // Definition-map fields: only when exactly one documented std overload matches.
        let std_matches: Vec<&StdSymbol> = satisfied.iter().filter_map(|(_, s)| *s).collect();
        if std_matches.len() == 1 && satisfied.len() == 1 {
            self.definition_fields(std_matches[0], &all_args);
        }
    }

    fn definition_fields(&mut self, sym: &StdSymbol, args: &[&Expr]) {
        let (Some(params), Some(fields)) = (&sym.params, &sym.fields) else { return };
        let graph = self.model.graph.clone();
        let facts = graph.as_deref().and_then(|g| g.field_facts(&sym.name));
        for (i, p) in params.iter().enumerate() {
            let Some(doc_fields) = fields.get(&p.name) else { continue };
            let Some(arg) = args.get(i) else { continue };
            let ExprKind::Map(entries) = &arg.kind else { continue };
            let mut present = HashSet::new();
            let mut all_literal = true;
            for en in entries {
                let Some(k) = literal_key(&en.key).filter(|k| !k.starts_with('#')) else {
                    all_literal = false;
                    continue;
                };
                present.insert(k.clone());
                match doc_fields.iter().find(|f| f.name == k) {
                    None if facts.is_some_and(|ff| ff.known.contains(&k)) => {}
                    None => {
                        // Did-you-mean against documented and std-source fields.
                        let mut cands: Vec<&str> = doc_fields.iter().map(|f| f.name.as_str()).collect();
                        if let Some(ff) = facts {
                            cands.extend(ff.known.iter().map(|s| s.as_str()));
                        }
                        cands.sort_unstable();
                        cands.dedup();
                        let near = crate::imports::near_miss(&k, cands);
                        let msg = match (near, facts) {
                            (Some(c), _) => format!("`{}` is not a field of `{}` for `{}`; did you mean `{c}`? ({})", k, p.name, sym.name, sym.url()),
                            (None, Some(ff)) => format!("`{}` is neither a documented field of `{}` for `{}` ({}) nor one the std source uses (std-source: {})", k, p.name, sym.name, sym.url(), ff.module),
                            (None, None) if graph.is_some() => format!("`{}` is not a documented field of `{}` for `{}` ({}; the docs list only some fields, and the std source hands the map to the runtime, so the field list cannot be confirmed)", k, p.name, sym.name, sym.url()),
                            (None, None) => format!("`{}` is not a documented field of `{}` for `{}` ({}; the docs list only some fields of some functions: lint with --std to check the std source)", k, p.name, sym.name, sym.url()),
                        };
                        let f = Finding::new("unknown-definition-field", en.key.span, msg);
                        // Without a std copy the documented field list may be partial:
                        // info unless it is a near miss of a known field.
                        let f = match (near, facts) {
                            (None, None) => f.with_severity(fs_syntax::Severity::Info),
                            (None, Some(_)) => f.std_source(),
                            _ => f,
                        };
                        self.out.push(f);
                    }
                    Some(f) => {
                        if let (Some(ft), Some(vt)) = (f.ty.as_deref().filter(|t| !t.is_empty()), self.infer(&en.value)) {
                            if !self.field_compatible(&vt, ft) {
                                self.report(
                                    "definition-field-type",
                                    en.value.span,
                                    format!(
                                        "field `{k}` of `{}` is documented as `{ft}`, value is `{}` ({})",
                                        sym.name,
                                        base(&vt),
                                        sym.url()
                                    ),
                                );
                            }
                        }
                    }
                }
            }
            if all_literal {
                for f in doc_fields.iter().filter(|f| f.requirement == "required") {
                    if !present.contains(&f.name) && !observed_optional(&sym.name, &f.name, &present) {
                        // Documented as required; a warning only when the std source's
                        // precondition requires it unconditionally, else info (the docs
                        // mark many fields required that the library treats as optional).
                        match facts {
                            Some(ff) if ff.required.contains(&f.name) => self.out.push(
                                Finding::new(
                                    "missing-definition-field",
                                    arg.span,
                                    format!(
                                        "`{}` requires field `{}` in `{}` ({}; its precondition checks it, std-source: {})",
                                        sym.name,
                                        f.name,
                                        p.name,
                                        sym.url(),
                                        ff.module
                                    ),
                                )
                                .std_source()
                                .with_severity(fs_syntax::Severity::Warning),
                            ),
                            Some(ff) if ff.optional.contains(&f.name) => {}
                            _ => {
                                let why = if graph.is_some() {
                                    "not confirmed by the std source"
                                } else {
                                    "lint with --std to check the std source"
                                };
                                self.report(
                                    "missing-definition-field",
                                    arg.span,
                                    format!("`{}` requires field `{}` in `{}` ({}; {why})", sym.name, f.name, p.name, sym.url()),
                                )
                            }
                        }
                    }
                }
                // "Required if `f` is `V`" fields whose condition is statically met.
                for f in doc_fields.iter().filter(|f| f.requirement == "conditional") {
                    if present.contains(&f.name) {
                        continue;
                    }
                    let Some(cond) = &f.condition else { continue };
                    let Some(clauses) = &cond.all else { continue };
                    if clauses.iter().all(|c| condition_met(entries, c) == Some(true)) {
                        self.report(
                            "missing-conditional-definition-field",
                            arg.span,
                            format!(
                                "`{}` requires field `{}` in `{}` here: documented as \"{}\" ({})",
                                sym.name,
                                f.name,
                                p.name,
                                cond.text,
                                sym.url()
                            ),
                        );
                    }
                }
            }
        }
    }

    /// Field types in the doc tables are free text ("Query", "ValueWithUnits",
    /// "boolean", "array of Query", "Vector or Line"...). Only compare when
    /// the documented type is a single known type name.
    fn field_compatible(&self, value_ty: &str, doc_ty: &str) -> bool {
        let single = doc_ty.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !single {
            return true;
        }
        if !(is_standard_type(doc_ty) || self.model.is_enum(doc_ty)) {
            // A documented custom type (Query, ValueWithUnits, ...) is satisfied only by a
            // value carrying that type tag (type-tags.html: `is` on a custom type checks the
            // tag). An untagged string/boolean/number literal type can never carry it;
            // anything else needs the typecheck itself, so it is skipped.
            return !matches!(value_ty, "string" | "boolean" | "number");
        }
        self.compatible(Some(value_ty), Some(doc_ty))
    }

    /// Can a value whose static type is `arg` satisfy `is param`?
    /// (https://cad.onshape.com/FsDoc/type-tags.html: one standard type plus at
    /// most one tag; `is` on a standard type checks the standard type, on a
    /// custom type checks the tag.)
    pub fn compatible(&self, arg: Option<&str>, param: Option<&str>) -> bool {
        let (Some(a), Some(p)) = (arg, param) else { return true };
        if let Some(a0) = a.strip_prefix('~') {
            // Declared standard type: the value may additionally carry any tag.
            return if is_standard_type(p) { a0 == p } else { true };
        }
        if a == p {
            return true;
        }
        let a_std = is_standard_type(a);
        let p_std = is_standard_type(p);
        let p_known_custom = !p_std && self.model.is_custom_type(p);
        let a_known_custom = !a_std && self.model.is_custom_type(a);
        match (a_std, p_std) {
            (true, true) => false,
            // Untagged value vs custom-type constraint: never satisfied.
            (true, false) => !p_known_custom,
            // Tagged value vs standard constraint: depends on the underlying standard type.
            (false, true) => {
                if self.model.is_enum(a) {
                    p == "string"
                } else {
                    true
                }
            }
            // Two different tags: a value has at most one tag.
            (false, false) => !(a_known_custom && p_known_custom),
        }
    }

    /// Conservative static type of an expression (a standard type or a tag).
    pub fn infer(&self, e: &Expr) -> Option<String> {
        self.infer_depth(e, 0)
    }

    fn infer_depth(&self, e: &Expr, depth: u32) -> Option<String> {
        if depth > 8 {
            return None;
        }
        use ExprKind as K;
        Some(match &e.kind {
            K::Number(_) => "number".into(),
            K::Str(_) => "string".into(),
            K::Bool(_) => "boolean".into(),
            K::Undefined => "undefined".into(),
            K::Array(_) => "array".into(),
            K::Map(_) => "map".into(),
            K::Function(_) | K::Lambda { .. } => "function".into(),
            K::New(_) => "box".into(),
            K::Is { .. } => "boolean".into(),
            K::Unary { op: UnaryOp::Not, .. } => "boolean".into(),
            K::Binary { op, .. } => match op {
                BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge | BinaryOp::And | BinaryOp::Or => {
                    "boolean".into()
                }
                BinaryOp::Concat => "string".into(),
                _ => return None,
            },
            K::As { ty, .. } => ty.name.clone(),
            K::Paren(i) => return self.infer_depth(i, depth + 1),
            K::Member { object, name, .. } => {
                if let K::Ident(obj) = &object.kind {
                    if !self.local_visible(obj) {
                        if let Some(m) = self.model.enum_members(obj) {
                            if m.contains(&name.name) {
                                return Some(obj.clone());
                            }
                        }
                    }
                }
                return None;
            }
            K::Ident(n) => {
                if let Some(l) = self.scopes.iter().rev().find_map(|s| s.vars.get(n)) {
                    return l.ty.clone();
                }
                if let Some(g) = self.model.global(n) {
                    return match g.kind {
                        GKind::Const => g.decl_ty.as_deref().map(declared).or_else(|| g.init.and_then(|i| self.infer_depth(i, depth + 1))),
                        GKind::Function | GKind::Predicate => Some("function".into()),
                        GKind::Enum => Some("map".into()),
                        _ => None,
                    };
                }
                return self.model.std_const_type(n);
            }
            K::Call { callee, .. } => {
                if let K::Ident(n) = &callee.kind {
                    if self.local_visible(n) || !self.model.local_overloads(n).is_empty() {
                        return None;
                    }
                    let std = self.model.std_overloads(n);
                    let rets: HashSet<_> = std.iter().map(|s| s.returns.clone()).collect();
                    if rets.len() == 1 {
                        let r = rets.into_iter().next().unwrap()?;
                        if r.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                            return Some(declared(&r));
                        }
                    }
                }
                return None;
            }
            _ => return None,
        })
    }
}

/// Evaluate one documented "Required if" clause against a map literal:
/// `Some(true/false)` when the controlling field is present with a literal
/// enum member (`Enum.MEMBER`) or boolean, `None` when it cannot be decided.
fn condition_met(entries: &[MapEntry], c: &crate::stdlib::StdClause) -> Option<bool> {
    let en = entries.iter().find(|e| literal_key(&e.key).as_deref() == Some(c.field.as_str()))?;
    let actual = match &en.value.kind {
        ExprKind::Bool(b) => b.to_string(),
        ExprKind::Member { object, name, .. } if matches!(object.kind, ExprKind::Ident(_)) => name.name.clone(),
        _ => return None,
    };
    let hit = c.values.iter().any(|v| v.rsplit('.').next() == Some(actual.as_str()));
    Some(hit != c.negated)
}

/// Type from a declaration (`is T`, `returns T`): a standard type there only
/// bounds the value's standard type; the value may still carry a type tag
/// (type-tags.html). Marked with a leading `~`; see [`base`].
fn declared(t: &str) -> String {
    if is_standard_type(t) {
        format!("~{t}")
    } else {
        t.to_string()
    }
}

/// Strip the `~` "declared standard type" marker for display / comparison.
pub fn base(t: &str) -> &str {
    t.strip_prefix('~').unwrap_or(t)
}

fn has_effect(e: &Expr) -> bool {
    struct V(bool);
    impl fs_syntax::visit::Visitor<'_> for V {
        fn visit_expr(&mut self, e: &Expr) {
            if self.0 {
                return;
            }
            match &e.kind {
                ExprKind::Call { .. } | ExprKind::Assign { .. } | ExprKind::Pipe { .. } | ExprKind::Try { .. } => self.0 = true,
                ExprKind::Function(_) | ExprKind::Lambda { .. } => {}
                _ => fs_syntax::visit::walk_expr(self, e),
            }
        }
    }
    let mut v = V(false);
    fs_syntax::visit::Visitor::visit_expr(&mut v, e);
    v.0
}

/// Conservatively: does control certainly not fall off the end of `b`?
/// Loops and `try` are assumed to terminate (no report).
fn block_terminates(b: &Block) -> bool {
    b.stmts.last().is_some_and(stmt_terminates)
}

fn stmt_terminates(s: &Stmt) -> bool {
    match &s.kind {
        StmtKind::Return(_) | StmtKind::Throw(_) => true,
        StmtKind::Block(b) => block_terminates(b),
        StmtKind::If { then, else_, .. } => else_.as_ref().is_some_and(|e| stmt_terminates(then) && stmt_terminates(e)),
        StmtKind::While { .. } | StmtKind::For { .. } | StmtKind::ForIn { .. } | StmtKind::Try { .. } => true,
        _ => false,
    }
}

/// Does `b` contain `return <expr>;` (outside nested functions)?
fn returns_value(b: &Block) -> bool {
    struct V(bool);
    impl fs_syntax::visit::Visitor<'_> for V {
        fn visit_stmt(&mut self, s: &Stmt) {
            if let StmtKind::Return(Some(_)) = &s.kind {
                self.0 = true;
            }
            fs_syntax::visit::walk_stmt(self, s);
        }
        fn visit_expr(&mut self, _e: &Expr) {}
    }
    let mut v = V(false);
    for s in &b.stmts {
        fs_syntax::visit::Visitor::visit_stmt(&mut v, s);
    }
    v.0
}
