//! The shared fact spine (layer 1): what every pass needs to know about a
//! module before it reads a body. It is computed once per file and read by
//! every pass that used to rebuild it on its own.
//!
//! * [`CallGraph`]: the function bodies of the module and who calls whom,
//!   each callee resolved the way the module sees it (a local that shadows a
//!   function, a name the Standard Library is imported under, a pipe).
//! * [`PreconditionFacts`]: what a feature's precondition establishes about
//!   its `definition.<p>` parameters.

use crate::ast_util::strip_paren;
use crate::model::{GKind, ModuleModel, NsKind};
use crate::scope::declared;
use crate::units::{DimVec, ExprDim, ScalarDim, VectorDim};
use fs_syntax::ast::*;
use fs_syntax::visit::{self, Visitor};
use std::collections::{HashMap, HashSet};

// ---------------------------------------------------------------------------
// Call graph
// ---------------------------------------------------------------------------

/// The statements of a function, or the one expression of a lambda.
#[derive(Clone, Copy, Debug)]
pub enum Body<'a> {
    Block(&'a Block),
    Expr(&'a Expr),
}

/// One function body of the module: a named function, an operator, a
/// predicate, a function or lambda a constant holds, or a function or lambda
/// expression (a feature's function among them).
pub struct Unit<'a> {
    /// The name it is called by, when it has one.
    pub name: Option<&'a str>,
    pub params: &'a [Param],
    pub returns: Option<&'a TypeRef>,
    pub body: Body<'a>,
    /// Its signature (none for a lambda or a predicate).
    pub sig: Option<&'a FunctionSig>,
    /// Its parameters and locals. In the body they shadow the module's names.
    pub declared: HashSet<&'a str>,
}

/// What a call calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target<'a> {
    /// A function of the module, by name: one, or several overloads
    /// ([`CallGraph::units_named`]).
    Local(&'a str),
    /// A function of the Standard Library, however the module names it.
    Std(&'a str),
    /// Anything else: a value that holds a function, a function of another
    /// tab, a name the module does not resolve.
    Unknown,
}

/// A call: its callee, its arguments (the receiver of a pipe first) and what
/// it calls.
pub struct Call<'a> {
    pub callee: &'a Expr,
    pub args: Vec<&'a Expr>,
    pub target: Target<'a>,
}

impl Call<'_> {
    /// The callee and the arguments of a call expression; `a->f(b)` reads as
    /// `f(a, b)`. A call in parentheses is that call.
    pub fn parts(expr: &Expr) -> Option<(&Expr, Vec<&Expr>)> {
        match &strip_paren(expr).kind {
            ExprKind::Call { callee, args } => Some((callee.as_ref(), args.iter().collect())),
            ExprKind::Pipe { receiver, call } => match &strip_paren(call).kind {
                ExprKind::Call { callee, args } => {
                    let mut all = Vec::with_capacity(args.len().saturating_add(1));
                    all.push(receiver.as_ref());
                    all.extend(args.iter());
                    Some((callee.as_ref(), all))
                }
                _ => None,
            },
            _ => None,
        }
    }
}

/// A function body waiting to be read: its name, its parameters, its declared
/// return type, its signature, and its body.
type Pending<'a> = (Option<&'a str>, &'a [Param], Option<&'a TypeRef>, Option<&'a FunctionSig>, Body<'a>);

fn lambda_body(body: &LambdaBody) -> Body<'_> {
    match body {
        LambdaBody::Expr(expr) => Body::Expr(expr),
        LambdaBody::Block(block) => Body::Block(block),
    }
}

fn function<'a>(name: Option<&'a str>, sig: &'a FunctionSig) -> Pending<'a> {
    (name, sig.params.as_slice(), sig.returns.as_ref(), Some(sig), Body::Block(&sig.body))
}

/// Collects the function bodies the module declares at its top level.
struct Collector<'a> {
    pending: Vec<Pending<'a>>,
}

