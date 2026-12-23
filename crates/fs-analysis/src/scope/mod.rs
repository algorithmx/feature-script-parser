//! Scope resolution and the AST rules that depend on it.
//!
//! Scoping follows <https://cad.onshape.com/FsDoc/variables.html> (Statement
//! blocks): "A statement block defines a variable scope. Variables and
//! constants are only visible inside the scope where they are defined."
//! Top-level declarations are visible throughout the module
//! (<https://cad.onshape.com/FsDoc/top-level.html)>; std-library symbols are
//! visible when an `onshape/std/...` module is imported. Because the docs do
//! not say which module re-exports what, any std import makes every
//! documented std symbol visible (documented limitation).

use crate::facts_ir::{CallGraph, FeatureFacts, PreconditionFacts};
use crate::model::{GKind, ModuleModel, NsKind, TypeStatus};
use crate::stdlib::StdIndex;
use crate::units::ExprDim;
use crate::Finding;
use fs_syntax::ast::*;
use fs_syntax::Span;
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};

mod calls;
mod dims;
mod flow;

pub use calls::base;
pub(crate) use calls::declared;
pub use calls::StaticType;
use calls::{decl_ty_dim, Rel};
use dims::FunctionDimSummaries;
use dims::SummaryCx;
use flow::{assigned_names, block_terminates, has_effect, is_terminator, may_exit, returns_value};

#[derive(Debug, Clone)]
struct Local {
    span: Span,
    is_const: bool,
    used: bool,
    /// Parameters and loop variables are not reported as unused.
    silent: bool,
    ty: Option<String>,
    /// Its dimension where the analysis can tell: a declared one, or the one
    /// its initializer or the last assignment before a read gave it.
    dim: Option<ExprDim>,
    /// The parameters of the function being read whose values it holds.
    sym: BTreeSet<Rel>,
    /// Assigned since it was declared.
    reassigned: bool,
}

impl Local {
    /// The type of a read of the variable. A nested function may run after any
    /// assignment, so the dimension of a variable of the function that encloses
    /// it is used only where nothing ever assigns it.
    fn value_type(&self, outer: bool, name: &str, assigned: &HashSet<String>) -> StaticType {
        let known = !outer || self.is_const || !(self.reassigned || assigned.contains(name));
        let sym = if known { self.sym.clone() } else { BTreeSet::new() };
        StaticType { sym, ..StaticType::named(self.ty.clone()).with_dim(self.dim.filter(|_| known)) }
    }
}

#[derive(Debug, Default)]
struct Scope {
    vars: HashMap<String, Local>,
    /// Names declared later in this block (for use-before-declaration).
    pending: HashMap<String, Span>,
    /// Where Onshape 3132 shows "Variable x set but not used" for a variable of
    /// this scope: at the scope's block, not at the variable (check 28b) -- the
    /// `{` of a block, of a precondition, of a function literal's body; the
    /// declaration of a named function; the `for` of a loop; the `try` of a
    /// catch. `None`: the scope's variables are never reported.
    report: Option<Span>,
}

/// The first character at `span`'s start.
fn at(span: Span) -> Span {
    Span::new(span.start, span.start.saturating_add(1))
}

/// Why a name may be unknown in doc-index-only mode (no std source loaded).
const NOT_IN_DOC_INDEX: &str = "not in the Standard Library documentation index";

pub struct Resolver<'m, 'a> {
    model: &'m ModuleModel<'a>,
    scopes: Vec<Scope>,
    out: &'m mut Vec<Finding>,
    /// The innermost predicate-like context (predicate body or precondition),
    /// `None` in ordinary code.
    pred_ctx: Option<PredCtx>,
    /// Signature spans of `defineFeature` functions (their precondition is a
    /// feature precondition).
    feature_sigs: HashSet<(u32, u32)>,
    /// Inside a C-style `for (init; cond; step)` header: Onshape 3132 does not
    /// apply the predicate declaration/assignment restriction there (onshape-cases 04 \[C]).
    for_header: usize,
    /// Top-level names referenced anywhere (for unused-declaration).
    pub used_globals: HashSet<String>,
    /// Locals hidden while resolving an annotation value.
    annotation_hidden: HashSet<String>,
    /// `returns T` of the enclosing subroutines/lambdas (innermost last).
    returns: Vec<Option<TypeRef>>,
    /// Non-zero while a call's callee expression is being resolved: an unknown
    /// callee is not reported as a likely-undeclared variable (an unresolved
    /// import may provide the function, and Onshape words that case
    /// differently).
    callee_depth: usize,
    /// Argument count of the callee being resolved, the receiver of a pipe
    /// call included (Onshape 3132 words an unknown callee "Function f with N
    /// argument(s) not found": checks 19, 24b, 42b).
    callee_arity: Option<usize>,
    /// Where the callee being resolved is reported: the start of the whole pipe
    /// expression for `x->f(1)` (Onshape 3132 puts both markers there,
    /// check 24b \[F]).
    callee_span: Option<Span>,
    /// Non-zero inside a function body, a lambda body or a precondition block.
    /// Onshape 3132 shows an unknown type there as a warning, and as an error
    /// in a signature and at module level (check 42b).
    body_depth: usize,
    /// Resolving code that runs at module load (a top-level constant
    /// initializer, with a feature's default map): Onshape 3132 shows an
    /// unknown name there as an error, and as a warning inside bodies,
    /// preconditions and annotations (checks 24, 24b, 24c, 24d).
    eager: bool,
    /// Non-zero inside a loop body; a lambda body is outside every loop
    /// (Onshape 3132: a `break` there is "not inside a loop", check 02d).
    loop_depth: usize,
    facts: &'m PreconditionFacts<'a>,
    graph: &'m CallGraph<'m, 'a>,
    /// What the module's functions require of their arguments, and return.
    dims: &'m FunctionDimSummaries,
    /// The names assigned anywhere in the module.
    assigned: &'m HashSet<String>,
    /// Where the scopes of the functions being read begin, innermost last: a
    /// variable in a scope before the last one belongs to an enclosing function.
    functions: Vec<usize>,
    /// The parameters of the feature whose function is being read, and the
    /// scope holding the parameter the definition comes in.
    def_facts: Option<(&'m FeatureFacts<'a>, usize)>,
    /// Set while a function is read for what its body requires of its parameters.
    summary: Option<RefCell<SummaryCx>>,
    /// Every assignment to a variable, with the scope it is declared in and
    /// what the variable was before: a sibling branch is read from what the
    /// variable was, and after the construct nothing is known of it.
    flow_writes: Vec<FlowWrite>,
}