impl<'a> Visitor<'a> for Collector<'a> {
    fn visit_item(&mut self, item: &'a Item) {
        match &item.kind {
            ItemKind::Function(f) => self.pending.push(function(Some(f.name.name.as_str()), &f.sig)),
            ItemKind::Operator(o) => self.pending.push(function(None, &o.sig)),
            ItemKind::Predicate(p) => {
                self.pending.push((Some(p.name.name.as_str()), p.params.as_slice(), None, None, Body::Block(&p.body)))
            }
            ItemKind::Const(d) | ItemKind::Var(d) => {
                let Some(init) = &d.init else { return };
                let name = matches!(&item.kind, ItemKind::Const(_)).then_some(d.name.name.as_str());
                match &strip_paren(init).kind {
                    // A function a constant holds is called by the constant's name.
                    ExprKind::Function(sig) => self.pending.push(function(name, sig)),
                    ExprKind::Lambda { params, returns, body, .. } => {
                        self.pending.push((name, params.as_slice(), returns.as_ref(), None, lambda_body(body)));
                    }
                    // Any other initializer may hold a function too: a feature's does.
                    _ => {
                        let mut scan = Scan::default();
                        scan.visit_expr(init);
                        self.pending.extend(scan.pending);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Reads one function body: what it declares, whom it calls, and the functions
/// nested in it.
#[derive(Default)]
struct Scan<'a> {
    declared: HashSet<&'a str>,
    calls: Vec<(&'a Expr, Vec<&'a Expr>)>,
    pending: Vec<Pending<'a>>,
}

impl<'a> Visitor<'a> for Scan<'a> {
    fn visit_var_decl(&mut self, d: &'a VarDecl) {
        self.declared.insert(d.name.name.as_str());
        visit::walk_var_decl(self, d);
    }

    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match &stmt.kind {
            StmtKind::ForIn { declared: true, key, value, .. } => {
                if let Some(k) = key {
                    self.declared.insert(k.name.as_str());
                }
                self.declared.insert(value.name.as_str());
            }
            StmtKind::Try { catch: Some(c), .. } => {
                if let Some(p) = &c.param {
                    self.declared.insert(p.name.as_str());
                }
            }
            _ => {}
        }
        visit::walk_stmt(self, stmt);
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        match &expr.kind {
            // Another unit, read on its own: its parameters are not declared here.
            ExprKind::Function(sig) => {
                self.pending.push(function(None, sig));
                return;
            }
            ExprKind::Lambda { params, returns, body, .. } => {
                self.pending.push((None, params.as_slice(), returns.as_ref(), None, lambda_body(body)));
                return;
            }
            ExprKind::Call { callee, args } => {
                self.calls.push((callee.as_ref(), args.iter().collect()));
            }
            // The pipe is the call (`a->f(b)` is `f(a, b)`): what it holds is
            // read for its own calls only, and the pipe comes after them.
            ExprKind::Pipe { receiver, call, .. } => {
                if let Some(parts) = Call::parts(expr) {
                    self.visit_expr(receiver);
                    match &call.kind {
                        ExprKind::Call { callee, args } => {
                            self.visit_expr(callee);
                            for arg in args {
                                self.visit_expr(arg);
                            }
                        }
                        _ => self.visit_expr(call),
                    }
                    self.calls.push(parts);
                    return;
                }
            }
            _ => {}
        }
        visit::walk_expr(self, expr);
    }
}

/// Who a name is to a module: one of the Standard Library's functions, when
/// no function of the module has that name.
fn std_name<'a>(model: &ModuleModel<'a>, named: &HashMap<&'a str, Vec<usize>>, name: &'a str) -> Option<&'a str> {
    (!named.contains_key(name) && model.std_has(name) && model.is_std_symbol(name)).then_some(name)
}

fn resolve<'a>(
    model: &ModuleModel<'a>,
    named: &HashMap<&'a str, Vec<usize>>,
    shadowing: Option<&HashSet<&'a str>>,
    callee: &'a Expr,
) -> Target<'a> {
    match &strip_paren(callee).kind {
        ExprKind::Ident(name) => {
            // A parameter or local of the body read shadows the module's functions and the Standard Library.
            if shadowing.is_some_and(|d| d.contains(name.as_str())) {
                return Target::Unknown;
            }
            if named.contains_key(name.as_str()) {
                return Target::Local(name.as_str());
            }
            std_name(model, named, name.as_str()).map_or(Target::Unknown, Target::Std)
        }
        ExprKind::Qualified { namespace, name } => match model.namespaces.get(&namespace.name) {
            Some(NsKind::Std) if model.ns_has(&namespace.name, &name.name) => Target::Std(name.name.as_str()),
            _ => Target::Unknown,
        },
        _ => Target::Unknown,
    }
}

fn set<T>(slots: &mut [T], at: usize, value: T) {
    if let Some(slot) = slots.get_mut(at) {
        *slot = value;
    }
}