impl<'m, 'a> Resolver<'m, 'a> {
    fn new(
        model: &'m ModuleModel<'a>,
        facts: &'m PreconditionFacts<'a>,
        graph: &'m CallGraph<'m, 'a>,
        dims: &'m FunctionDimSummaries,
        assigned: &'m HashSet<String>,
        feature_sigs: &HashSet<(u32, u32)>,
        out: &'m mut Vec<Finding>,
    ) -> Self {
        Self {
            model,
            facts,
            graph,
            dims,
            assigned,
            functions: Vec::new(),
            def_facts: None,
            summary: None,
            flow_writes: Vec::new(),
            scopes: Vec::new(),
            out,
            pred_ctx: None,
            feature_sigs: feature_sigs.clone(),
            for_header: 0,
            used_globals: HashSet::new(),
            annotation_hidden: HashSet::new(),
            returns: Vec::new(),
            callee_depth: 0,
            callee_arity: None,
            callee_span: None,
            body_depth: 0,
            eager: false,
            loop_depth: 0,
        }
    }
}

/// Where predicate semantics apply, and which restrictions Onshape 3132 enforces there.
#[derive(Clone, Copy, PartialEq)]
enum PredCtx {
    /// A `predicate` body: `var`/`const` and assignments are red errors (onshape-cases 04 \[A] \[B]), and so is `return` (check 58b).
    Predicate,
    /// A function precondition: `const` is accepted and works (check 03 \[A]);
    /// `var` and assignments are reported as in predicates [unverified], and
    /// `return` as in a predicate.
    FunctionPrecondition,
    /// A `defineFeature` precondition: declarations and assignments are reported
    /// by the feature pass with Onshape's wording (check 02), not here.
    FeaturePrecondition,
}

impl PredCtx {
    fn forbids_declaration(self, is_const: bool) -> bool {
        match self {
            PredCtx::Predicate => true,
            PredCtx::FunctionPrecondition => !is_const,
            PredCtx::FeaturePrecondition => false,
        }
    }
    fn forbids_assignment(self) -> bool {
        self != PredCtx::FeaturePrecondition
    }
    fn forbids_return(self) -> bool {
        self != PredCtx::FeaturePrecondition
    }
}