/// Callees before callers. A call cycle has no such order: every unit of one
/// is marked.
fn order(callees: &[Vec<usize>]) -> (Vec<usize>, Vec<bool>) {
    const NEW: u8 = 0;
    const OPEN: u8 = 1;
    const CLOSED: u8 = 2;
    let mut state = vec![NEW; callees.len()];
    // Where an open unit sits on the path being read.
    let mut place = vec![usize::MAX; callees.len()];
    let mut cyclic = vec![false; callees.len()];
    let mut order = Vec::with_capacity(callees.len());
    for root in 0..callees.len() {
        if state.get(root).copied().unwrap_or(CLOSED) != NEW {
            continue;
        }
        set(&mut state, root, OPEN);
        set(&mut place, root, 0);
        // The unit being read is the first of the path: a cycle may close through it.
        let mut path: Vec<usize> = vec![root];
        let mut frames: Vec<(usize, usize)> = vec![(root, 0)];
        while let Some(frame) = frames.last_mut() {
            let next = frame.1;
            let child = callees.get(frame.0).and_then(|cs| cs.get(next)).copied();
            match child {
                Some(v) => {
                    frame.1 = next.saturating_add(1);
                    match state.get(v).copied().unwrap_or(CLOSED) {
                        NEW => {
                            set(&mut state, v, OPEN);
                            set(&mut place, v, path.len());
                            path.push(v);
                            frames.push((v, 0));
                        }
                        OPEN => {
                            // Back to a unit still being read: the path from it onwards is a cycle.
                            let from = place.get(v).copied().unwrap_or(0);
                            for (i, &w) in path.iter().enumerate() {
                                if i >= from {
                                    set(&mut cyclic, w, true);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                None => {
                    let u = frame.0;
                    frames.pop();
                    path.pop();
                    set(&mut state, u, CLOSED);
                    order.push(u);
                }
            }
        }
    }
    (order, cyclic)
}

/// The function bodies of a module and the calls between them.
pub struct CallGraph<'m, 'a> {
    module: &'a Module,
    model: &'m ModuleModel<'a>,
    units: Vec<Unit<'a>>,
    /// The units a name calls, in source order (its overloads).
    named: HashMap<&'a str, Vec<usize>>,
    calls: Vec<Call<'a>>,
    /// `calls[calls_of[u]..calls_of[u + 1]]` are the calls of unit `u`.
    calls_of: Vec<usize>,
    /// The units each unit calls, without repetitions.
    callees: Vec<Vec<usize>>,
    order: Vec<usize>,
    cyclic: Vec<bool>,
    /// Per unit: a call cycle is among its callees, so what a further read of
    /// it finds can differ from what this one did.
    unsettled: Vec<bool>,
}

impl<'m, 'a> CallGraph<'m, 'a> {
    pub fn build(module: &'a Module, model: &'m ModuleModel<'a>) -> Self {
        let mut collector = Collector { pending: Vec::new() };
        collector.visit_module(module);
        let mut units: Vec<Unit<'a>> = Vec::new();
        let mut named: HashMap<&'a str, Vec<usize>> = HashMap::new();
        let mut found: Vec<(&'a Expr, Vec<&'a Expr>)> = Vec::new();
        let mut per_unit: Vec<(usize, usize)> = Vec::new();
        while let Some((name, params, returns, sig, body)) = collector.pending.pop() {
            let mut scan = Scan { declared: params.iter().map(|p| p.name.name.as_str()).collect(), ..Scan::default() };
            match &body {
                Body::Block(block) => scan.visit_block(block),
                Body::Expr(expr) => scan.visit_expr(expr),
            }
            collector.pending.extend(scan.pending);
            let Scan { declared, calls, .. } = scan;
            let unit = units.len();
            if let Some(name) = name {
                named.entry(name).or_default().push(unit);
            }
            per_unit.push((found.len(), found.len().saturating_add(calls.len())));
            found.extend(calls);
            units.push(Unit { name, params, returns, body, sig, declared });
        }
        let mut calls_of: Vec<usize> = per_unit.iter().map(|(_, end)| *end).collect();
        calls_of.insert(0, 0);
        let mut calls = Vec::with_capacity(found.len());
        let mut callees: Vec<Vec<usize>> = vec![Vec::new(); units.len()];
        for (unit, (start, end)) in per_unit.iter().enumerate() {
            for (callee, args) in found.get(*start..*end).unwrap_or_default() {
                let args = args.clone();
                let target = resolve(model, &named, units.get(unit).map(|u| &u.declared), callee);
                if let Target::Local(name) = target {
                    if let Some(list) = callees.get_mut(unit) {
                        for &v in named.get(name).into_iter().flatten() {
                            if !list.contains(&v) {
                                list.push(v);
                            }
                        }
                    }
                }
                calls.push(Call { callee, args, target });
            }
        }
        let (order, cyclic) = order(&callees);
        let mut unsettled = vec![false; units.len()];
        for &u in &order {
            let within = cyclic.get(u).copied().unwrap_or(false);
            // A callee that is itself in a cycle, or that calls into one, is
            // not settled by the time it is read.
            let through = callees
                .get(u)
                .into_iter()
                .flatten()
                .any(|&v| cyclic.get(v).copied().unwrap_or(false) || unsettled.get(v).copied().unwrap_or(false));
            set(&mut unsettled, u, within || through);
        }
        Self { module, model, units, named, calls, calls_of, callees, order, cyclic, unsettled }
    }

    /// The module the graph was built from.
    pub fn module(&self) -> &'a Module {
        self.module
    }

    /// How the module sees the names a body reads.
    pub fn model(&self) -> &'m ModuleModel<'a> {
        self.model
    }

    pub fn units(&self) -> &[Unit<'a>] {
        &self.units
    }

    /// The units a name calls (its overloads), in source order.
    pub fn units_named(&self, name: &str) -> &[usize] {
        self.named.get(name).map_or(&[], Vec::as_slice)
    }

    pub fn calls_of(&self, unit: usize) -> &[Call<'a>] {
        let start = self.calls_of.get(unit).copied().unwrap_or(0);
        let end = self.calls_of.get(unit.saturating_add(1)).copied().unwrap_or(start);
        self.calls.get(start..end).unwrap_or(&[])
    }

    /// The units a unit calls, without repetitions.
    pub fn callees(&self, unit: usize) -> &[usize] {
        self.callees.get(unit).map_or(&[], Vec::as_slice)
    }

    /// Every unit with each of its callees before it, a unit of a call cycle
    /// after the rest of its cycle.
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    pub fn in_cycle(&self, unit: usize) -> bool {
        self.cyclic.get(unit).copied().unwrap_or(false)
    }

    /// Must a unit be read again once its callees are settled: it is in a
    /// call cycle, or it calls one that is.
    pub fn unsettled(&self, unit: usize) -> bool {
        self.unsettled.get(unit).copied().unwrap_or(false)
    }

    /// What `callee` calls in the body of `unit` (`None`: in a top-level
    /// initializer, where nothing is declared).
    pub fn resolve(&self, unit: Option<usize>, callee: &'a Expr) -> Target<'a> {
        resolve(self.model, &self.named, unit.and_then(|u| self.units.get(u)).map(|u| &u.declared), callee)
    }

    /// The Standard Library function `callee` names, when it is one.
    pub fn std_callee(&self, callee: &'a Expr) -> Option<&'a str> {
        match &strip_paren(callee).kind {
            ExprKind::Ident(name) => std_name(self.model, &self.named, name.as_str()),
            ExprKind::Qualified { namespace, name } => match self.model.namespaces.get(&namespace.name) {
                Some(NsKind::Std) if self.model.ns_has(&namespace.name, &name.name) => Some(name.name.as_str()),
                _ => None,
            },
            _ => None,
        }
    }

    /// The Standard Library function a plain name names, when it is one.
    pub fn std_name(&self, name: &'a str) -> Option<&'a str> {
        std_name(self.model, &self.named, name)
    }
}

// ---------------------------------------------------------------------------
// Precondition facts
// ---------------------------------------------------------------------------

/// What a feature's precondition establishes about one of its parameters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParamFact {
    /// Its type: a standard type, marked as declared (`~boolean`), or a tag
    /// (`Query`, an enum's name, `ValueWithUnits`).
    pub tag: Option<String>,
    /// Its dimension.
    pub dim: Option<ExprDim>,
    /// For an array parameter: what the precondition establishes about each
    /// of its elements.
    pub elem: Option<Box<ParamFact>>,
}

impl ParamFact {
    fn scalar(tag: &str, dim: ScalarDim) -> Self {
        Self { tag: Some(declared(tag)), dim: Some(ExprDim::Scalar(dim)), elem: None }
    }

    /// What two specifications of one parameter both establish.
    fn both(&self, other: &Self) -> Self {
        Self {
            tag: self.tag.as_ref().filter(|t| Some(*t) == other.tag.as_ref()).cloned(),
            dim: self.dim.filter(|d| Some(*d) == other.dim),
            elem: match (&self.elem, &other.elem) {
                (Some(a), Some(b)) => Some(Box::new(a.both(b))),
                _ => None,
            },
        }
    }
}

/// What a Standard Library predicate applied to a parameter establishes about
/// it (`vector.fs`, `units.fs`: the predicates' own definitions).
fn predicate_fact(name: &str) -> Option<ParamFact> {
    let (tag, dim) = match name {
        "isLength" => ("ValueWithUnits", ScalarDim::Quantity(DimVec::LENGTH)),
        "isAngle" => ("ValueWithUnits", ScalarDim::Quantity(DimVec::ANGLE)),
        "isInteger" | "isReal" => ("number", ScalarDim::BareNumber),
        // "True for a Vector where all members are values with length units."
        "isLengthVector" | "is3dLengthVector" | "is2dPoint" | "is3dPoint" => {
            return Some(ParamFact {
                tag: Some(declared("Vector")),
                dim: Some(ExprDim::Vector(VectorDim::Uniform(ScalarDim::Quantity(DimVec::LENGTH)))),
                elem: None,
            });
        }
        // "True for a Vector where all members are simple numbers."
        "isUnitlessVector" | "is2dDirection" | "is3dDirection" => {
            return Some(ParamFact {
                tag: Some(declared("Vector")),
                dim: Some(ExprDim::Vector(VectorDim::Uniform(ScalarDim::BareNumber))),
                elem: None,
            });
        }
        _ => return None,
    };
    Some(ParamFact::scalar(tag, dim))
}

/// What the precondition of one feature establishes.
#[derive(Debug, Default)]
pub struct FeatureFacts<'a> {
    /// The name of the parameter the precondition specifies the parameters of
    /// (`definition`).
    root: &'a str,
    params: HashMap<&'a str, ParamFact>,
}

/// Which parameters of a feature its body assigns (`definition.axis =
/// try(evAxis(context, definition));`): what the precondition established
/// about them does not hold after that. `None` when the body replaces the
/// definition itself.
fn reassigned<'a>(body: &'a Block, root: &'a str) -> Option<HashSet<&'a str>> {
    struct V<'a> {
        root: &'a str,
        params: HashSet<&'a str>,
        all: bool,
    }
    impl<'a> Visitor<'a> for V<'a> {
        fn visit_expr(&mut self, e: &'a Expr) {
            if let ExprKind::Assign { target, .. } = &e.kind {
                let target = &strip_paren(target).kind;
                // A member of a member of the definition is not the parameter itself.
                if let ExprKind::Member { object, name, safe: false } = target {
                    if let ExprKind::Ident(r) = &strip_paren(object).kind {
                        if r == self.root {
                            self.params.insert(name.name.as_str());
                        }
                    }
                } else if matches!(target, ExprKind::Ident(r) if r == self.root) {
                    self.all = true;
                }
            }
            visit::walk_expr(self, e);
        }
    }
    let mut v = V { root, params: HashSet::new(), all: false };
    v.visit_block(body);
    (!v.all).then_some(v.params)
}

impl<'a> FeatureFacts<'a> {
    pub fn root(&self) -> &str {
        self.root
    }

    /// What the precondition establishes about parameter `name`.
    pub fn param(&self, name: &str) -> Option<&ParamFact> {
        self.params.get(name)
    }
}

/// What the preconditions of a module's features establish, by the span of the
/// feature function's signature.
pub struct PreconditionFacts<'a> {
    features: HashMap<(u32, u32), FeatureFacts<'a>>,
}

struct Reader<'m, 'a, 'p> {
    model: &'m ModuleModel<'a>,
    params: &'p mut HashMap<&'a str, ParamFact>,
    /// The predicates of the module being read (a cycle gives no fact).
    visiting: Vec<&'a str>,
}

impl<'m, 'a, 'p> Reader<'m, 'a, 'p> {
    fn block(&mut self, b: &'a Block, root: &str, aliases: &[(&'a str, &'a str)]) {
        for s in &b.stmts {
            self.stmt(s, root, aliases);
        }
    }

    fn stmt(&mut self, s: &'a Stmt, root: &str, aliases: &[(&'a str, &'a str)]) {
        match &s.kind {
            StmtKind::Block(b) => self.block(b, root, aliases),
            StmtKind::Expr(e) => self.spec(e, root, aliases),
            // A specification under a condition holds only when the condition does:
            // the body may run when it does not, so it establishes nothing.
            StmtKind::If { .. } => {}
            // `for (var q in definition.queries) { q is Query; }`: the loop
            // variable stands for an element of the parameter.
            StmtKind::ForIn { declared: true, value, iter, body, .. } => {
                if let Some((param, _)) = self.param_of(iter, root, aliases) {
                    let mut inner = aliases.to_vec();
                    inner.push((value.name.as_str(), param));
                    self.stmt(body, root, &inner);
                }
            }
            _ => {}
        }
    }

    /// A parameter specification: `definition.p is T`, or a predicate applied
    /// to `definition.p` (`isLength(definition.p, bounds)`, `definition.p->isLength(bounds)`).
    fn spec(&mut self, e: &'a Expr, root: &str, aliases: &[(&'a str, &'a str)]) {
        match &e.kind {
            ExprKind::Is { expr, ty } => {
                if let Some((param, elem)) = self.param_of(expr, root, aliases) {
                    // The parameter types a feature dialog has (uispec.html);
                    // any other type is refused there.
                    let ty = ty.name.as_str();
                    if matches!(ty, "boolean" | "string" | "array" | "Query" | "LookupTablePath") || self.model.is_enum(ty) {
                        self.record(param, elem, ParamFact { tag: Some(declared(ty)), dim: None, elem: None });
                    }
                }
            }
            ExprKind::Call { callee, args } => self.apply(callee.as_ref(), None, args, root, aliases),
            // `definition.p->isLength(b)` is `isLength(definition.p, b)`.
            ExprKind::Pipe { receiver, call } => {
                if let ExprKind::Call { callee, args } = &call.kind {
                    // `definition.p->isLength(b)` names the parameter first.
                    self.apply(callee.as_ref(), Some(receiver.as_ref()), args, root, aliases);
                }
            }
            _ => {}
        }
    }

    /// A predicate applied to a parameter: `isLength(definition.p, bounds)`,
    /// with the arguments `args`, or the arguments of the call a pipe makes
    /// (`definition.p->isLength(b)`), whose receiver is `first`.
    fn apply(&mut self, callee: &'a Expr, first: Option<&'a Expr>, rest: &'a [Expr], root: &str, aliases: &[(&'a str, &'a str)]) {
        let ExprKind::Ident(f) = &strip_paren(callee).kind else { return };
        let mut all: Vec<&'a Expr> = first.into_iter().collect();
        all.extend(rest.iter());
        if !self.model.local_overloads(f.as_str()).is_empty() {
            // A predicate of the module that takes the definition (factored out): its body specifies this feature's parameters.
            let takes_root = |a: &Expr| matches!(&a.kind, ExprKind::Ident(n) if n.as_str() == root);
            let Some(pos) = all.iter().position(|a| takes_root(a)) else { return };
            let predicate = self.model.globals.get(f.as_str()).and_then(|g| g.iter().find(|g| g.kind == GKind::Predicate)).map(|g| g.item);
            let Some(Item { kind: ItemKind::Predicate(p), .. }) = predicate else { return };
            if self.visiting.contains(&f.as_str()) {
                return;
            }
            self.visiting.push(f.as_str());
            if let Some(param) = p.params.get(pos) {
                self.block(&p.body, param.name.name.as_str(), &[]);
            }
            self.visiting.pop();
            return;
        }
        // A function of the module that is no predicate does not specify a parameter.
        if self.model.globals.contains_key(f.as_str()) {
            return;
        }
        let Some((param, elem)) = all.first().and_then(|a| self.param_of(a, root, aliases)) else { return };
        let Some(fact) = predicate_fact(f.as_str()) else { return };
        // A quantity predicate whose bounds argument is no specification fails (check 16b [A]):
        // the parameter is not established.
        if let Some(kind) = crate::bounds::bound_kind_for_predicate(f.as_str()) {
            if all.len() != 2 || !all.get(1).is_some_and(|bounds| crate::bounds::is_spec_map(self.model, bounds, kind)) {
                return;
            }
        }
        self.record(param, elem, fact);
    }

    /// The parameter an expression stands for, and whether it stands for one
    /// of its elements.
    fn param_of(&self, e: &'a Expr, root: &str, aliases: &[(&'a str, &'a str)]) -> Option<(&'a str, bool)> {
        if let ExprKind::Member { object, name, safe: false } = &strip_paren(e).kind {
            if let ExprKind::Ident(r) = &object.kind {
                if r == root {
                    return Some((name.name.as_str(), false));
                }
            }
        }
        if let ExprKind::Ident(v) = &e.kind {
            return aliases.iter().find(|(var, _)| *var == v.as_str()).map(|(_, param)| (*param, true));
        }
        None
    }

    fn record(&mut self, name: &'a str, elem: bool, fact: ParamFact) {
        let slot = match self.params.entry(name) {
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(fact);
                return;
            }
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
        };
        if elem {
            let both = match slot.elem.take() {
                None => fact,
                Some(prev) => prev.both(&fact),
            };
            *slot = ParamFact { elem: Some(Box::new(both)), ..slot.clone() };
        } else {
            *slot = slot.both(&fact);
        }
    }
}

impl<'a> PreconditionFacts<'a> {
    pub fn build(module: &'a Module, model: &ModuleModel<'a>) -> Self {
        let mut features = HashMap::new();
        for (_, _, sig, _) in crate::ast_util::features(module) {
            let Some(pre) = &sig.precondition else { continue };
            // The third parameter is the definition map, whatever it is called.
            let root = sig.params.get(2).map_or("definition", |p| p.name.name.as_str());
            let mut params = HashMap::new();
            Reader { model, params: &mut params, visiting: Vec::new() }.block(pre, root, &[]);
            // A parameter the body assigns is not what the precondition established from the assignment on: nothing is said of it.
            if let Some(assigned) = reassigned(&sig.body, root) {
                params.retain(|name, _| !assigned.contains(name));
            } else {
                params.clear();
            }
            features.insert((sig.span.start, sig.span.end), FeatureFacts { root, params });
        }
        Self { features }
    }

    /// The facts of the feature whose function has the signature `sig`.
    pub fn of(&self, sig: &FunctionSig) -> Option<&FeatureFacts<'a>> {
        self.features.get(&(sig.span.start, sig.span.end))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::DimVec;

    fn with_graph<T>(src: &str, f: impl FnOnce(&CallGraph) -> T) -> T {
        let module = fs_syntax::parse_module(src).unwrap();
        let model = ModuleModel::build(&module);
        f(&CallGraph::build(&module, &model))
    }