/// Walk the module. What its functions require of their arguments is read
/// before the walk, since a call is checked against it; only this pass reads
/// it (`dims::FunctionDimSummaries`).
pub fn check(module: &Module, model: &ModuleModel, facts: &PreconditionFacts, graph: &CallGraph, out: &mut Vec<Finding>) {
    let assigned = assigned_names(module);
    let dims = FunctionDimSummaries::build(graph, facts, &assigned);
    let mut r = Resolver::new(model, facts, graph, &dims, &assigned, &crate::ast_util::feature_sig_spans(module), out);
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
        let kind = match &item.kind {
            ItemKind::Function(_) => Some(GKind::Function),
            ItemKind::Predicate(_) => Some(GKind::Predicate),
            ItemKind::Const(_) | ItemKind::Var(_) => Some(GKind::Const),
            ItemKind::Enum(_) => Some(GKind::Enum),
            ItemKind::Type(_) => Some(GKind::Type),
            _ => None,
        };
        // A declaration that duplicates an imported symbol is unused to Onshape
        // though its name is referenced: every reference goes to the import
        // (check 54a).
        let duplicates_import = kind.is_some_and(|kind| model.duplicates_import(kind, name));
        if matches!(item.kind, ItemKind::Operator(_)) || (used.contains(name) && !duplicates_import) {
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
        // Onshape 3132: yellow "Unused declaration: X" on every non-exported
        // top-level constant, function, predicate, enum and type that nothing
        // in the module references (check 26; onshape-cases 08, 40 for
        // `defineFeature` constants). The earlier "silent for unused plain
        // constants" (cases 21 [K], 25 [F], 27, 36 [F]) came from files with
        // red parse errors, which suppress every semantic marker.
        r.out.push(Finding::new("unused-declaration", span, format!("Unused declaration: {name}")));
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

/// An assignment: the variable, the scope it is declared in, and what the
/// variable was before it.
#[derive(Debug, Clone)]
struct FlowWrite {
    name: String,
    scope: usize,
    dim: Option<ExprDim>,
    sym: BTreeSet<Rel>,
}

impl Resolver<'_, '_> {
    fn report(&mut self, rule: &'static str, span: Span, msg: String) {
        self.out.push(Finding::new(rule, span, msg));
    }

    /// Do the statements being read surely run when the function is called?
    fn must(&self) -> bool {
        self.summary.as_ref().is_none_or(|context| context.borrow().must)
    }

    fn set_must(&self, must: bool) {
        if let Some(context) = &self.summary {
            context.borrow_mut().must = must;
        }
    }

    /// The first scope of the function being read.
    fn function_base(&self) -> usize {
        self.functions.last().copied().unwrap_or(0)
    }

    /// The scope just pushed is a function's own: the functions nested in its
    /// body read the variables of the enclosing ones.
    fn enter_function(&mut self) {
        self.functions.push(self.scopes.len().saturating_sub(1));
    }

    fn leave_function(&mut self) {
        self.functions.pop();
    }

    /// Code that may not run: the right side of `&&` or `||`, a branch of a
    /// conditional expression, what a `try` guards.
    fn may_not_run(&mut self, f: impl FnOnce(&mut Self)) {
        let must = self.must();
        self.set_must(false);
        f(self);
        self.set_must(must);
    }

    /// A construct whose parts may not run, or may not run to the end: a
    /// variable declared outside it that it assigns is not known after it, and
    /// what follows it surely runs only when none of its parts exits.
    fn branched(&mut self, exits: bool, f: impl FnOnce(&mut Self)) {
        let (mark, outer, must) = (self.flow_writes.len(), self.scopes.len(), self.must());
        self.set_must(false);
        f(self);
        self.set_must(must && !exits);
        self.poison_since(mark, outer);
    }

    /// One branch of a statement among others: a variable declared outside it
    /// that it assigns is, for the branches read after it, what it was before.
    fn sub_branch(&mut self, s: &Stmt) {
        let (mark, outer) = (self.flow_writes.len(), self.scopes.len());
        self.sub_stmt(s);
        let written: Vec<FlowWrite> = self.flow_writes.get(mark..).map_or_else(Vec::new, |writes| writes.iter().rev().cloned().collect());
        let mut undone: Vec<String> = Vec::new();
        for write in written {
            if write.scope < outer && !undone.contains(&write.name) {
                undone.push(write.name.clone());
                if let Some(l) = self.lookup_local(&write.name) {
                    l.dim = write.dim;
                    l.sym = write.sym;
                }
            }
        }
    }

    /// The variables a construct assigned: one declared outside it holds
    /// something else from there on.
    fn poison_since(&mut self, mark: usize, outer: usize) {
        let written: Vec<String> = self.flow_writes.drain(mark..).filter(|write| write.scope < outer).map(|write| write.name).collect();
        for name in written {
            if let Some(l) = self.lookup_local(&name) {
                l.dim = None;
                l.sym.clear();
            }
        }
    }

    /// From here on the variable holds what `value` held. A plain assignment
    /// gives it the value's dimension; `+=` and `-=` keep its own where the two
    /// add up, as `*=` and `/=` do where they multiply; a part of it replaced,
    /// or another compound assignment, leaves its dimension unknown.
    fn flows_to(&mut self, name: &str, target: &Expr, op: AssignOp, value: &StaticType) {
        let Some(scope) = self.scopes.iter().rposition(|s| s.vars.contains_key(name)) else { return };
        let Some(before) = self.lookup_local(name).filter(|l| !l.is_const).map(|l| (l.dim, l.sym.clone())) else { return };
        self.flow_writes.push(FlowWrite { name: name.to_string(), scope, dim: before.0, sym: before.1 });
        let Some(l) = self.lookup_local(name) else { return };
        l.reassigned = true;
        let whole = matches!(target.kind, ExprKind::Ident(_));
        l.dim = match (whole, op) {
            (true, AssignOp::Assign) => value.dim,
            (true, AssignOp::Add | AssignOp::Sub) => {
                l.dim.zip(value.dim).and_then(|(l, r)| crate::units::combine_add_sub(l, r).ok().flatten())
            }
            (true, AssignOp::Mul) => l.dim.zip(value.dim).and_then(|(l, r)| crate::units::combine_mul(l, r)),
            (true, AssignOp::Div) => l.dim.zip(value.dim).and_then(|(l, r)| crate::units::combine_div(l, r)),
            _ => None,
        };
        l.sym = if whole && op == AssignOp::Assign { value.sym.clone() } else { BTreeSet::new() };
    }

    /// The variable holds an element of something unknown from here on.
    fn holds_unknown(&mut self, name: &str) {
        let Some(scope) = self.scopes.iter().rposition(|s| s.vars.contains_key(name)) else { return };
        let Some(before) = self.lookup_local(name).filter(|l| !l.is_const).map(|l| (l.dim, l.sym.clone())) else { return };
        self.flow_writes.push(FlowWrite { name: name.to_string(), scope, dim: before.0, sym: before.1 });
        if let Some(l) = self.lookup_local(name) {
            l.reassigned = true;
            l.dim = None;
            l.sym.clear();
        }
    }

    /// What a `return` gives, for the summary of the function being read.
    fn returned(&self, value: Option<&Expr>) {
        let Some(context) = &self.summary else { return };
        let t = value.map(|e| self.infer_type(e)).unwrap_or_default();
        let mut syms = t.sym.iter();
        let parameter = match (syms.next(), syms.next()) {
            (Some(Rel::Same(i)), None) => Some(*i),
            _ => None,
        };
        context.borrow_mut().returns.push((t.dim, parameter));
    }

    /// Severity by context for the rules Onshape 3132 colours by where the code
    /// runs: an error where it runs at module load, the registry's severity (a
    /// warning) inside bodies, preconditions and annotations (checks 24, 24d,
    /// 42b). A later `apply_version_policy` may still lower it.
    fn by_context(&self, rule: &'static str, module_level: bool) -> fs_syntax::Severity {
        if module_level {
            fs_syntax::Severity::Error
        } else {
            crate::rules::rule(rule).map_or(fs_syntax::Severity::Warning, |r| r.severity)
        }
    }

    // ---------------- scopes ----------------

    fn push(&mut self) {
        self.scopes.push(Scope { vars: HashMap::new(), pending: HashMap::new(), report: None });
    }

    /// A scope whose unused variables Onshape 3132 shows at `report`.
    fn push_at(&mut self, report: Span) {
        self.scopes.push(Scope { vars: HashMap::new(), pending: HashMap::new(), report: Some(report) });
    }

    fn pop(&mut self) {
        if let Some(s) = self.scopes.pop() {
            let report = s.report;
            // A `const` is not reported (check 28b [H]).
            let mut unused: Vec<_> =
                s.vars.into_iter().filter(|(n, l)| !l.used && !l.silent && !l.is_const && !n.starts_with('_')).collect();
            unused.sort_by_key(|(_, l)| l.span.start);
            for (n, l) in unused {
                self.report(
                    "unused-variable",
                    // Onshape 3132 puts the info at the scope's owner (check 28b).
                    report.unwrap_or(l.span),
                    // Onshape 3132 wording, info (onshape-cases 28 [D]).
                    format!("Variable {n} set but not used"),
                );
            }
        }
    }

    fn declare(&mut self, id: &Ident, is_const: bool, silent: bool, ty: Option<String>) {
        self.declare_with_dim(id, is_const, silent, ty, None, BTreeSet::new());
    }

    fn declare_with_dim(&mut self, id: &Ident, is_const: bool, silent: bool, ty: Option<String>, dim: Option<ExprDim>, sym: BTreeSet<Rel>) {
        let Some(scope) = self.scopes.last_mut() else { return };
        scope.pending.remove(&id.name);
        if let Some(prev) = scope.vars.get(&id.name) {
            if !prev.silent || !silent {
                // Onshape 3132 wording (onshape-cases 28 [A]).
                let msg = format!("Variable {} already declared in this scope.", id.name);
                self.out.push(Finding::new("redeclared-variable", id.span, msg));
            }
        }
        let Some(scope) = self.scopes.last_mut() else { return };
        scope.vars.insert(id.name.clone(), Local { span: id.span, is_const, used: false, silent, ty, dim, sym, reassigned: false });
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

    /// Resolve a value reference. `must_exist` marks a name that has to be a
    /// variable here (the bare target of an assignment): the unresolved-import
    /// relaxation is skipped for it, because an import cannot provide a variable
    /// (top-level `var` is invalid, so imports export constants, functions and
    /// types only). Everything else — the near-miss hint, the doc-index-only
    /// severity, version sensitivity — is the same as for a read.
    fn reference(&mut self, name: &str, span: Span, must_exist: bool) {
        let span = self.callee_span.unwrap_or(span);
        // Onshape 3132 words an unknown callee "Function f with 1 argument(s)
        // not found" and an unknown value "Variable x not found." (check 19).
        let arity = self.callee_arity;
        let head = |n: &str| match arity {
            Some(k) => format!("Function {n} with {k} argument(s) not found"),
            None => format!("Variable {n} not found."),
        };
        let callee = arity.is_some();
        if name.starts_with('@') {
            self.report("builtin-identifier", span, format!("`{name}`: identifiers prefixed with @ are reserved for the runtime"));
            return;
        }
        if let Some(l) = self.lookup_local(name) {
            l.used = true;
            return;
        }
        // The value of an import of an element that is no Feature Studio (an image).
        if self.model.is_element_import(name) {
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
        if self.model.opaque_imports && !must_exist {
            // Unresolved imports may export this name. Still report a name that is
            // a near miss of a known local or std symbol (likely a typo).
            // A near miss is a likely typo in any version: not version-sensitive.
            if let Some(c) = self.near_miss(name) {
                let mut msg = head(name);
                if callee {
                    msg.push('.');
                }
                msg.push_str(&format!(" Did you mean `{c}`? (this file has unresolved imports, which might export `{name}`)"));
                self.unknown_name("unknown-identifier", span, name, msg, false, None);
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
            // A lowercase name that is not a call and that no resolved import
            // supplies looks like an undeclared local variable (constants are
            // ALL_CAPS by convention). Unlike a callee or an ALL_CAPS name, an
            // import cannot plausibly provide it as a variable... except that
            // one of the unresolved imports still might, so they are named in
            // the message. Onshape's wording (check 19); not version-sensitive
            // (same reasoning as the near-miss case). The relaxation is the
            // linter's own: Onshape reports every undeclared name even when an
            // import is not found (check 19b).
            let lowercase = name.chars().next().is_some_and(|c| c.is_ascii_lowercase() || c == '_');
            let all_caps = name.chars().filter(|c| c.is_ascii_alphabetic()).all(|c| c.is_ascii_uppercase());
            if lowercase && !all_caps && self.callee_depth == 0 && !self.model.from_local_import(name) {
                let paths: Vec<&str> = self.model.unresolved_imports.iter().map(|u| u.path.as_str()).collect();
                let via = if paths.is_empty() {
                    String::new()
                } else {
                    format!(" (the unresolved imports `{}` might export it)", paths.join("`, `"))
                };
                // `.about(name)`: on a file with syntax errors the finding is
                // dropped when the text declares the name somewhere (a lost
                // statement may have been the declaration), as for unknown-identifier.
                self.out.push(
                    Finding::new(
                        "likely-undeclared-variable",
                        span,
                        format!("Variable {name} not found. It looks like an undeclared local variable{via}"),
                    )
                    .about(name),
                );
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
            // The linter's own hint follows Onshape's text: after its sentence
            // end, which a callee's wording lacks (as below).
            let with_hint = |hint: &str| {
                let mut msg = head(name);
                if callee {
                    msg.push('.');
                }
                msg.push_str(hint);
                msg
            };
            if let Some(c) = self.near_miss(name) {
                self.unknown_name("unknown-identifier", span, name, with_hint(&format!(" Did you mean `{c}`?")), false, None);
                return;
            }
            // Doc-index-only mode: the std library exports undocumented symbols
            // too (corpus run: 3,112 false positives such as ErrorStringEnum), so
            // an unresolved name is only info here.
            let msg = with_hint(&format!(" ({NOT_IN_DOC_INDEX}; lint with the std-library source (--std) to resolve it)"));
            self.unknown_name("unknown-identifier", span, name, msg, true, Some(fs_syntax::Severity::Info));
            return;
        }
        // Onshape 3132: yellow "Variable undefinedThing36 not found." inside a
        // function body (onshape-cases 28 [E]), red at module level (check 24).
        // Onshape suggests nothing for a near miss (checks 19 [D], 24b [J] [K]):
        // the hint is the linter's own, appended after Onshape's text.
        let (hint, std) = match (hint.is_empty(), self.near_miss(name)) {
            (true, Some(c)) => (format!(" Did you mean `{c}`?"), false),
            _ => (hint.to_string(), self.model.std_visible),
        };
        let mut msg = head(name);
        if !hint.is_empty() {
            if callee {
                msg.push('.');
            }
            msg.push_str(&hint);
        }
        self.unknown_name("unknown-identifier", span, name, msg, std, None);
    }

    /// Report an unknown name (`unknown-identifier` / `unknown-type`), recording
    /// the name and whether it would be Standard Library API. `severity`
    /// overrides the context rule of [`Self::by_context`].
    fn unknown_name(&mut self, rule: &'static str, span: Span, name: &str, msg: String, std: bool, severity: Option<fs_syntax::Severity>) {
        let module_level = if rule == "unknown-type" { self.body_depth == 0 } else { self.eager };
        let severity = severity.unwrap_or_else(|| self.by_context(rule, module_level));
        let mut f = Finding::new(rule, span, msg).about(name).version_sensitive_if(std).with_severity(severity);
        // A std name whose removal a version search recorded keeps its severity from that version on.
        if std {
            f.since = crate::facts::OnshapeFacts::get().removed_std_version(name);
        }
        self.out.push(f);
    }

    /// An unknown name through a namespace: Onshape 3132 has no message of its
    /// own for the namespace, it reports the call as an unknown callee
    /// "Function Std::f with 0 argument(s) not found" (check 42b). The value
    /// form is by analogy: not observed.
    fn unknown_qualified(&mut self, rule: &'static str, span: Span, ns: &str, name: &str, std: bool) {
        let text = match self.callee_arity {
            Some(k) => format!("Function {ns}::{name} with {k} argument(s) not found"),
            None => format!("Variable {ns}::{name} not found."),
        };
        let f = Finding::new(rule, span, text)
            .about(&format!("{ns}::{name}"))
            .version_sensitive_if(std)
            .with_severity(self.by_context(rule, self.eager));
        self.out.push(f);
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
            // function `vector` used as a type inside a body, red at module
            // level; the code runs (check 15 [A], 24c, 24d).
            TypeStatus::Unknown if self.names_value(&t.name) => {
                let f = Finding::new("expected-type-declaration", t.span, format!("Expected type declaration {}.", t.name))
                    .with_severity(self.by_context("expected-type-declaration", self.body_depth == 0));
                self.out.push(f);
            }
            TypeStatus::Unknown if self.model.std_index_only() => {
                let msg = format!("No declaration found for type {}. ({NOT_IN_DOC_INDEX}; lint with --std to resolve it)", t.name);
                self.unknown_name("unknown-type", t.span, &t.name, msg, true, Some(fs_syntax::Severity::Info))
            }
            // Onshape 3132 wording (check 42b): "No declaration found for type
            // NoSuchType42b." -- red at module level and in a signature, yellow
            // inside a function body.
            TypeStatus::Unknown => {
                let std = self.model.std_visible;
                self.unknown_name("unknown-type", t.span, &t.name, format!("No declaration found for type {}.", t.name), std, None)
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
            // A named function's body scope is shown at the declaration, not at
            // its `{` (check 28b [A] [B] [E] [Z] [AB]).
            ItemKind::Function(f) => self.sig(&f.sig, false, at(item.span)),
            ItemKind::Operator(o) => self.sig(&o.sig, false, at(item.span)),
            ItemKind::Predicate(p) => {
                self.push();
                self.enter_function();
                self.params(&p.params);
                let saved = self.enter_body();
                if let Some(pre) = &p.precondition {
                    self.predicate_block(pre, PredCtx::FunctionPrecondition);
                }
                self.predicate_block(&p.body, PredCtx::Predicate);
                self.leave_body(saved);
                self.pop();
                self.leave_function();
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
                    // A top-level initializer runs at module load.
                    self.eager = true;
                    self.push();
                    self.expr(init, true);
                    self.pop();
                    self.eager = false;
                }
            }
        }
    }

    fn annotation(&mut self, a: &Annotation) {
        // Annotation values "do not have access to function local variables".
        let saved = std::mem::take(&mut self.scopes);
        self.annotation_hidden = saved.iter().flat_map(|s| s.vars.keys().cloned()).collect();
        self.push();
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
            self.param(p, None);
        }
    }

    /// A parameter of the function being read. While the function is summarized
    /// it stands for whatever a caller passes as its argument `i`.
    fn param(&mut self, p: &Param, argument: Option<usize>) {
        if let Some(t) = &p.ty {
            self.type_ref(t);
        }
        let sym = argument.map(|i| BTreeSet::from([Rel::Same(i)])).unwrap_or_default();
        self.declare_with_dim(&p.name, false, true, p.ty.as_ref().map(|t| declared(&t.name)), decl_ty_dim(p.ty.as_ref()), sym);
    }

    /// Enter a body (function, lambda, predicate): its code runs only when
    /// called, and it is outside every loop of the enclosing code.
    fn enter_body(&mut self) -> (bool, usize, usize) {
        let saved = (self.eager, self.body_depth, self.loop_depth);
        self.eager = false;
        self.body_depth = self.body_depth.saturating_add(1);
        self.loop_depth = 0;
        saved
    }

    fn leave_body(&mut self, saved: (bool, usize, usize)) {
        (self.eager, self.body_depth, self.loop_depth) = saved;
    }

    /// `body_report`: where the body scope's unused variables are shown (check 28b).
    fn sig(&mut self, sig: &FunctionSig, _lambda: bool, body_report: Span) {
        self.push();
        self.enter_function();
        // Parameter and return types belong to the signature, which Onshape 3132
        // checks at module load (check 42b [A2] [A3]): they stay outside the body.
        self.params(&sig.params);
        if let Some(t) = &sig.returns {
            self.type_ref(t);
        }
        let saved = self.enter_body();
        // The body of a feature reads `definition.<p>` as its precondition established it.
        let outer_facts = self.def_facts;
        self.def_facts = self
            .feature_sigs
            .contains(&(sig.span.start, sig.span.end))
            .then_some(self.facts.of(sig))
            .flatten()
            .map(|facts| (facts, self.scopes.len().saturating_sub(1)));
        if let Some(pre) = &sig.precondition {
            let ctx = if self.feature_sigs.contains(&(sig.span.start, sig.span.end)) {
                PredCtx::FeaturePrecondition
            } else {
                PredCtx::FunctionPrecondition
            };
            // The precondition is a scope of its own, shown at its `{` (check 28b [K]).
            self.predicate_block(pre, ctx);
        }
        self.returns.push(sig.returns.clone());
        self.block_at(&sig.body, body_report);
        self.check_fall_off(&sig.body);
        self.returns.pop();
        self.def_facts = outer_facts;
        self.leave_body(saved);
        self.pop();
        self.leave_function();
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
            // Onshape 3132 reports `return undefined;` / `return;` only at runtime:
            // "Function with a return type returned undefined." (check 04).
            let msg = if shown == "undefined" {
                format!("Function with a return type returned undefined. (declared `returns {}`)", t.name)
            } else {
                format!("returns `{shown}`, which cannot satisfy the declared `returns {}`", t.name)
            };
            self.report("return-type-mismatch", span, msg);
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

    fn predicate_block(&mut self, b: &Block, ctx: PredCtx) {
        let saved = self.pred_ctx.replace(ctx);
        self.block(b);
        self.pred_ctx = saved;
    }

    // ---------------- statements ----------------

    /// A block: a scope, shown at its `{` (check 28b \[C] \[D] \[K] \[N] \[P] \[R]).
    fn block(&mut self, b: &Block) {
        self.block_at(b, at(b.span));
    }

    /// A block as a scope whose unused variables are shown at `report`.
    fn block_at(&mut self, b: &Block, report: Span) {
        self.push_at(report);
        // Record names declared directly in this block, for use-before-declaration.
        for s in &b.stmts {
            if let StmtKind::Var(v) | StmtKind::Const(v) = &s.kind {
                if let Some(scope) = self.scopes.last_mut() {
                    scope.pending.entry(v.name.name.clone()).or_insert(v.name.span);
                }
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
                if self.pred_ctx.is_some_and(|c| c.forbids_declaration(is_const)) {
                    // Onshape 3132: red, wording quoted, at the start of the
                    // statement (onshape-cases 04 [A]; check 04b, also in the
                    // precondition of an ordinary function).
                    self.report(
                        "predicate-declaration",
                        s.span,
                        "Variable declarations are not allowed within predicates or preconditions.".into(),
                    );
                }
                if let Some(t) = &v.ty {
                    self.type_ref(t);
                }
                if let Some(init) = &v.init {
                    self.expr(init, false);
                }
                // An unconstrained `var` may later hold any type, so only a declared type or a
                // constant's initializer gives it one. A dimension follows the assignments.
                let value = match (&v.ty, is_const) {
                    (Some(t), _) => StaticType::tagged(declared(&t.name)).with_dim(decl_ty_dim(v.ty.as_ref())),
                    (None, true) => v.init.as_ref().map(|e| self.infer_type(e)).unwrap_or_default(),
                    (None, false) => StaticType { tag: None, ..v.init.as_ref().map(|e| self.infer_type(e)).unwrap_or_default() },
                };
                // A type the initializer computed is not kept as the variable's declared type.
                self.declare_with_dim(&v.name, is_const, false, value.tag.filter(|_| !value.computed), value.dim, value.sym);
            }
            StmtKind::Expr(e) => {
                if self.pred_ctx.is_none() {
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
                self.branched(may_exit(s), |r| {
                    r.sub_branch(then);
                    if let Some(e) = else_ {
                        r.sub_branch(e);
                    }
                });
            }
            // The loop is one scope, shown at `for` (check 28b [G] [U]).
            StmtKind::For { init, cond, step, body } => {
                self.push_at(at(s.span));
                self.loop_depth = self.loop_depth.saturating_add(1);
                match init.as_deref() {
                    Some(ForInit::Var(v)) => {
                        if let Some(e) = &v.init {
                            self.expr(e, false);
                        }
                        // No predicate-declaration here: Onshape 3132 accepts a C-style
                        // `for` in a predicate (onshape-cases 04 [C]). An unused
                        // loop variable is reported like any other (check 28b [U]).
                        self.declare(&v.name, false, false, None);
                    }
                    Some(ForInit::Expr(e)) => {
                        self.for_header = self.for_header.saturating_add(1);
                        self.expr(e, true);
                        self.for_header = self.for_header.saturating_sub(1);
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
                    self.for_header = self.for_header.saturating_add(1);
                    self.expr(st, true);
                    self.for_header = self.for_header.saturating_sub(1);
                }
                self.branched(may_exit(s), |r| r.sub_stmt_at(body, at(s.span)));
                self.loop_depth = self.loop_depth.saturating_sub(1);
                self.pop();
            }
            StmtKind::ForIn { declared, key, value, iter, body } => {
                self.expr(iter, false);
                self.push_at(at(s.span));
                self.loop_depth = self.loop_depth.saturating_add(1);
                if *declared {
                    if let Some(k) = key {
                        self.declare(k, false, true, None);
                    }
                    if let Some(element) = self.parameter(iter).and_then(|(_, fact)| Some(StaticType::fact(fact.elem.as_deref()?))) {
                        // `for (var p in definition.points)`: the precondition said what each `p` is.
                        self.declare_with_dim(value, false, true, element.tag, element.dim, element.sym);
                    } else {
                        self.declare(value, false, true, None);
                    }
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
                            Some(true) => {
                                self.reference(&id.name, id.span, false);
                                self.holds_unknown(&id.name);
                            }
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
                self.branched(may_exit(s), |r| r.sub_stmt_at(body, at(s.span)));
                self.loop_depth = self.loop_depth.saturating_sub(1);
                self.pop();
            }
            StmtKind::While { cond, body } => {
                self.cond(cond);
                self.loop_depth = self.loop_depth.saturating_add(1);
                self.branched(may_exit(s), |r| r.sub_stmt(body));
                self.loop_depth = self.loop_depth.saturating_sub(1);
            }
            StmtKind::Return(e) => {
                if self.pred_ctx.is_some_and(PredCtx::forbids_return) {
                    // Onshape 3149: red, wording quoted, at the start of the
                    // statement (check 58b). A lambda or a function expression
                    // inside takes `return` as any function does: it is
                    // another body, read with no predicate context.
                    self.report("predicate-return", s.span, "Return statements are not allowed within predicates or preconditions.".into());
                }
                if let Some(e) = e {
                    self.expr(e, false);
                }
                if self.pred_ctx.is_none() {
                    self.check_return_value(e.as_ref(), s.span);
                }
                self.returned(e.as_ref());
                self.set_must(false);
            }
            StmtKind::Throw(e) => {
                if let Some(e) = e {
                    self.expr(e, false);
                }
                self.set_must(false);
            }
            StmtKind::Try { body, catch, .. } => {
                self.branched(may_exit(s), |r| {
                    let (mark, outer) = (r.flow_writes.len(), r.scopes.len());
                    r.block(body);
                    // The catch runs after the block was left anywhere in it.
                    r.poison_since(mark, outer);
                    if let Some(c) = catch {
                        // The catch is shown at `try`, its exception variable too (check 28b [P] [Q]).
                        r.push_at(at(s.span));
                        if let Some(p) = &c.param {
                            r.declare(p, false, false, None);
                        }
                        r.block_at(&c.body, at(s.span));
                        r.pop();
                    }
                });
            }
            StmtKind::Break | StmtKind::Continue => {
                if self.loop_depth == 0 {
                    // Onshape 3132: red "Statement 'break' is not inside a loop."
                    // in a function body too (check 02d).
                    let what = if matches!(s.kind, StmtKind::Break) { "break" } else { "continue" };
                    self.report("break-outside-loop", s.span, format!("Statement '{what}' is not inside a loop."));
                }
            }
            StmtKind::Empty => {}
        }
    }

    /// A statement in a nested position (if/loop body): its own scope, shown at
    /// the statement itself -- the `{` of a block -- unless `report` says else
    /// (a loop body, with its loop: check 28b \[G]).
    fn sub_stmt(&mut self, s: &Stmt) {
        self.sub_stmt_at(s, at(s.span));
    }

    fn sub_stmt_at(&mut self, s: &Stmt, report: Span) {
        match &s.kind {
            StmtKind::Block(b) => self.block_at(b, report),
            _ => {
                self.push_at(report);
                self.stmt(s);
                self.pop();
            }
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
        if self.pred_ctx.is_some_and(PredCtx::forbids_assignment) && self.for_header == 0 {
            // Onshape 3132: red, wording quoted (onshape-cases 04 [B]); not applied
            // inside a C-style for header (04 [C]).
            self.report(
                "predicate-side-effect",
                target.span,
                "Assignment statements are not allowed within predicates or preconditions.".into(),
            );
        }
        // What the root of the target denotes decides (Onshape 3132, checks 18,
        // 18b, 18c). A member or element of a constant is refused like the
        // constant itself, and so is a member of a constant box: only `var b =
        // new box(1); b.value = 2;` is accepted. Writing through a box with the
        // dereference `box[]` mutates the box, not the constant (std tag.fs:
        // `const errorToDetails = new box({}); errorToDetails[][e] = ...`).
        let mut reported = false;
        let through_box = !matches!(target.kind, ExprKind::Ident(_)) && Self::has_deref(target);
        if let Some((name, span)) = Self::root_ident(target) {
            if !through_box {
                let constant = |r: &mut Self| {
                    r.report("assign-to-constant", span, format!("Cannot assign to constant {name}."));
                };
                let not_a_variable = |r: &mut Self, std: bool| {
                    r.unknown_name("unknown-identifier", span, name, format!("Variable {name} not found."), std, None);
                };
                // A local shadows module and std names of the same name (std modules
                // declare `var vector`, `var size`, ...).
                if self.lookup_local(name).is_some() {
                    if self.lookup_local(name).is_some_and(|l| l.is_const) {
                        constant(self);
                    }
                } else if self.pending_decl(name).is_some() {
                    // Declared later in this block: reported by the walk below.
                } else if let Some(kind) = self.model.global_kind(name) {
                    reported = true;
                    match kind {
                        GKind::Const => constant(self),
                        GKind::Enum => self.report("assign-to-constant", span, format!("Cannot assign to enum {name}.")),
                        GKind::Type => {
                            self.report("assign-to-type", span, format!("Expected constant or enum: {name}"));
                            not_a_variable(self, false);
                        }
                        GKind::Function | GKind::Predicate | GKind::Operator => not_a_variable(self, false),
                        GKind::Var => reported = false,
                    }
                } else if self.model.std_has(name) {
                    let kinds = self.model.std_kinds(name);
                    let std = self.model.is_std_symbol(name);
                    reported = true;
                    if kinds.iter().any(|k| k == "const") {
                        constant(self);
                    } else if kinds.iter().any(|k| k == "enum") {
                        self.report("assign-to-constant", span, format!("Cannot assign to enum {name}."));
                    } else if kinds.iter().any(|k| k == "type") {
                        self.report("assign-to-type", span, format!("Expected constant or enum: {name}"));
                        not_a_variable(self, std);
                    } else {
                        // A std function, predicate or builtin: "Variable isInteger
                        // not found." (check 18 [C1] [C3]).
                        not_a_variable(self, std);
                    }
                }
            }
        }
        // A bare-name target declared nowhere (no local, module global, std or
        // resolved-import symbol) is an unknown identifier even when the file has
        // unresolved imports: an import cannot provide a variable (top-level
        // `var` is invalid, so imports export constants, functions and types
        // only). Reported through `reference` with `must_exist`, so the wording,
        // the near-miss hint, the doc-index-only severity and version
        // sensitivity are exactly those of an unknown read. Onshape 3132 wording
        // (check 18 [A] [B]; onshape-cases 28 [E]).
        let mut bare_unknown = false;
        if let ExprKind::Ident(n) = &target.kind {
            let known = self.lookup_local(n).is_some()
                || self.pending_decl(n).is_some()
                || self.model.globals.contains_key(n)
                || self.model.std_has(n);
            if !known {
                bare_unknown = true;
                self.reference(n, target.span, true);
            }
        }
        // A plain `x = v` does not read x; anything else does. The target
        // reported or resolved above is not walked again (it would report a
        // second time through `reference`).
        match (&target.kind, op) {
            (ExprKind::Ident(n), AssignOp::Assign) => {
                if !bare_unknown && !reported && self.lookup_local(n).is_none() {
                    self.reference(n, target.span, false);
                }
            }
            _ => {
                if !bare_unknown && !reported {
                    self.expr(target, false);
                }
            }
        }
        self.expr(value, false);
        let value_type = self.infer_type(value);
        if matches!(op, AssignOp::Add | AssignOp::Sub) {
            if let Err(detail) = self.plus(&self.infer_type(target), &value_type) {
                self.report("unit-dimension-mismatch", Span::new(target.span.start, value.span.end), detail);
            }
        }
        if let Some((name, _)) = Self::root_ident(target) {
            self.flows_to(name, target, op, &value_type);
        }
    }

    /// Does the target write through a box dereference (`b[]`, `b[].x`, `b[][i]`)?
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
            K::Ident(n) => self.reference(n, e.span, false),
            K::Qualified { namespace, name } => match self.model.namespaces.get(&namespace.name) {
                // An unresolved import may `export import` a namespaced module.
                None if self.model.any_unresolved() => {}
                // Onshape 3132 reports both as an unknown callee, "Function
                // Std::f with 0 argument(s) not found" (check 42b [B] [C]).
                // An uploaded tab (an image, CSV, JSON or TEXT file) provides `BLOB_DATA` only.
                Some(NsKind::Element) if name.name == "BLOB_DATA" => {}
                None | Some(NsKind::Element) => {
                    self.unknown_qualified("unknown-namespace", namespace.span, &namespace.name, &name.name, false)
                }
                Some(NsKind::Std) if !self.model.ns_has(&namespace.name, &name.name) => {
                    self.unknown_qualified("unknown-std-symbol", namespace.span, &namespace.name, &name.name, true)
                }
                // A namespaced import of another tab of the document that resolves: the
                // tab's exported names are known, so a member it does not export is an
                // unknown name (check 46c: "Variable T46::scratchHidden not found.",
                // "Function T46::scratchFunction with 2 argument(s) not found").
                Some(NsKind::Local) if !self.model.ns_has(&namespace.name, &name.name) => {
                    self.unknown_qualified("unknown-identifier", namespace.span, &namespace.name, &name.name, false)
                }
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
                if matches!(op, BinaryOp::And | BinaryOp::Or) {
                    self.may_not_run(|r| r.expr(rhs, false));
                } else {
                    self.expr(rhs, false);
                }
                self.check_binary_dim(e.span, *op, lhs, rhs);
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
                self.may_not_run(|r| {
                    r.expr(then, false);
                    r.expr(else_, false);
                });
            }
            K::Is { expr, ty } => {
                self.expr(expr, false);
                self.type_ref(ty);
            }
            K::As { expr, ty } => {
                self.expr(expr, false);
                self.type_ref(ty);
                self.enum_cast(expr, ty);
                if ty.name == "Vector" && self.model.std_has("vector") {
                    if let K::Array(items) = &crate::ast_util::strip_paren(expr).kind {
                        let refs: Vec<&Expr> = items.iter().collect();
                        self.check_vector_items(e.span, &refs);
                    }
                }
            }
            K::Member { object, name, .. } => {
                if let K::Ident(obj) = &object.kind {
                    if !self.local_visible(obj) {
                        if let Some(members) = self.model.enum_members(obj) {
                            if !members.iter().any(|m| m == &name.name) {
                                let std = self.model.is_std_symbol(obj);
                                // Onshape 3132: "Invalid enum access: BoundingType.SYMMETRIC"
                                // at the start of the member expression: red at module level,
                                // yellow in a feature body, a precondition or a lambda, and no
                                // marker in an ordinary function body (check 11 [A]; cases 33
                                // [A] [B]; checks 24b, 24c).
                                let mut f =
                                    Finding::new("unknown-enum-member", e.span, format!("Invalid enum access: {obj}.{}", name.name))
                                        .about(&format!("{obj}.{}", name.name))
                                        .version_sensitive_if(std)
                                        .with_severity(self.by_context("unknown-enum-member", self.eager));
                                if std {
                                    f.since = crate::facts::OnshapeFacts::get().removed_std_version(&format!("{obj}.{}", name.name));
                                }
                                self.out.push(f);
                            }
                        }
                    }
                }
                // `NS::Enum.MEMBER`: the enum of a namespaced import of another tab
                // of the document (check 46e: "Invalid enum access:
                // T46::ScratchEnum.GAMMA").
                if let K::Qualified { namespace, name: enum_name } = &object.kind {
                    if let Some(members) = self.model.ns_enum_members(&namespace.name, &enum_name.name) {
                        if !members.iter().any(|m| m == &name.name) {
                            let text = format!("Invalid enum access: {}::{}.{}", namespace.name, enum_name.name, name.name);
                            let f = Finding::new("unknown-enum-member", e.span, text)
                                .about(&format!("{}::{}.{}", namespace.name, enum_name.name, name.name))
                                .with_severity(self.by_context("unknown-enum-member", self.eager));
                            self.out.push(f);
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
                self.call(e.span, callee, args, None, None);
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
                    self.call(call.span, callee, args, Some(receiver), Some(e.span));
                } else {
                    self.expr(receiver, false);
                    self.expr(call, false);
                }
            }
            K::Lambda { params, returns, body } => {
                let (mark, outer, must) = (self.flow_writes.len(), self.scopes.len(), self.must());
                self.push();
                self.enter_function();
                self.set_must(true);
                self.params(params);
                if let Some(t) = returns {
                    self.type_ref(t);
                }
                let saved = self.pred_ctx.take();
                let ctx = self.enter_body();
                self.returns.push(returns.clone());
                match &**body {
                    LambdaBody::Expr(x) => {
                        self.expr(x, false);
                        self.check_return_value(Some(x), x.span);
                        self.returned(Some(x));
                    }
                    LambdaBody::Block(b) => {
                        self.block_at(b, at(b.span));
                        self.check_fall_off(b);
                    }
                }
                self.returns.pop();
                self.leave_body(ctx);
                self.pred_ctx = saved;
                self.pop();
                self.leave_function();
                // The function may run after any assignment, and assigns to the variables around it.
                self.set_must(must);
                self.poison_since(mark, outer);
            }
            K::Function(sig) => {
                let saved = self.pred_ctx.take();
                let (mark, outer, must) = (self.flow_writes.len(), self.scopes.len(), self.must());
                self.set_must(true);
                // The body scope of a function literal is shown at the body's `{`
                // (check 28b [T] [V] [W] [AC]), unlike a named function's.
                self.sig(sig, true, at(sig.body.span));
                self.pred_ctx = saved;
                self.set_must(must);
                self.poison_since(mark, outer);
            }
            K::Try { expr, .. } => self.may_not_run(|r| r.expr(expr, false)),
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
}