    fn unit_of(graph: &CallGraph, name: &str) -> usize {
        let units = graph.units_named(name);
        assert_eq!(units.len(), 1, "{name} is one function: {units:?}");
        units[0]
    }

    fn targets<'a>(graph: &CallGraph<'_, 'a>, name: &str) -> Vec<Target<'a>> {
        graph.calls_of(unit_of(graph, name)).iter().map(|c| c.target).collect()
    }

    #[test]
    fn calls_are_resolved_the_way_the_module_sees_them() {
        with_graph(
            r#"FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");
Std::import(path : "onshape/std/geometry.fs", version : "3132.0");

function a(p) { return b(p) + Std::norm(p); }
function b(p) { return c(p)->size(); }
function c(p) { return p; }
const twice = function(x) { return x; };
export function user(context is Context, id is Id)
{
    a(twice(1));
    const opLoft = 1;
    opLoft(context, id, {});
}
"#,
            |graph| {
                assert_eq!(targets(graph, "a"), vec![Target::Local("b"), Target::Std("norm")]);
                // A pipe calls the function with its receiver for first argument.
                assert_eq!(targets(graph, "b"), vec![Target::Local("c"), Target::Std("size")]);
                assert_eq!(targets(graph, "user"), vec![Target::Local("a"), Target::Local("twice"), Target::Unknown]);
                // Callees before callers.
                let at = |name: &str| graph.order().iter().position(|&u| u == unit_of(graph, name)).unwrap();
                assert!(at("c") < at("b") && at("b") < at("a") && at("a") < at("user"));
            },
        );
    }

    #[test]
    fn a_call_cycle_is_marked_and_settles_after_the_rest() {
        with_graph(
            r#"function ping(p) { return pong(p); }
function pong(p) { return ping(p) - 1; }
function main() { return ping(1); }
function plain(p) { return p; }
"#,
            |graph| {
                assert!(graph.in_cycle(unit_of(graph, "ping")) && graph.in_cycle(unit_of(graph, "pong")));
                assert!(!graph.in_cycle(unit_of(graph, "main")) && graph.unsettled(unit_of(graph, "main")));
                assert!(!graph.unsettled(unit_of(graph, "plain")));
                let order: Vec<_> = graph.order().to_vec();
                assert_eq!(order.len(), 4);
            },
        );
    }

    #[test]
    fn every_unit_of_a_cycle_is_marked_whichever_is_read_first() {
        // The units are read from the last declared one: here `ping` is read first, and the cycle closes through it.
        with_graph(
            r#"function main() { return ping(1); }
function pong(p) { return ping(p) - 1; }
function ping(p) { return pong(p); }
function plain(p) { return p; }
"#,
            |graph| {
                assert!(graph.in_cycle(unit_of(graph, "ping")) && graph.in_cycle(unit_of(graph, "pong")));
                assert!(graph.unsettled(unit_of(graph, "ping")) && graph.unsettled(unit_of(graph, "pong")));
                assert!(!graph.in_cycle(unit_of(graph, "main")) && graph.unsettled(unit_of(graph, "main")));
                assert!(!graph.in_cycle(unit_of(graph, "plain")) && !graph.unsettled(unit_of(graph, "plain")));
            },
        );
    }

    fn facts<T>(src: &str, f: impl FnOnce(&FeatureFacts, &Module) -> T) -> T {
        let module = fs_syntax::parse_module(src).unwrap();
        let model = ModuleModel::build(&module);
        let facts = PreconditionFacts::build(&module, &model);
        let (_, _, sig, _) = crate::ast_util::features(&module).next().unwrap();
        f(facts.of(sig).unwrap(), &module)
    }

    const FEATURE: &str = r#"FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");
const B = { "minValue" : 0 * millimeter, "maxValue" : 1 * meter };
enum Mode { A, B }
predicate depthOf(d is map) { isLength(d.depth, B); }
annotation { "Feature Type Name" : "F" }
export const feat = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        isLength(definition.wall, B);
        isAngle(definition.tilt, B);
        isInteger(definition.count, B);
        definition.width->isLength(B);
        definition.flag is boolean;
        definition.name is string;
        definition.mode is Mode;
        is3dLengthVector(definition.origin);
        definition.points is array;
        for (var p in definition.points)
        {
            is2dPoint(p);
        }
        depthOf(definition);
        if (definition.count > 1)
        {
            isReal(definition.extra);
        }
    }
    { });
"#;

    #[test]
    fn the_precondition_establishes_what_each_parameter_is() {
        facts(FEATURE, |facts, _| {
            let length = ParamFact {
                tag: Some("ValueWithUnits".into()),
                dim: Some(ExprDim::Scalar(ScalarDim::Quantity(DimVec::LENGTH))),
                elem: None,
            };
            assert_eq!(facts.root(), "definition");
            assert_eq!(facts.param("wall"), Some(&length));
            // A piped specification is the same specification.
            assert_eq!(facts.param("width"), Some(&length));
            assert_eq!(facts.param("tilt").map(|f| f.dim), Some(Some(ExprDim::Scalar(ScalarDim::Quantity(DimVec::ANGLE)))));
            assert_eq!(facts.param("count").map(|f| f.tag.as_deref()), Some(Some("~number")));
            assert_eq!(facts.param("flag").map(|f| f.tag.as_deref()), Some(Some("~boolean")));
            assert_eq!(facts.param("name").map(|f| f.tag.as_deref()), Some(Some("~string")));
            assert_eq!(facts.param("mode").map(|f| f.tag.as_deref()), Some(Some("Mode")));
            assert_eq!(
                facts.param("origin").map(|f| f.dim),
                Some(Some(ExprDim::Vector(VectorDim::Uniform(ScalarDim::Quantity(DimVec::LENGTH)))))
            );
            // An array of lengths: said of the loop variable that stands for an element.
            let points = facts.param("points").unwrap();
            assert_eq!(points.tag.as_deref(), Some("~array"));
            // `is2dPoint`: "True for a single 2D length Vector" (vector.fs).
            assert_eq!(points.elem.as_deref(), facts.param("origin"));
            // Through a predicate of the module that takes the definition, and inside a condition.
            assert_eq!(facts.param("depth"), Some(&length));
            // Under a condition: not established for the body.
            assert_eq!(facts.param("extra"), None);
        });
    }

    #[test]
    fn a_parameter_the_body_assigns_is_not_what_the_precondition_established() {
        let src = r#"FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");
const B = { "minValue" : 0 * millimeter, "maxValue" : 1 * meter };
annotation { "Feature Type Name" : "F" }
export const feat = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        definition.axis is Query;
        isLength(definition.wall, B);
    }
    {
        definition.axis = try(evAxis(context, definition));
        return definition.wall;
    });
"#;
        facts(src, |facts, _| {
            assert_eq!(facts.param("axis"), None);
            assert!(facts.param("wall").is_some());
        });
        // A quantity predicate whose bounds argument is no specification fails: nothing is established.
        let unspec = src.replace("isLength(definition.wall, B);", "isLength(definition.wall, 5);");
        facts(&unspec, |facts, _| {
            assert_eq!(facts.param("axis"), None);
            assert_eq!(facts.param("wall"), None);
        });
        // The definition replaced as a whole: nothing is established.
        let whole = src.replace("definition.axis = try(evAxis(context, definition));", "definition = try(evAxis(context, definition));");
        facts(&whole, |facts, _| assert!(facts.param("wall").is_none()));
    }

    #[test]
    fn two_different_specifications_of_one_parameter_establish_nothing() {
        facts(
            &FEATURE.replace("isInteger(definition.count, B);", "definition.count is string; isInteger(definition.count, B);"),
            |facts, _| {
                assert_eq!(facts.param("count"), Some(&ParamFact::default()));
            },
        );
    }
}
