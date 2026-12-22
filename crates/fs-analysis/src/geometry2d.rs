//! Kernel-free pure-2D literal profile and loft section-table analysis.
//!
//! Covers statically checkable 2D geometric invariants without linking any
//! 3D B-rep kernel (`StubKernel` stays geometry-free):
//!
//! * **Drawn chains.** `skLineSegment` calls whose `start`/`end` are literal
//!   points and that form one closed chain in a block.
//! * **Literal arrays that reach a sketch loop.** A `const`
//!   array of literal points (a ring) or of literal sections is checked when
//!   its values flow -- as an argument, through local aliases, `append`, or a
//!   helper that returns what it is given -- into a parameter whose points a
//!   closed `skLineSegment` loop draws. A ring is checked for
//!   self-intersection, and so is every section of a table; when the sketches
//!   made from a table are lofted (`opLoft` over their regions), consecutive
//!   sections are compared as well (stations, winding, lateral jumps).
//!
//! Only data that reaches the pen is looked at: a coordinate table that a
//! function merely references while it also sketches or lofts is not geometry
//! and is left alone. What a helper does to its arguments is read from its own
//! body, never from its name.

use crate::ast_util::strip_paren;
use crate::const_eval::{ConstEval, ConstValue, LocalValue};
use crate::facts_ir::{Call, CallGraph};
use crate::model::{ModuleModel, NsKind};
use crate::operations::HelperSummary;
use crate::scope::literal_key;
use crate::units::DimVec;
use crate::{Budget, Finding};
use fs_syntax::ast::*;
use fs_syntax::visit::{self, Visitor};
use fs_syntax::Span;
use std::collections::{BTreeSet, HashMap, HashSet};

const MAX_POLYGON_VERTICES: usize = 512;
const GEOM_EPS: f64 = 1e-9;
/// Rounds of the analysis of the functions through which a sketch loop can be
/// reached. What a function finds feeds its callers', and a recursive group
/// needs a further round to settle.
const MAX_ROUNDS: usize = 6;
/// The functions that make a sketch.
const NEW_SKETCHES: [&str; 5] = ["newSketch", "newSketchOnPlane", "newSketchOnCurve", "newSketchOnFace", "newSketchCoordinateSystem"];

#[derive(Clone, Copy, Debug)]
struct Point2 {
    x: f64,
    y: f64,
}

#[derive(Clone, Debug)]
struct Section<'a> {
    /// The station as written (a length: in millimeters).
    pos: f64,
    /// The station in millimeters, where that is known.
    mm: Option<f64>,
    points: Vec<Point2>,
    span: Span,
    _marker: std::marker::PhantomData<&'a ()>,
}

pub fn check(
    module: &Module,
    model: &ModuleModel,
    calls: &CallGraph,
    helpers: &HashMap<String, HelperSummary>,
    budget: &Budget,
    out: &mut Vec<Finding>,
) {
    let mut consts = ConstEval::new(model);
    // 1. Chains of literal `skLineSegment` calls, and the pairwise-loft advisory.
    for (params, body) in bodies_read_on_their_own(calls) {
        if budget.exhausted() {
            return;
        }
        let callees = Callees::new(model, declared_names(params, body));
        check_inline_sk_line_segments(body, &callees, &mut consts, out);
        check_pairwise_loft_loop(body, &callees, helpers, out);
    }
    // 2. Literal arrays whose values reach a closed sketch loop.
    let mut flow = ProfileFlow::new(module, model);
    flow.run(budget);
    flow.report(budget, out);
}

/// The bodies the chain checks read on their own: every function body with a
/// signature in the call graph (a feature's function, a function or operator of
/// the module, a function a constant holds) that no other unit's body holds. A
/// function nested in one of them is read inside it, with the declarations of
/// the body that holds it. A predicate and a lambda have no signature: they are
/// read only inside a body that holds them, and so is a function nested in one
/// that nothing reads.
fn bodies_read_on_their_own<'a>(calls: &CallGraph<'_, 'a>) -> Vec<(&'a [Param], &'a Block)> {
    let held: Vec<Span> = calls.units().iter().map(|unit| unit.body.span()).collect();
    calls
        .units()
        .iter()
        .filter_map(|unit| {
            let sig = unit.sig?;
            let body = sig.body.span;
            let nested = held.iter().any(|other| *other != body && other.start <= body.start && body.end <= other.end);
            (!nested).then_some((unit.params, &sig.body))
        })
        .collect()
}

/// The expressions directly inside `e`. Those of a nested function or lambda
/// are not: that is another unit, read on its own.
fn child_exprs(e: &Expr) -> Vec<&Expr> {
    match &e.kind {
        ExprKind::Paren(i) | ExprKind::New(i) | ExprKind::Deref(i) | ExprKind::SafeDeref(i) => vec![i.as_ref()],
        ExprKind::Unary { expr, .. } | ExprKind::Try { expr, .. } => vec![expr.as_ref()],
        ExprKind::Binary { lhs, rhs, .. } => vec![lhs.as_ref(), rhs.as_ref()],
        ExprKind::Assign { target, value, .. } => vec![target.as_ref(), value.as_ref()],
        ExprKind::Ternary { cond, then, else_ } => vec![cond.as_ref(), then.as_ref(), else_.as_ref()],
        ExprKind::Is { expr, .. } | ExprKind::As { expr, .. } => vec![expr.as_ref()],
        ExprKind::Member { object, .. } => vec![object.as_ref()],
        ExprKind::Index { object, index, .. } => vec![object.as_ref(), index.as_ref()],
        ExprKind::Call { callee, args } => std::iter::once(callee.as_ref()).chain(args.iter()).collect(),
        ExprKind::Pipe { receiver, call } => vec![receiver.as_ref(), call.as_ref()],
        ExprKind::Array(items) => items.iter().collect(),
        ExprKind::Map(entries) | ExprKind::Switch { cases: entries, .. } => {
            let mut children = Vec::new();
            if let ExprKind::Switch { scrutinee, .. } = &e.kind {
                children.push(scrutinee.as_ref());
            }
            for entry in entries {
                children.push(&entry.key);
                children.push(&entry.value);
            }
            children
        }
        ExprKind::Number(_)
        | ExprKind::Str(_)
        | ExprKind::Bool(_)
        | ExprKind::Undefined
        | ExprKind::Ident(_)
        | ExprKind::Qualified { .. }
        | ExprKind::Lambda { .. }
        | ExprKind::Function(_) => Vec::new(),
    }
}

/// The plain names `e` mentions.
fn ident_names(e: &Expr) -> Vec<&str> {
    struct V<'a>(Vec<&'a str>);
    impl<'a> Visitor<'a> for V<'a> {
        fn visit_expr(&mut self, expr: &'a Expr) {
            if let ExprKind::Ident(name) = &expr.kind {
                self.0.push(name.as_str());
            }
            visit::walk_expr(self, expr);
        }
    }
    let mut v = V(Vec::new());
    v.visit_expr(e);
    v.0
}

/// The names a body declares (parameters, locals, loop and catch variables).
fn declared_names<'a>(params: &'a [Param], block: &'a Block) -> HashSet<&'a str> {
    struct V<'a>(HashSet<&'a str>);
    impl<'a> Visitor<'a> for V<'a> {
        fn visit_var_decl(&mut self, d: &'a VarDecl) {
            self.0.insert(d.name.name.as_str());
            visit::walk_var_decl(self, d);
        }
        fn visit_function_sig(&mut self, sig: &'a FunctionSig) {
            self.0.extend(sig.params.iter().map(|p| p.name.name.as_str()));
            visit::walk_function_sig(self, sig);
        }
        fn visit_expr(&mut self, e: &'a Expr) {
            if let ExprKind::Lambda { params, .. } = &e.kind {
                self.0.extend(params.iter().map(|p| p.name.name.as_str()));
            }
            visit::walk_expr(self, e);
        }
        fn visit_stmt(&mut self, s: &'a Stmt) {
            match &s.kind {
                StmtKind::ForIn { declared: true, key, value, .. } => {
                    if let Some(k) = key {
                        self.0.insert(k.name.as_str());
                    }
                    self.0.insert(value.name.as_str());
                }
                StmtKind::Try { catch: Some(c), .. } => {
                    if let Some(p) = &c.param {
                        self.0.insert(p.name.as_str());
                    }
                }
                _ => {}
            }
            visit::walk_stmt(self, s);
        }
    }
    let mut v = V(params.iter().map(|p| p.name.name.as_str()).collect());
    v.visit_block(block);
    v.0
}

/// The value of a field of a map literal.
fn field<'a>(entries: &'a [MapEntry], name: &str) -> Option<&'a Expr> {
    entries.iter().find(|entry| literal_key(&entry.key).as_deref() == Some(name)).map(|entry| &entry.value)
}

// ---------------------------------------------------------------------------
// Drawn chains: literal `skLineSegment` calls
// ---------------------------------------------------------------------------

/// Reads a callee the way the module resolves it: a parameter or local of the
/// body read shadows the module's functions and the Standard Library.
struct Callees<'m, 'a> {
    model: &'m ModuleModel<'a>,
    shadowed: HashSet<&'a str>,
}

impl<'m, 'a> Callees<'m, 'a> {
    fn new(model: &'m ModuleModel<'a>, shadowed: HashSet<&'a str>) -> Self {
        Self { model, shadowed }
    }

    fn shadows(&self, name: &str) -> bool {
        self.shadowed.contains(name) || !self.model.local_overloads(name).is_empty()
    }

    /// The Standard Library function called, when the callee is one (`f`, `Std::f`).
    fn std_name<'e>(&self, callee: &'e Expr) -> Option<&'e str> {
        match &strip_paren(callee).kind {
            ExprKind::Ident(name) if !self.shadows(name) && self.model.std_has(name) && self.model.is_std_symbol(name) => {
                Some(name.as_str())
            }
            ExprKind::Qualified { namespace, name }
                if self.model.namespaces.get(&namespace.name) == Some(&NsKind::Std) && self.model.ns_has(&namespace.name, &name.name) =>
            {
                Some(name.name.as_str())
            }
            _ => None,
        }
    }

    /// The Standard Library enum an expression names (`BooleanOperationType`).
    fn std_enum<'e>(&self, expr: &'e Expr) -> Option<&'e str> {
        match &strip_paren(expr).kind {
            ExprKind::Ident(name) if !self.shadows(name) && self.model.is_enum(name) && self.model.is_std_symbol(name) => {
                Some(name.as_str())
            }
            ExprKind::Qualified { namespace, name }
                if self.model.namespaces.get(&namespace.name) == Some(&NsKind::Std) && self.model.ns_has(&namespace.name, &name.name) =>
            {
                Some(name.name.as_str())
            }
            _ => None,
        }
    }

    /// The name of the module's function called, when the callee is an
    /// unshadowed name that is exactly one function of the module.
    fn local_function<'e>(&self, callee: &'e Expr) -> Option<&'e str> {
        match &strip_paren(callee).kind {
            ExprKind::Ident(name) if !self.shadowed.contains(name.as_str()) && self.model.local_overloads(name).len() == 1 => {
                Some(name.as_str())
            }
            _ => None,
        }
    }
}

fn check_inline_sk_line_segments<'m, 'a>(block: &Block, callees: &Callees<'m, 'a>, consts: &mut ConstEval<'m, 'a>, out: &mut Vec<Finding>) {
    struct InlineScan<'v, 'c, 'm, 'a, 'o> {
        callees: &'c Callees<'m, 'a>,
        consts: &'c mut ConstEval<'m, 'a>,
        out: &'o mut Vec<Finding>,
        _marker: std::marker::PhantomData<&'v ()>,
    }
    impl<'v> Visitor<'v> for InlineScan<'v, '_, '_, '_, '_> {
        fn visit_block(&mut self, block: &'v Block) {
            let mut segs: Vec<(Point2, Point2, Span)> = Vec::new();
            for stmt in &block.stmts {
                if let StmtKind::Expr(expr) = &stmt.kind {
                    if let Some((start, end)) = extract_sk_line_segment(expr, self.callees, &mut *self.consts) {
                        segs.push((start, end, expr.span));
                        continue;
                    }
                }
                flush_inline_chain(&mut segs, self.out);
                visit::walk_stmt(self, stmt);
            }
            flush_inline_chain(&mut segs, self.out);
        }
    }
    let mut scan = InlineScan { callees, consts, out, _marker: std::marker::PhantomData };
    scan.visit_block(block);
}

// ---------------------------------------------------------------------------
// Pairwise-loft advisory
// ---------------------------------------------------------------------------

/// Is the definition map of an `opBoolean` call a `UNION`?
fn union_operation(definition: &Expr, callees: &Callees) -> bool {
    let ExprKind::Map(entries) = &strip_paren(definition).kind else { return false };
    let Some(operation) = entries.iter().find(|en| literal_key(&en.key).as_deref() == Some("operationType")).map(|en| &en.value) else {
        return false;
    };
    let ExprKind::Member { object, name, safe: false } = &strip_paren(operation).kind else { return false };
    name.name == "UNION" && callees.std_enum(object) == Some("BooleanOperationType")
}

fn check_pairwise_loft_loop(block: &Block, callees: &Callees, helpers: &HashMap<String, HelperSummary>, out: &mut Vec<Finding>) {
    struct LoopFinder<'c, 'm, 'a, 'h> {
        callees: &'c Callees<'m, 'a>,
        helpers: &'h HashMap<String, HelperSummary>,
        loop_lofts: Vec<(Span, Option<String>)>,
        has_union: bool,
    }
    impl<'a> Visitor<'a> for LoopFinder<'_, '_, 'a, '_> {
        fn visit_stmt(&mut self, stmt: &'a Stmt) {
            match &stmt.kind {
                StmtKind::For { body, .. } | StmtKind::ForIn { body, .. } | StmtKind::While { body, .. } => {
                    let mut inner = InnerLoftScan { callees: self.callees, two_profile_lofts: Vec::new(), appended_var: None };
                    inner.visit_stmt(body);
                    for span in inner.two_profile_lofts {
                        self.loop_lofts.push((span, inner.appended_var.clone()));
                    }
                    visit::walk_stmt(self, stmt);
                }
                _ => visit::walk_stmt(self, stmt),
            }
        }
        fn visit_expr(&mut self, expr: &'a Expr) {
            if let Some((callee, args)) = Call::parts(expr) {
                match self.callees.std_name(callee) {
                    Some("opBoolean") => {
                        if args.get(2).is_some_and(|def| union_operation(def, self.callees)) {
                            self.has_union = true;
                        }
                    }
                    _ => {
                        // A helper that does nothing but union is a union, whatever its name.
                        if self
                            .callees
                            .local_function(callee)
                            .is_some_and(|name| self.helpers.get(name).is_some_and(HelperSummary::is_pure_union))
                        {
                            self.has_union = true;
                        }
                    }
                }
            }
            visit::walk_expr(self, expr);
        }
    }
    struct InnerLoftScan<'c, 'm, 'a> {
        callees: &'c Callees<'m, 'a>,
        two_profile_lofts: Vec<Span>,
        appended_var: Option<String>,
    }
    impl<'a> Visitor<'a> for InnerLoftScan<'_, '_, 'a> {
        fn visit_expr(&mut self, expr: &'a Expr) {
            match &expr.kind {
                ExprKind::Call { .. } | ExprKind::Pipe { .. } => {
                    if let Some((callee, args)) = Call::parts(expr) {
                        let two_profiles = args.get(2).is_some_and(|def| match &strip_paren(def).kind {
                            ExprKind::Map(entries) => entries.iter().any(|en| {
                                literal_key(&en.key).as_deref() == Some("profileSubqueries")
                                    && matches!(&strip_paren(&en.value).kind, ExprKind::Array(items) if items.len() == 2)
                            }),
                            _ => false,
                        });
                        if two_profiles && self.callees.std_name(callee) == Some("opLoft") {
                            self.two_profile_lofts.push(expr.span);
                        }
                    }
                }
                ExprKind::Assign { op: AssignOp::Assign, target, value } => {
                    if let ExprKind::Ident(tname) = &strip_paren(target).kind {
                        if let Some((callee, args)) = Call::parts(value) {
                            if self.callees.std_name(callee) == Some("append")
                                && args.first().is_some_and(|a| matches!(&strip_paren(a).kind, ExprKind::Ident(an) if an == tname))
                            {
                                self.appended_var = Some(tname.clone());
                            }
                        }
                    }
                }
                _ => {}
            }
            visit::walk_expr(self, expr);
        }
    }
    let mut finder = LoopFinder { callees, helpers, loop_lofts: Vec::new(), has_union: false };
    finder.visit_block(block);
    if finder.has_union {
        for (span, appended) in finder.loop_lofts {
            if appended.is_some() {
                out.push(Finding::new(
                    "loft-pairwise-span-union",
                    span,
                    "pairwise two-profile `opLoft` loop unioned afterward; a single multi-section `opLoft` avoids coincident-face span unions",
                ));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Literal arrays that reach a sketch loop
// ---------------------------------------------------------------------------

/// A `const` array literal: a ring of literal points, or a table of literal sections.
struct Literal<'a> {
    name: &'a str,
    init: &'a Expr,
    /// The function it is declared in (`None`: at the module's top level).
    unit: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Ring,
    Table,
}

impl Kind {
    /// Where the points of a literal of this kind are.
    fn points(self) -> Shape {
        match self {
            Kind::Ring => Shape::Elem,
            Kind::Table => Shape::ElemPartElem,
        }
    }
}

/// Is `init` a literal this pass can check?
fn literal_kind(consts: &mut ConstEval, init: &Expr, declared: Option<&HashSet<&str>>) -> Option<Kind> {
    let ExprKind::Array(items) = &strip_paren(init).kind else { return None };
    if (4..=MAX_POLYGON_VERTICES).contains(&items.len()) && items.iter().all(|item| point2(consts, item, declared).is_some()) {
        return Some(Kind::Ring);
    }
    extract_section_table(consts, items, declared, &HashMap::new()).is_some().then_some(Kind::Table)
}

/// How a value stands to the array it comes from. The array is a table of
/// sections (each a map with a ring of points) or a ring of points; for a
/// parameter it is whatever the caller passes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Shape {
    /// The array itself, or an array of its sections.
    Same,
    /// An element of the array: a section, or a point when the array is a ring.
    Elem,
    /// A member of the array, when it is a section.
    Part,
    /// A member of an element: the ring of a section.
    ElemPart,
    /// An element of a member of the array: a point of its ring.
    PartElem,
    /// An element of a member of an element: a point of a section's ring.
    ElemPartElem,
}

impl Shape {
    /// The shape of what stands at `rel` to a value that stands at `self` to the array.
    fn then(self, rel: Shape) -> Option<Shape> {
        match (self, rel) {
            (_, Shape::Same) => Some(self),
            (Shape::Same, _) => Some(rel),
            (Shape::Elem, Shape::Part) => Some(Shape::ElemPart),
            (Shape::Elem, Shape::PartElem) => Some(Shape::ElemPartElem),
            (Shape::Part, Shape::Elem) => Some(Shape::PartElem),
            (Shape::ElemPart, Shape::Elem) => Some(Shape::ElemPartElem),
            _ => None,
        }
    }

    /// The shape of a container of values of this shape: the ring of its points, the array of its sections.
    fn around(self) -> Option<Shape> {
        match self {
            Shape::PartElem => Some(Shape::Part),
            Shape::ElemPartElem => Some(Shape::ElemPart),
            Shape::Elem => Some(Shape::Same),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Origin {
    /// A `const` array literal ([`Literal`]).
    Literal(usize),
    /// A parameter of the function being read.
    Param(usize),
}

/// What a value holds, and where it came from.
type Flows = BTreeSet<(Origin, Shape)>;

fn shifted(flows: Flows, step: Shape) -> Flows {
    flows.into_iter().filter_map(|(origin, shape)| shape.then(step).map(|shifted| (origin, shifted))).collect()
}

fn around(flows: Flows) -> Flows {
    flows.into_iter().filter_map(|(origin, shape)| shape.around().map(|around| (origin, around))).collect()
}

/// An array literal: a ring of points, or an array of the sections of the arrays its elements are sections of.
fn array_of(items: impl IntoIterator<Item = Flows>) -> Flows {
    let mut out = Flows::new();
    for (origin, shape) in items.into_iter().flatten() {
        match shape {
            // Points make the array the ring of the section that owns them.
            Shape::PartElem | Shape::ElemPartElem => {
                out.extend(shape.around().map(|ring| (origin, ring)));
            }
            Shape::Elem => {
                out.insert((origin, Shape::Same));
            }
            _ => {}
        }
    }
    out
}

/// A map literal: a section rebuilt from a ring or another member of a section.
fn map_of(values: impl IntoIterator<Item = Flows>) -> Flows {
    let mut out = Flows::new();
    for (origin, shape) in values.into_iter().flatten() {
        match shape {
            Shape::Part => {
                out.insert((origin, Shape::Same));
            }
            Shape::ElemPart => {
                out.insert((origin, Shape::Elem));
            }
            _ => {}
        }
    }
    out
}

/// A parameter through whose points a closed sketch loop draws them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Sink {
    /// A bit per shape of the drawn points, relative to the argument ([`Sink::bit`]).
    shapes: u8,
    /// Whether the sketches the points are drawn in are lofted.
    lofted: bool,
}

impl Sink {
    const fn bit(shape: Shape) -> Option<u8> {
        match shape {
            Shape::Elem => Some(1),
            Shape::PartElem => Some(2),
            Shape::ElemPartElem => Some(4),
            _ => None,
        }
    }

    fn with(mut self, shape: Shape, lofted: bool) -> Self {
        if let Some(bit) = Self::bit(shape) {
            self.shapes |= bit;
        }
        self.lofted |= lofted;
        self
    }

    fn shapes(self) -> impl Iterator<Item = Shape> {
        [Shape::Elem, Shape::PartElem, Shape::ElemPartElem]
            .into_iter()
            .filter(move |shape| self.shapes & Self::bit(*shape).unwrap_or(0) != 0)
    }
}

/// What a function does to the points of the arrays it is given, read from its body.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Summary {
    /// Per parameter: the points a closed sketch loop draws through it, and whether those sketches are lofted.
    sinks: Vec<Option<Sink>>,
    /// Per parameter: how the returned value stands to it.
    returns_from: Vec<BTreeSet<Shape>>,
    /// The parameters that are the IDs of the sketches this function lofts.
    lofted_ids: BTreeSet<usize>,
    /// The parameters that are the sketches the loops of this function draw in.
    sketch_handles: BTreeSet<usize>,
}

/// The sketches a function lofts.
struct Lofting<'a> {
    /// The names (locals, parameters) of the IDs of the sketches whose regions its `opLoft` takes.
    ids: BTreeSet<&'a str>,
    /// The names of the sketch values it made under a lofted ID.
    handles: BTreeSet<&'a str>,
}

#[derive(Clone, Copy)]
enum Body<'a> {
    Block(&'a Block),
    Expr(&'a Expr),
}

/// One function body: a named function, a function or lambda expression, or a feature's function.
struct Unit<'a> {
    name: Option<&'a str>,
    params: &'a [Param],
    body: Body<'a>,
    /// Its parameters and locals: they shadow the module's names.
    declared: HashSet<&'a str>,
    /// It draws with `skLineSegment` itself.
    has_sketch: bool,
    /// The names it calls.
    callees: Vec<&'a str>,
}

enum Resolved<'e> {
    Std(&'e str),
    Local(usize),
    Unknown,
}

struct Binding<'a> {
    flows: Flows,
    /// The initializer of a `const`: an alias of a ring index stands for it.
    init: Option<&'a Expr>,
}

/// The read of one function body.
struct Walk<'a> {
    unit: usize,
    /// Lexical scopes, innermost last.
    frames: Vec<HashMap<&'a str, Binding<'a>>>,
    /// The loops being read, innermost last.
    loops: Vec<&'a Stmt>,
    lofting: Lofting<'a>,
    summary: Summary,
}

impl<'a> Walk<'a> {
    fn binding(&self, name: &str) -> Option<&Binding<'a>> {
        self.frames.iter().rev().find_map(|frame| frame.get(name))
    }

    fn declare(&mut self, name: &'a str, flows: Flows, init: Option<&'a Expr>) {
        if let Some(frame) = self.frames.last_mut() {
            frame.insert(name, Binding { flows, init });
        }
    }

    /// Give the local `name` other contents; a name out of scope is left alone.
    fn assign(&mut self, name: &str, flows: Flows) {
        let frame = self.frames.iter_mut().rev().find(|frame| frame.contains_key(name));
        if let Some(binding) = frame.and_then(|frame| frame.get_mut(name)) {
            binding.flows = flows;
        }
    }
}

struct ProfileFlow<'a, 'm> {
    module: &'a Module,
    model: &'m ModuleModel<'a>,
    consts: ConstEval<'m, 'a>,
    units: Vec<Unit<'a>>,
    /// The units holding a function of that name.
    named: HashMap<&'a str, Vec<usize>>,
    literals: Vec<Literal<'a>>,
    by_name: HashMap<&'a str, usize>,
    /// `const A = B;` at top level.
    aliases: HashMap<&'a str, &'a str>,
    /// Local literals, by the start of their declaration.
    local_literals: HashMap<u32, usize>,
    kinds: Vec<Option<Kind>>,
    summaries: Vec<Summary>,
    /// The units through which a sketch loop can be reached.
    relevant: Vec<bool>,
    /// The units read once and for all: they reach no sketch loop.
    settled: Vec<bool>,
    /// Per literal: `Some(lofted)` once its points reach a sketch loop.
    ground: Vec<Option<bool>>,
}

/// Collects the function bodies of a module.
struct Collector<'a> {
    units: Vec<Unit<'a>>,
    pending: Vec<(Option<&'a str>, &'a [Param], Body<'a>)>,
    literals: Vec<Literal<'a>>,
    by_name: HashMap<&'a str, usize>,
    aliases: HashMap<&'a str, &'a str>,
}

fn lambda_body(body: &LambdaBody) -> Body<'_> {
    match body {
        LambdaBody::Expr(expr) => Body::Expr(expr),
        LambdaBody::Block(block) => Body::Block(block),
    }
}

impl<'a> Visitor<'a> for Collector<'a> {
    fn visit_item(&mut self, item: &'a Item) {
        match &item.kind {
            ItemKind::Function(f) => self.pending.push((Some(f.name.name.as_str()), f.sig.params.as_slice(), Body::Block(&f.sig.body))),
            ItemKind::Operator(o) => self.pending.push((None, o.sig.params.as_slice(), Body::Block(&o.sig.body))),
            ItemKind::Predicate(p) => self.pending.push((None, p.params.as_slice(), Body::Block(&p.body))),
            ItemKind::Const(d) | ItemKind::Var(d) => {
                let Some(init) = &d.init else { return };
                let name = matches!(&item.kind, ItemKind::Const(_)).then_some(d.name.name.as_str());
                match &strip_paren(init).kind {
                    // A function a constant holds is called by the constant's name.
                    ExprKind::Function(sig) => self.pending.push((name, sig.params.as_slice(), Body::Block(&sig.body))),
                    ExprKind::Lambda { params, body, .. } => self.pending.push((name, params.as_slice(), lambda_body(body))),
                    ExprKind::Array(_) => {
                        // The first declaration of a name is the one a reader meets.
                        if let Some(name) = name.filter(|name| !self.by_name.contains_key(name)) {
                            let idx = self.literals.len();
                            self.by_name.insert(name, idx);
                            self.literals.push(Literal { name, init, unit: None });
                        }
                    }
                    ExprKind::Ident(target) => {
                        if let Some(name) = name {
                            self.aliases.entry(name).or_insert(target.as_str());
                        }
                    }
                    _ => {}
                }
                // A feature's function, or any other function in the constant's value.
                if !matches!(&strip_paren(init).kind, ExprKind::Function(_) | ExprKind::Lambda { .. }) {
                    let mut scan = UnitScan::default();
                    scan.visit_expr(init);
                    self.pending.extend(scan.pending);
                }
            }
            _ => {}
        }
    }
}

/// Reads one function body as the module sees it: what it declares, what it
/// draws with, whom it calls, and the functions nested in it.
#[derive(Default)]
struct UnitScan<'a> {
    declared: HashSet<&'a str>,
    has_sketch: bool,
    callees: Vec<&'a str>,
    pending: Vec<(Option<&'a str>, &'a [Param], Body<'a>)>,
}

impl<'a> UnitScan<'a> {
    fn callee(&mut self, callee: &'a Expr) {
        let name = match &strip_paren(callee).kind {
            ExprKind::Ident(name) => name.as_str(),
            ExprKind::Qualified { name, .. } => name.name.as_str(),
            _ => return,
        };
        self.callees.push(name);
        if name == "skLineSegment" {
            self.has_sketch = true;
        }
    }
}

impl<'a> Visitor<'a> for UnitScan<'a> {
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
            ExprKind::Function(sig) => {
                self.pending.push((None, sig.params.as_slice(), Body::Block(&sig.body)));
                return;
            }
            ExprKind::Lambda { params, body, .. } => {
                self.pending.push((None, params.as_slice(), lambda_body(body)));
                return;
            }
            ExprKind::Call { callee, .. } => self.callee(callee),
            ExprKind::Pipe { call, .. } => {
                if let ExprKind::Call { callee, .. } = &call.kind {
                    self.callee(callee);
                }
            }
            _ => {}
        }
        visit::walk_expr(self, expr);
    }
}

/// Reads which sketches a function lofts.
struct LoftScan<'c, 'a, 'm> {
    ctx: &'c mut ProfileFlow<'a, 'm>,
    unit: usize,
    /// The sketch values the function made, by the name of their ID.
    sketch_ids: HashMap<&'a str, &'a str>,
    /// The arrays of sketch regions the function built, by variable: the IDs of the sketches.
    region_queries: HashMap<&'a str, BTreeSet<&'a str>>,
    /// The names of the IDs of the sketches whose regions an `opLoft` takes.
    ids: BTreeSet<&'a str>,
}

impl<'a> Visitor<'a> for LoftScan<'_, 'a, '_> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        if let StmtKind::Const(d) = &stmt.kind {
            if let Some((callee, args)) = d.init.as_ref().and_then(Call::parts) {
                if let Resolved::Std(name) = self.ctx.resolve(self.unit, callee) {
                    if NEW_SKETCHES.contains(&name) {
                        if let Some(ExprKind::Ident(id)) = args.get(1).map(|arg| &strip_paren(arg).kind) {
                            if self.declared(id) {
                                self.sketch_ids.insert(d.name.name.as_str(), id.as_str());
                            }
                        }
                    }
                }
            }
        }
        visit::walk_stmt(self, stmt);
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        match &expr.kind {
            ExprKind::Function(_) | ExprKind::Lambda { .. } => return,
            ExprKind::Assign { op: AssignOp::Assign, target, value } => {
                if let ExprKind::Ident(name) = &strip_paren(target).kind {
                    if self.declared(name) {
                        let mut ids = BTreeSet::new();
                        self.region_ids(value, &mut ids);
                        // A variable given other contents holds other sketches' regions.
                        if ids.is_empty() {
                            self.region_queries.remove(name.as_str());
                        } else {
                            self.region_queries.insert(name.as_str(), ids);
                        }
                    }
                }
            }
            ExprKind::Call { .. } | ExprKind::Pipe { .. } => {
                if let Some((callee, args)) = Call::parts(expr) {
                    match self.ctx.resolve(self.unit, callee) {
                        Resolved::Std("opLoft") => self.loft(args.get(2).copied()),
                        Resolved::Local(unit) => self.lofted_arguments(unit, &args),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        visit::walk_expr(self, expr);
    }
}

impl<'a> LoftScan<'_, 'a, '_> {
    fn declared(&self, name: &str) -> bool {
        self.ctx.units.get(self.unit).is_some_and(|unit| unit.declared.contains(name))
    }

    /// The IDs of the sketches a caller of this function lofts, passed as its arguments.
    fn lofted_arguments(&mut self, unit: usize, args: &[&'a Expr]) {
        let params: Vec<usize> = self.ctx.summaries.get(unit).map(|s| s.lofted_ids.iter().copied().collect()).unwrap_or_default();
        for param in params {
            if let Some(ExprKind::Ident(name)) = args.get(param).map(|arg| &strip_paren(arg).kind) {
                self.ids.insert(name.as_str());
            }
        }
    }

    /// The IDs of the sketches whose regions an expression holds (`qSketchRegion(id)`).
    fn region_ids(&self, expr: &'a Expr, ids: &mut BTreeSet<&'a str>) {
        if let Some((callee, args)) = Call::parts(expr) {
            if let Resolved::Std("qSketchRegion") = self.ctx.resolve(self.unit, callee) {
                if let Some(ExprKind::Ident(id)) = args.first().map(|arg| &strip_paren(arg).kind) {
                    if self.declared(id) {
                        ids.insert(id.as_str());
                    }
                }
            }
        }
        for child in child_exprs(expr) {
            self.region_ids(child, ids);
        }
    }

    /// The sketches whose regions the `profileSubqueries` of an `opLoft` are.
    fn loft(&mut self, definition: Option<&'a Expr>) {
        let profiles = definition.map(|definition| &strip_paren(definition).kind).and_then(|definition| match definition {
            ExprKind::Map(entries) => field(entries, "profileSubqueries"),
            _ => None,
        });
        let Some(profiles) = profiles else { return };
        let mut ids = BTreeSet::new();
        self.region_ids(profiles, &mut ids);
        for name in ident_names(profiles) {
            if let Some(built) = self.region_queries.get(name) {
                ids.extend(built.iter().copied());
            }
        }
        self.ids.extend(ids);
    }
}

impl<'a, 'm> ProfileFlow<'a, 'm> {
    fn new(module: &'a Module, model: &'m ModuleModel<'a>) -> Self {
        let mut collector =
            Collector { units: Vec::new(), pending: Vec::new(), literals: Vec::new(), by_name: HashMap::new(), aliases: HashMap::new() };
        collector.visit_module(module);
        while let Some((name, params, body)) = collector.pending.pop() {
            let mut scan = UnitScan { declared: params.iter().map(|p| p.name.name.as_str()).collect(), ..UnitScan::default() };
            match &body {
                Body::Block(block) => scan.visit_block(block),
                Body::Expr(expr) => scan.visit_expr(expr),
            }
            collector.pending.extend(scan.pending);
            let UnitScan { declared, has_sketch, callees, .. } = scan;
            collector.units.push(Unit { name, params, body, declared, has_sketch, callees });
        }
        let mut named: HashMap<&str, Vec<usize>> = HashMap::new();
        for (idx, unit) in collector.units.iter().enumerate() {
            if let Some(name) = unit.name {
                named.entry(name).or_default().push(idx);
            }
        }
        let units = collector.units.len();
        let literals = collector.literals.len();
        Self {
            module,
            model,
            consts: ConstEval::new(model),
            units: collector.units,
            named,
            literals: collector.literals,
            by_name: collector.by_name,
            aliases: collector.aliases,
            local_literals: HashMap::new(),
            kinds: vec![None; literals],
            summaries: vec![Summary::default(); units],
            relevant: vec![false; units],
            settled: vec![false; units],
            ground: vec![None; literals],
        }
    }

    fn run(&mut self, budget: &Budget) {
        // A unit reaches a sketch loop when it draws one, or calls (by name) a unit that does.
        self.relevant = self.units.iter().map(|unit| unit.has_sketch).collect();
        loop {
            let mut next = self.relevant.clone();
            let mut changed = false;
            for (idx, unit) in self.units.iter().enumerate() {
                let reaches = unit.callees.iter().any(|callee| {
                    self.named.get(callee).is_some_and(|callees| callees.iter().any(|callee| self.relevant.get(*callee) == Some(&true)))
                });
                if reaches {
                    if let Some(slot) = next.get_mut(idx) {
                        changed |= !*slot;
                        *slot = true;
                    }
                }
            }
            self.relevant = next;
            if !changed {
                break;
            }
        }
        // Callees first, so that a function is read once its helpers are known.
        let mut order = Vec::new();
        let mut seen = vec![false; self.units.len()];
        for root in 0..self.units.len() {
            self.post_order(root, &mut seen, &mut order);
        }
        for _ in 0..MAX_ROUNDS {
            let mut changed = false;
            for &unit in &order {
                if budget.exhausted() {
                    return;
                }
                let summary = self.analyze(unit);
                if self.summaries.get(unit) != Some(&summary) {
                    if let Some(slot) = self.summaries.get_mut(unit) {
                        *slot = summary;
                    }
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
    }

    /// The functions `root` calls that reach a sketch loop, each after those it calls.
    fn post_order(&self, root: usize, seen: &mut [bool], order: &mut Vec<usize>) {
        if self.relevant.get(root) != Some(&true) || seen.get(root) == Some(&true) {
            return;
        }
        struct Frame {
            unit: usize,
            next: usize,
        }
        if let Some(slot) = seen.get_mut(root) {
            *slot = true;
        }
        let mut stack = vec![Frame { unit: root, next: 0 }];
        while let Some(frame) = stack.last_mut() {
            let callees: Vec<usize> = self
                .units
                .get(frame.unit)
                .map(|unit| {
                    unit.callees
                        .iter()
                        .filter_map(|callee| self.named.get(*callee))
                        .flatten()
                        .copied()
                        .filter(|callee| self.relevant.get(*callee) == Some(&true))
                        .collect()
                })
                .unwrap_or_default();
            let child = loop {
                match callees.get(frame.next).copied() {
                    Some(callee) => {
                        frame.next = frame.next.saturating_add(1);
                        if seen.get(callee) != Some(&true) {
                            if let Some(slot) = seen.get_mut(callee) {
                                *slot = true;
                            }
                            break Some(callee);
                        }
                    }
                    None => break None,
                }
            };
            match child {
                Some(callee) => stack.push(Frame { unit: callee, next: 0 }),
                None => {
                    let unit = frame.unit;
                    stack.pop();
                    order.push(unit);
                }
            }
        }
    }

    /// Read once a function that reaches no sketch loop: its callers only ask what it returns.
    fn settle(&mut self, unit: usize) {
        if self.settled.get(unit) == Some(&true) {
            return;
        }
        if let Some(slot) = self.settled.get_mut(unit) {
            *slot = true;
        }
        let summary = self.analyze(unit);
        if let Some(slot) = self.summaries.get_mut(unit) {
            *slot = summary;
        }
    }

    fn resolve<'e>(&self, unit: usize, callee: &'e Expr) -> Resolved<'e> {
        match &strip_paren(callee).kind {
            ExprKind::Ident(name) => {
                if self.units.get(unit).is_some_and(|unit| unit.declared.contains(name.as_str())) {
                    return Resolved::Unknown;
                }
                match self.named.get(name.as_str()) {
                    Some(callees) => match callees.as_slice() {
                        [callee] => Resolved::Local(*callee),
                        _ => Resolved::Unknown,
                    },
                    None => match self.std_name(name) {
                        Some(name) => Resolved::Std(name),
                        None => Resolved::Unknown,
                    },
                }
            }
            ExprKind::Qualified { namespace, name } => match self.std_qualified(namespace, name) {
                Some(name) => Resolved::Std(name),
                None => Resolved::Unknown,
            },
            _ => Resolved::Unknown,
        }
    }

    fn std_name<'e>(&self, name: &'e str) -> Option<&'e str> {
        (self.model.std_has(name) && self.model.is_std_symbol(name)).then_some(name)
    }

    fn std_qualified<'e>(&self, namespace: &'e Ident, name: &'e Ident) -> Option<&'e str> {
        (self.model.namespaces.get(&namespace.name) == Some(&NsKind::Std) && self.model.ns_has(&namespace.name, &name.name))
            .then_some(name.name.as_str())
    }

    /// What the top-level constant `name` holds.
    fn global_flows(&self, name: &str) -> Option<Flows> {
        let mut name = name;
        for _ in 0..4 {
            if let Some(&literal) = self.by_name.get(name) {
                return Some(BTreeSet::from([(Origin::Literal(literal), Shape::Same)]));
            }
            name = *self.aliases.get(name)?;
        }
        None
    }

    fn kind(&mut self, literal: usize) -> Option<Kind> {
        if let Some(kind) = self.kinds.get(literal).copied().flatten() {
            return Some(kind);
        }
        let kind = self
            .literals
            .get(literal)
            .and_then(|literal| literal_kind(&mut self.consts, literal.init, declared_of(&self.units, literal.unit)));
        if let Some(slot) = self.kinds.get_mut(literal) {
            *slot = kind;
        }
        kind
    }

    /// The points of `origin` are drawn by a closed sketch loop.
    fn reaches_pen(&mut self, summary: &mut Summary, origin: Origin, points: Shape, lofted: bool) {
        match origin {
            Origin::Param(param) => {
                if let Some(slot) = summary.sinks.get_mut(param) {
                    *slot = Some(slot.unwrap_or_default().with(points, lofted));
                }
            }
            Origin::Literal(literal) => {
                // A ring's points are its elements; a table's are in its sections.
                if self.kind(literal).is_some_and(|kind| kind.points() == points) {
                    if let Some(slot) = self.ground.get_mut(literal) {
                        *slot = Some(slot.unwrap_or(false) || lofted);
                    }
                }
            }
        }
    }

    fn param_index(&self, unit: usize, name: &str) -> Option<usize> {
        self.units.get(unit)?.params.iter().position(|param| param.name.name == name)
    }

    /// The parameter the ID of the sketch is passed as: the sketch a caller
    /// makes, and this function draws in or lofts.
    fn sketch_id_param(&self, unit: usize) -> Option<usize> {
        let params = self.units.get(unit)?.params;
        params
            .iter()
            .position(|param| param.ty.as_ref().is_some_and(|t| t.name == "Id"))
            .or_else(|| params.iter().position(|param| param.ty.is_none() && (param.name.name == "id" || param.name.name.ends_with("Id"))))
    }

    /// Read a function: what it lofts, then what its parameters carry and what it returns.
    fn analyze(&mut self, unit: usize) -> Summary {
        let Some(params) = self.units.get(unit).map(|unit| unit.params) else { return Summary::default() };
        let mut lofted_ids = BTreeSet::new();
        let lofting = self.lofting(unit, &mut lofted_ids);
        let mut walk = Walk {
            unit,
            frames: vec![HashMap::new()],
            loops: Vec::new(),
            lofting,
            summary: Summary {
                sinks: vec![None; params.len()],
                returns_from: vec![BTreeSet::new(); params.len()],
                lofted_ids,
                sketch_handles: BTreeSet::new(),
            },
        };
        if let Some(frame) = walk.frames.first_mut() {
            for (idx, param) in params.iter().enumerate() {
                frame.insert(param.name.name.as_str(), Binding { flows: BTreeSet::from([(Origin::Param(idx), Shape::Same)]), init: None });
            }
        }
        let body: Option<Body<'a>> = self.units.get(unit).map(|unit| unit.body);
        match body {
            Some(Body::Block(block)) => read_block(self, &mut walk, block),
            Some(Body::Expr(expr)) => {
                flows_of(self, &mut walk, expr);
            }
            None => {}
        }
        walk.summary
    }

    /// Which sketches of a function are lofted: those whose regions an
    /// `opLoft` of its body takes, and those a helper lofts for it.
    fn lofting(&mut self, unit: usize, lofted_ids: &mut BTreeSet<usize>) -> Lofting<'a> {
        let body: Option<Body<'a>> = self.units.get(unit).map(|unit| unit.body);
        let mut scan = LoftScan { ctx: self, unit, sketch_ids: HashMap::new(), region_queries: HashMap::new(), ids: BTreeSet::new() };
        match body {
            Some(Body::Block(block)) => scan.visit_block(block),
            Some(Body::Expr(expr)) => scan.visit_expr(expr),
            None => {}
        }
        let LoftScan { sketch_ids, ids, .. } = scan;
        let handles = sketch_ids.iter().filter(|(_, id)| ids.contains(*id)).map(|(handle, _)| *handle).collect();
        for name in &ids {
            if let Some(param) = self.param_index(unit, name) {
                lofted_ids.insert(param);
            }
        }
        Lofting { ids, handles }
    }

    fn report(&mut self, budget: &Budget, out: &mut Vec<Finding>) {
        let stations = station_units(self.module, &mut self.consts);
        for (idx, literal) in self.literals.iter().enumerate() {
            if budget.exhausted() {
                return;
            }
            if let Some(Some(lofted)) = self.ground.get(idx) {
                let declared = declared_of(&self.units, literal.unit);
                check_literal_table_or_ring(&mut self.consts, literal.init, literal.name, declared, *lofted, &stations, out);
            }
        }
    }
}

fn read_block<'a, 'm>(ctx: &mut ProfileFlow<'a, 'm>, walk: &mut Walk<'a>, block: &'a Block) {
    walk.frames.push(HashMap::new());
    for stmt in &block.stmts {
        read_stmt(ctx, walk, stmt);
    }
    walk.frames.pop();
}

/// Read a statement in a scope of its own (a branch of an `if`).
fn scoped<'a, 'm>(ctx: &mut ProfileFlow<'a, 'm>, walk: &mut Walk<'a>, stmt: &'a Stmt) {
    walk.frames.push(HashMap::new());
    read_stmt(ctx, walk, stmt);
    walk.frames.pop();
}

fn read_stmt<'a, 'm>(ctx: &mut ProfileFlow<'a, 'm>, walk: &mut Walk<'a>, stmt: &'a Stmt) {
    match &stmt.kind {
        StmtKind::Const(d) | StmtKind::Var(d) => {
            let flows = d.init.as_ref().map_or_else(Flows::new, |init| declaration_flows(ctx, walk, d, init));
            let init = if matches!(stmt.kind, StmtKind::Const(_)) { d.init.as_ref() } else { None };
            walk.declare(d.name.name.as_str(), flows, init);
        }
        StmtKind::Expr(expr) | StmtKind::Throw(Some(expr)) => {
            flows_of(ctx, walk, expr);
        }
        StmtKind::Block(inner) => read_block(ctx, walk, inner),
        StmtKind::If { cond, then, else_ } => {
            flows_of(ctx, walk, cond);
            scoped(ctx, walk, then);
            if let Some(else_stmt) = else_ {
                scoped(ctx, walk, else_stmt);
            }
        }
        StmtKind::For { init, cond, step, body } => {
            walk.frames.push(HashMap::new());
            if let Some(init) = init {
                match init.as_ref() {
                    ForInit::Var(d) => {
                        if let Some(expr) = &d.init {
                            flows_of(ctx, walk, expr);
                        }
                        walk.declare(d.name.name.as_str(), Flows::new(), None);
                    }
                    ForInit::Expr(expr) => {
                        flows_of(ctx, walk, expr);
                    }
                }
            }
            if let Some(cond) = cond {
                flows_of(ctx, walk, cond);
            }
            if let Some(step) = step {
                flows_of(ctx, walk, step);
            }
            walk.loops.push(stmt);
            read_stmt(ctx, walk, body);
            walk.loops.pop();
            walk.frames.pop();
        }
        StmtKind::ForIn { declared, key, value, iter, body } => {
            let elements = shifted(flows_of(ctx, walk, iter), Shape::Elem);
            walk.frames.push(HashMap::new());
            if *declared {
                if let Some(key) = key {
                    walk.declare(key.name.as_str(), Flows::new(), None);
                }
                walk.declare(value.name.as_str(), elements, None);
            }
            walk.loops.push(stmt);
            read_stmt(ctx, walk, body);
            walk.loops.pop();
            walk.frames.pop();
        }
        StmtKind::While { cond, body } => {
            flows_of(ctx, walk, cond);
            walk.frames.push(HashMap::new());
            walk.loops.push(stmt);
            read_stmt(ctx, walk, body);
            walk.loops.pop();
            walk.frames.pop();
        }
        StmtKind::Try { body, catch, .. } => {
            read_block(ctx, walk, body);
            if let Some(catch) = catch {
                walk.frames.push(HashMap::new());
                if let Some(param) = &catch.param {
                    walk.declare(param.name.as_str(), Flows::new(), None);
                }
                read_block(ctx, walk, &catch.body);
                walk.frames.pop();
            }
        }
        StmtKind::Return(Some(expr)) => {
            for (origin, shape) in flows_of(ctx, walk, expr) {
                if let Origin::Param(param) = origin {
                    if let Some(slot) = walk.summary.returns_from.get_mut(param) {
                        slot.insert(shape);
                    }
                }
            }
        }
        _ => {}
    }
}

/// What a declaration holds: a local `const` array of literal points or
/// sections is a literal of its own; any other array is read from its elements.
fn declaration_flows<'a, 'm>(ctx: &mut ProfileFlow<'a, 'm>, walk: &mut Walk<'a>, decl: &'a VarDecl, init: &'a Expr) -> Flows {
    let ExprKind::Array(items) = &strip_paren(init).kind else { return flows_of(ctx, walk, init) };
    if let Some(kind) = literal_kind(&mut ctx.consts, init, declared_of(&ctx.units, Some(walk.unit))) {
        let idx = match ctx.local_literals.get(&decl.span.start) {
            Some(&idx) => idx,
            None => {
                let idx = ctx.literals.len();
                ctx.literals.push(Literal { name: decl.name.name.as_str(), init, unit: Some(walk.unit) });
                ctx.kinds.push(Some(kind));
                ctx.ground.push(None);
                ctx.local_literals.insert(decl.span.start, idx);
                idx
            }
        };
        return BTreeSet::from([(Origin::Literal(idx), Shape::Same)]);
    }
    array_of(items.iter().map(|item| flows_of(ctx, walk, item)))
}

/// What `e` holds: the arrays its values come from, and how.
fn flows_of<'a, 'm>(ctx: &mut ProfileFlow<'a, 'm>, walk: &mut Walk<'a>, e: &'a Expr) -> Flows {
    match &e.kind {
        ExprKind::Paren(inner) => flows_of(ctx, walk, inner),
        ExprKind::Ident(name) => {
            walk.binding(name).map(|binding| binding.flows.clone()).or_else(|| ctx.global_flows(name)).unwrap_or_default()
        }
        ExprKind::Index { object, index, .. } => {
            flows_of(ctx, walk, index);
            shifted(flows_of(ctx, walk, object), Shape::Elem)
        }
        ExprKind::Member { object, .. } => shifted(flows_of(ctx, walk, object), Shape::Part),
        ExprKind::Array(items) => array_of(items.iter().map(|item| flows_of(ctx, walk, item))),
        ExprKind::Map(entries) => {
            map_of(entries.iter().flat_map(|entry| [flows_of(ctx, walk, &entry.key), flows_of(ctx, walk, &entry.value)]))
        }
        ExprKind::Call { .. } | ExprKind::Pipe { .. } => call_flows(ctx, walk, e),
        ExprKind::Assign { .. } => assign_flows(ctx, walk, e),
        // Another unit, read on its own.
        ExprKind::Function(_) | ExprKind::Lambda { .. } => Flows::new(),
        // Nothing flows through arithmetic: a ring moved by another table is
        // neither of them. The parts are read for the calls they hold.
        _ => {
            for child in child_exprs(e) {
                flows_of(ctx, walk, child);
            }
            Flows::new()
        }
    }
}

fn call_flows<'a, 'm>(ctx: &mut ProfileFlow<'a, 'm>, walk: &mut Walk<'a>, e: &'a Expr) -> Flows {
    let Some((callee, args)) = Call::parts(e) else {
        for child in child_exprs(e) {
            flows_of(ctx, walk, child);
        }
        return Flows::new();
    };
    let is_name = matches!(&strip_paren(callee).kind, ExprKind::Ident(_) | ExprKind::Qualified { .. });
    let mut flows = Flows::new();
    match ctx.resolve(walk.unit, callee) {
        Resolved::Std("skLineSegment") => sketch_call(ctx, walk, &args),
        Resolved::Std("append") => {
            if let Some(first) = args.first() {
                flows = flows_of(ctx, walk, first);
            }
            if let Some(element) = args.get(1) {
                flows.extend(around(flows_of(ctx, walk, element)));
            }
        }
        Resolved::Std(_) => {
            for arg in &args {
                flows_of(ctx, walk, arg);
            }
        }
        Resolved::Local(unit) => return local_call(ctx, walk, unit, &args),
        Resolved::Unknown => {
            for arg in &args {
                flows_of(ctx, walk, arg);
            }
            if !is_name {
                flows_of(ctx, walk, callee);
            }
        }
    }
    flows
}

fn local_call<'a, 'm>(ctx: &mut ProfileFlow<'a, 'm>, walk: &mut Walk<'a>, unit: usize, args: &[&'a Expr]) -> Flows {
    if ctx.relevant.get(unit) != Some(&true) {
        ctx.settle(unit);
    }
    let flows: Vec<Flows> = args.iter().map(|arg| flows_of(ctx, walk, arg)).collect();
    if flows.iter().all(Flows::is_empty) {
        return Flows::new();
    }
    let mut result = Flows::new();
    for (param, arg) in flows.iter().enumerate() {
        let sink = ctx.summaries.get(unit).and_then(|summary| summary.sinks.get(param)).copied().flatten();
        if let Some(sink) = sink {
            // The caller may loft the sketches this function draws, where the function itself does not.
            let lofted = sink.lofted || call_is_lofted(ctx, walk, unit, args);
            for shape in sink.shapes().collect::<Vec<_>>() {
                for (origin, standing) in arg {
                    if let Some(points) = standing.then(shape) {
                        ctx.reaches_pen(&mut walk.summary, *origin, points, lofted);
                    }
                }
            }
        }
        let returns: Vec<Shape> = ctx
            .summaries
            .get(unit)
            .and_then(|summary| summary.returns_from.get(param))
            .map(|shapes| shapes.iter().copied().collect())
            .unwrap_or_default();
        for rel in returns {
            for (origin, standing) in arg {
                if let Some(shape) = standing.then(rel) {
                    result.insert((*origin, shape));
                }
            }
        }
    }
    result
}

/// The local an argument names.
fn local_name(arg: Option<&Expr>) -> Option<&str> {
    match arg.map(|arg| &strip_paren(arg).kind) {
        Some(ExprKind::Ident(name)) => Some(name.as_str()),
        _ => None,
    }
}

/// Are the sketches a call draws in lofted by the caller: is the ID it passes,
/// or the sketch itself, one the caller lofts?
fn call_is_lofted<'a, 'm>(ctx: &ProfileFlow<'a, 'm>, walk: &Walk<'a>, unit: usize, args: &[&Expr]) -> bool {
    if let Some(param) = ctx.sketch_id_param(unit) {
        if local_name(args.get(param).copied()).is_some_and(|name| walk.lofting.ids.contains(name)) {
            return true;
        }
    }
    let handles: Vec<usize> = ctx.summaries.get(unit).map(|summary| summary.sketch_handles.iter().copied().collect()).unwrap_or_default();
    handles.into_iter().any(|param| local_name(args.get(param).copied()).is_some_and(|name| walk.lofting.handles.contains(name)))
}

/// A ring lookup in one end of a segment: `ring[index]`.
struct RingUse<'a> {
    ring: &'a Expr,
    index: &'a Expr,
    /// What names the ring, for both ends of a segment to be seen to share it.
    key: Option<String>,
}

/// A name for what `e` holds: `pts`, `pts[i]`, `sections[i].points`.
fn ring_key(e: &Expr) -> Option<String> {
    match &strip_paren(e).kind {
        ExprKind::Ident(name) => Some(name.clone()),
        ExprKind::Member { object, name, .. } => Some(format!("{}.{}", ring_key(object)?, name.name)),
        ExprKind::Index { object, .. } => Some(format!("{}[]", ring_key(object)?)),
        _ => None,
    }
}

fn ring_uses(e: &Expr) -> Vec<RingUse<'_>> {
    let mut uses = Vec::new();
    collect_ring_uses(e, false, &mut uses);
    uses
}

/// Every `ring[index]` of `e`. `as_object`: `e` is what a member or an index
/// is taken of, so an index in it looks a coordinate up, not a ring element.
fn collect_ring_uses<'a>(e: &'a Expr, as_object: bool, out: &mut Vec<RingUse<'a>>) {
    let e = strip_paren(e);
    match &e.kind {
        ExprKind::Index { object, index, .. } => {
            if !as_object {
                // `ring[i][0]`: a coordinate of an element of `ring`.
                let inner = match &strip_paren(object).kind {
                    ExprKind::Index { object: inner, .. } => Some(inner.as_ref()),
                    _ => None,
                };
                let ring = inner.unwrap_or(object.as_ref());
                out.push(RingUse { ring, index, key: ring_key(ring) });
            }
            collect_ring_uses(index, false, out);
            collect_ring_uses(object, true, out);
        }
        ExprKind::Member { object, .. } => collect_ring_uses(object, true, out),
        _ => {
            for child in child_exprs(e) {
                collect_ring_uses(child, false, out);
            }
        }
    }
}

/// Does an index on a ring come back round to the first element: is the ring drawn closed?
fn index_wraps(walk: &Walk, index: &Expr) -> bool {
    let mut resolved = strip_paren(index);
    // `const next = (i + 1 == count) ? 0 : i + 1;`: the constant stands for its initializer.
    for _ in 0..4 {
        let ExprKind::Ident(name) = &resolved.kind else { break };
        let Some(init) = walk.binding(name).and_then(|binding| binding.init) else { break };
        resolved = strip_paren(init);
    }
    if wraps(resolved) {
        return true;
    }
    // `var next = i + 1; if (next == count) { next = 0; }`
    match &resolved.kind {
        ExprKind::Ident(name) => walk.loops.iter().any(|r#loop| assigns_zero_inside_if(r#loop, name)),
        _ => false,
    }
}

/// `% n`, or a condition that yields `0` (`(i + 1 == n) ? 0 : i + 1`).
fn wraps(e: &Expr) -> bool {
    match &strip_paren(e).kind {
        ExprKind::Binary { op: BinaryOp::Mod, .. } => true,
        ExprKind::Ternary { then, else_, .. } => is_zero(then) || is_zero(else_),
        _ => child_exprs(e).iter().any(|child| wraps(child)),
    }
}

fn is_zero(e: &Expr) -> bool {
    matches!(&strip_paren(e).kind, ExprKind::Number(n) if *n == 0.0)
}

fn assigns_zero_inside_if(stmt: &Stmt, name: &str) -> bool {
    struct V<'n>(&'n str, bool);
    impl<'a> Visitor<'a> for V<'_> {
        fn visit_stmt(&mut self, s: &'a Stmt) {
            if self.1 {
                return;
            }
            if let StmtKind::If { then, else_, .. } = &s.kind {
                if assigns_zero(then, self.0) || else_.as_deref().is_some_and(|branch| assigns_zero(branch, self.0)) {
                    self.1 = true;
                    return;
                }
            }
            visit::walk_stmt(self, s);
        }
    }
    let mut v = V(name, false);
    v.visit_stmt(stmt);
    v.1
}

fn assigns_zero(stmt: &Stmt, name: &str) -> bool {
    struct V<'n>(&'n str, bool);
    impl<'a> Visitor<'a> for V<'_> {
        fn visit_expr(&mut self, e: &'a Expr) {
            if let ExprKind::Assign { op: AssignOp::Assign, target, value } = &e.kind {
                let renamed = matches!(&strip_paren(target).kind, ExprKind::Ident(n) if n == self.0);
                if renamed && is_zero(value) {
                    self.1 = true;
                }
            }
            visit::walk_expr(self, e);
        }
    }
    let mut v = V(name, false);
    v.visit_stmt(stmt);
    v.1
}

/// `skLineSegment(sketch, id, { "start": .., "end": .. })`: where a loop draws a ring closed, its points reach the pen.
fn sketch_call<'a, 'm>(ctx: &mut ProfileFlow<'a, 'm>, walk: &mut Walk<'a>, args: &[&'a Expr]) {
    for arg in args {
        flows_of(ctx, walk, arg);
    }
    // The segments of a ring are drawn one per element, in a loop.
    if walk.loops.is_empty() {
        return;
    }
    let Some(ExprKind::Map(definition)) = args.get(2).map(|def| &strip_paren(def).kind) else { return };
    let (Some(start), Some(end)) = (field(definition, "start"), field(definition, "end")) else { return };
    let (start, end) = (ring_uses(start), ring_uses(end));
    // The chain runs along one ring: both ends of a segment are its elements.
    let on_both_sides =
        |key: &str| start.iter().any(|used| used.key.as_deref() == Some(key)) && end.iter().any(|used| used.key.as_deref() == Some(key));
    let drawn: Vec<&RingUse<'a>> = start.iter().chain(&end).filter(|used| used.key.as_deref().is_some_and(on_both_sides)).collect();
    // ... and it comes back to where it started.
    if drawn.is_empty() || !drawn.iter().any(|used| index_wraps(walk, used.index)) {
        return;
    }
    let sketch = args.first().and_then(|sketch| match &strip_paren(sketch).kind {
        ExprKind::Ident(name) => Some(name.as_str()),
        _ => None,
    });
    if let Some(param) = sketch.and_then(|name| ctx.param_index(walk.unit, name)) {
        walk.summary.sketch_handles.insert(param);
    }
    let lofted = sketch.is_some_and(|name| walk.lofting.handles.contains(name));
    let mut points = Flows::new();
    for used in drawn {
        points.extend(shifted(flows_of(ctx, walk, used.ring), Shape::Elem));
    }
    for (origin, shape) in points {
        ctx.reaches_pen(&mut walk.summary, origin, shape, lofted);
    }
}

/// The local a member or an index is taken of (`x`, of `x[i].points[j] = v`).
fn root_name(e: &Expr) -> Option<&str> {
    match &strip_paren(e).kind {
        ExprKind::Ident(name) => Some(name.as_str()),
        ExprKind::Member { object, .. } | ExprKind::Index { object, .. } => root_name(object),
        _ => None,
    }
}

fn assign_flows<'a, 'm>(ctx: &mut ProfileFlow<'a, 'm>, walk: &mut Walk<'a>, e: &'a Expr) -> Flows {
    let ExprKind::Assign { op, target, value } = &e.kind else { return Flows::new() };
    let name = match &strip_paren(target).kind {
        ExprKind::Ident(name) => Some(name.as_str()),
        _ => None,
    };
    if let Some(name) = name.filter(|name| walk.binding(name).is_some()) {
        // `x = append(x, e)`: what `x` held, and `e` as an element. (`x += e` keeps what `x` held.)
        if *op == AssignOp::Assign {
            let flows = flows_of(ctx, walk, value);
            walk.assign(name, flows);
        } else {
            flows_of(ctx, walk, value);
        }
        return Flows::new();
    }
    flows_of(ctx, walk, target);
    flows_of(ctx, walk, value);
    // A part of a local was replaced: it may hold anything now.
    if let Some(root) = root_name(target).filter(|root| walk.binding(root).is_some()) {
        walk.assign(root, Flows::new());
    }
    Flows::new()
}

// ---------------------------------------------------------------------------
// The 2D checks
// ---------------------------------------------------------------------------

/// Is a ring of literal points self-intersecting, and is a table of literal
/// sections well-formed? `declared` are the names of the scope the literal is
/// read in (a parameter or local of it hides the module's constants).
fn check_literal_table_or_ring(
    consts: &mut ConstEval,
    expr: &Expr,
    name: &str,
    declared: Option<&HashSet<&str>>,
    is_loft: bool,
    stations: &HashMap<String, Option<f64>>,
    out: &mut Vec<Finding>,
) {
    let e = strip_paren(expr);
    let ExprKind::Array(items) = &e.kind else {
        return;
    };
    if items.is_empty() {
        return;
    }

    // Try 2D point ring first.
    if items.len() >= 4 && items.len() <= MAX_POLYGON_VERTICES {
        let mut pts = Vec::with_capacity(items.len());
        let mut all_pts = true;
        for item in items {
            if let Some(pt) = point2(consts, item, declared) {
                pts.push(pt);
            } else {
                all_pts = false;
                break;
            }
        }
        if all_pts {
            if let Some((i, j)) = first_self_intersection(&pts) {
                out.push(Finding::new(
                    "sketch-polygon-self-intersection",
                    e.span,
                    format!("`{name}` is a self-intersecting closed 2D polygon (edges {} and {} cross)", i, j),
                ));
            }
            return;
        }
    }

    // Try section table: array of map literals, each with a station key and a 2D point array key.
    if let Some(sections) = extract_section_table(consts, items, declared, stations) {
        check_section_table(&sections, name, is_loft, out);
    }
}

/// `stations`: the length unit the module gives a key, in millimeters per unit.
fn extract_section_table<'a>(
    consts: &mut ConstEval,
    items: &'a [Expr],
    declared: Option<&HashSet<&str>>,
    stations: &HashMap<String, Option<f64>>,
) -> Option<Vec<Section<'a>>> {
    if items.len() < 2 {
        return None;
    }
    let first_entries = match &strip_paren(items.first()?).kind {
        ExprKind::Map(entries) => entries,
        _ => return None,
    };
    let mut num_keys = Vec::new();
    let mut pts_keys = Vec::new();
    for en in first_entries {
        let Some(k) = literal_key(&en.key) else {
            continue;
        };
        if station(consts, &en.value, declared).is_some() {
            num_keys.push(k);
        } else if point2_array(consts, &en.value, declared).is_some() {
            pts_keys.push(k);
        }
    }
    let pos_key = station_key(consts, items, declared, &num_keys)?;
    let pts_key = pts_keys.first()?.clone();
    // A bare number is in the unit the module gives the key; a length needs none.
    let per_unit = stations.get(pos_key.as_str()).copied().flatten();

    let mut sections = Vec::with_capacity(items.len());
    for item in items {
        let u = strip_paren(item);
        let ExprKind::Map(entries) = &u.kind else { return None };
        let pos_expr = entries.iter().find(|en| literal_key(&en.key).as_deref() == Some(pos_key.as_str()))?;
        let pts_expr = entries.iter().find(|en| literal_key(&en.key).as_deref() == Some(pts_key.as_str()))?;
        let pos = station(consts, &pos_expr.value, declared)?;
        let points = point2_array(consts, &pts_expr.value, declared)?;
        if points.len() > MAX_POLYGON_VERTICES {
            return None;
        }
        sections.push(Section {
            pos: pos.written(),
            mm: pos.in_millimeters(per_unit),
            points,
            span: u.span,
            _marker: std::marker::PhantomData,
        });
    }
    Some(sections)
}

/// The key of the station among the keys with a numeric value: the only one,
/// else the only one whose value differs between sections. A key that comes
/// first and never changes (`scale`) is not the station. With several
/// candidates, which one is the station would be a guess, and the table is
/// not read.
fn station_key(consts: &mut ConstEval, items: &[Expr], declared: Option<&HashSet<&str>>, num_keys: &[String]) -> Option<String> {
    if let [only] = num_keys {
        return Some(only.clone());
    }
    let mut varying = Vec::new();
    for key in num_keys {
        let mut values: Vec<f64> = Vec::new();
        for item in items {
            let ExprKind::Map(entries) = &strip_paren(item).kind else { continue };
            let Some(entry) = entries.iter().find(|en| literal_key(&en.key).as_deref() == Some(key.as_str())) else {
                continue;
            };
            if let Some(pos) = station(consts, &entry.value, declared) {
                let value = pos.written();
                if !values.iter().any(|other| (other - value).abs() <= GEOM_EPS) {
                    values.push(value);
                }
            }
        }
        if values.len() > 1 {
            varying.push(key.clone());
        }
    }
    match varying.as_slice() {
        [only] => Some(only.clone()),
        _ => None,
    }
}

fn check_section_table(sections: &[Section<'_>], name: &str, is_loft: bool, out: &mut Vec<Finding>) {
    let mut simple = Vec::with_capacity(sections.len());
    let mut areas = Vec::with_capacity(sections.len());
    let mut bboxes = Vec::with_capacity(sections.len());
    let mut centroids = Vec::with_capacity(sections.len());

    for sec in sections {
        let crossing = first_self_intersection(&sec.points);
        if let Some((i, j)) = crossing {
            out.push(Finding::new(
                "sketch-polygon-self-intersection",
                sec.span,
                format!("section at position {} in `{name}` is self-intersecting (edges {} and {} cross)", sec.pos, i, j),
            ));
        }
        simple.push(crossing.is_none());
        areas.push(signed_area(&sec.points));
        bboxes.push(bbox(&sec.points));
        centroids.push(centroid(&sec.points));
    }

    if !is_loft || sections.len() < 2 {
        return;
    }

    let first_pos = sections.first().map(|s| s.pos).unwrap_or(0.0);
    let last_pos = sections.last().map(|s| s.pos).unwrap_or(0.0);
    let expect_decreasing = last_pos < first_pos - GEOM_EPS;

    for idx in 0..sections.len().saturating_sub(1) {
        let Some(prev) = sections.get(idx) else { continue };
        let Some(curr) = sections.get(idx.saturating_add(1)) else { continue };
        let delta = curr.pos - prev.pos;

        // Station monotonicity / duplicates.
        let duplicate_or_reversed = if delta.abs() <= GEOM_EPS {
            true
        } else if expect_decreasing {
            delta > GEOM_EPS
        } else {
            delta < -GEOM_EPS
        };
        if duplicate_or_reversed {
            out.push(Finding::new(
                "loft-section-duplicate-station",
                curr.span,
                format!("section at position {} in `{name}` is duplicate or out of axial order after {}", curr.pos, prev.pos),
            ));
        } else if let (Some(mm), Some(prev_mm)) = (curr.mm, prev.mm) {
            // Only where the stations are known to be lengths in millimeters: a bare number is not read as one.
            let apart = (mm - prev_mm).abs();
            if apart < 0.1 {
                out.push(Finding::new(
                    "loft-section-tight-spacing",
                    curr.span,
                    format!("section at position {} in `{name}` is only {:.4} mm from previous station {}", curr.pos, apart, prev.pos),
                ));
            }
        }

        // Winding flip between adjacent simple sections.
        let p_simple = simple.get(idx).copied().unwrap_or(false);
        let c_simple = simple.get(idx.saturating_add(1)).copied().unwrap_or(false);
        if p_simple && c_simple {
            let a1 = areas.get(idx).copied().unwrap_or(0.0);
            let a2 = areas.get(idx.saturating_add(1)).copied().unwrap_or(0.0);
            if a1.abs() > 1e-6 && a2.abs() > 1e-6 && a1 * a2 < 0.0 {
                out.push(Finding::new(
                    "loft-section-winding-flip",
                    curr.span,
                    format!(
                        "section at position {} in `{name}` reverses profile winding ({} vs {} at position {})",
                        curr.pos,
                        if a2 > 0.0 { "CCW" } else { "CW" },
                        if a1 > 0.0 { "CCW" } else { "CW" },
                        prev.pos
                    ),
                ));
            }
        }

        // Disconnected island jump (strictly disjoint 2D bounding boxes + lateral centroid jump > 2x axial step).
        if let (Some(Some((ax0, ax1, ay0, ay1))), Some(Some((bx0, bx1, by0, by1)))) =
            (bboxes.get(idx).copied(), bboxes.get(idx.saturating_add(1)).copied())
        {
            let disjoint = ax1 < bx0 - 1e-6 || bx1 < ax0 - 1e-6 || ay1 < by0 - 1e-6 || by1 < ay0 - 1e-6;
            if disjoint {
                if let (Some(Some(c1)), Some(Some(c2))) = (centroids.get(idx).copied(), centroids.get(idx.saturating_add(1)).copied()) {
                    let shift = (c2.x - c1.x).hypot(c2.y - c1.y);
                    let axial = delta.abs().max(1e-6);
                    if shift > 2.0 * axial {
                        out.push(Finding::new(
                            "loft-section-disconnected",
                            curr.span,
                            format!(
                                "section at position {} in `{name}` is laterally disconnected from previous section at {} (centroid shifts {:.2} mm over {:.2} mm axial step)",
                                curr.pos, prev.pos, shift, delta.abs()
                            ),
                        ));
                    }
                }
            }
        }
    }
}

fn flush_inline_chain(segs: &mut Vec<(Point2, Point2, Span)>, out: &mut Vec<Finding>) {
    if segs.len() >= 4 && segs.len() <= MAX_POLYGON_VERTICES {
        let mut chained = true;
        for idx in 0..segs.len().saturating_sub(1) {
            let Some((_, end, _)) = segs.get(idx) else { continue };
            let Some((next_start, _, _)) = segs.get(idx.saturating_add(1)) else { continue };
            if (end.x - next_start.x).hypot(end.y - next_start.y) > 1e-6 {
                chained = false;
                break;
            }
        }
        let closed = match (segs.first(), segs.last()) {
            (Some((s0, _, _)), Some((_, e_last, _))) => (e_last.x - s0.x).hypot(e_last.y - s0.y) <= 1e-6,
            _ => false,
        };
        if chained && closed {
            let pts: Vec<Point2> = segs.iter().map(|(s, _, _)| *s).collect();
            if let Some((i, j)) = first_self_intersection(&pts) {
                if let (Some((_, _, s1)), Some((_, _, s2))) = (segs.first(), segs.last()) {
                    out.push(Finding::new(
                        "sketch-polygon-self-intersection",
                        Span::new(s1.start, s2.end),
                        format!("closed skLineSegment polygon is self-intersecting (edges {} and {} cross)", i, j),
                    ));
                }
            }
        }
    }
    segs.clear();
}

fn extract_sk_line_segment(expr: &Expr, callees: &Callees, consts: &mut ConstEval) -> Option<(Point2, Point2)> {
    let (callee, args) = Call::parts(expr)?;
    if callees.std_name(callee) != Some("skLineSegment") {
        return None;
    }
    let def = args.get(2)?;
    let ExprKind::Map(entries) = &strip_paren(def).kind else { return None };
    let start_e = entries.iter().find(|en| literal_key(&en.key).as_deref() == Some("start"))?;
    let end_e = entries.iter().find(|en| literal_key(&en.key).as_deref() == Some("end"))?;
    let declared = &callees.shadowed;
    Some((point2(consts, &start_e.value, Some(declared))?, point2(consts, &end_e.value, Some(declared))?))
}

/// The names the function a literal is declared in declares: a constant of
/// the module is read through them.
fn declared_of<'u, 'a>(units: &'u [Unit<'a>], unit: Option<usize>) -> Option<&'u HashSet<&'a str>> {
    unit.and_then(|unit| units.get(unit)).map(|unit| &unit.declared)
}

/// How a name of the scope a literal is read in resolves before the module's constants.
fn scope_of<'d>(declared: Option<&'d HashSet<&str>>) -> impl Fn(&str) -> LocalValue + 'd {
    move |name| {
        if declared.is_some_and(|names| names.contains(name)) {
            LocalValue::Shadowed
        } else {
            LocalValue::None
        }
    }
}

/// The axial station of a section: a bare number, in whatever unit the module
/// gives the key, or a length.
#[derive(Clone, Copy, Debug)]
enum Station {
    Number(f64),
    /// In millimeters.
    Length(f64),
}

impl Station {
    /// As written (a length: in millimeters): the order is read from it.
    fn written(self) -> f64 {
        match self {
            Self::Number(n) | Self::Length(n) => n,
        }
    }

    /// In millimeters: a length always; a number where the module gives the
    /// key a length unit (`per_unit`: millimeters per unit).
    fn in_millimeters(self, per_unit: Option<f64>) -> Option<f64> {
        match self {
            Self::Length(mm) => Some(mm),
            Self::Number(n) => per_unit.map(|per_unit| n * per_unit),
        }
    }
}

fn station(consts: &mut ConstEval, e: &Expr, declared: Option<&HashSet<&str>>) -> Option<Station> {
    let scope = scope_of(declared);
    if let Some(n) = consts.number_in(e, &scope) {
        return Some(Station::Number(n));
    }
    match consts.value_in(e, &scope) {
        Some(ConstValue::Quantity(dim, mm)) if dim == DimVec::LENGTH && mm.is_finite() => Some(Station::Length(mm)),
        _ => None,
    }
}

/// A length, in millimeters: a bare number is not one.
fn length_mm(value: Option<ConstValue>) -> Option<f64> {
    match value {
        Some(ConstValue::Quantity(dim, mm)) if dim == DimVec::LENGTH && mm.is_finite() => Some(mm),
        _ => None,
    }
}

/// The keys a read of `expr` goes through: `x.<name>` and `x["<name>"]`.
fn read_keys<'a>(expr: &'a Expr, out: &mut Vec<&'a str>) {
    struct V<'a, 'o>(&'o mut Vec<&'a str>);
    impl<'a> Visitor<'a> for V<'a, '_> {
        fn visit_expr(&mut self, e: &'a Expr) {
            match &e.kind {
                ExprKind::Function(_) | ExprKind::Lambda { .. } => return,
                ExprKind::Member { name, .. } => self.0.push(name.name.as_str()),
                ExprKind::Index { index, .. } => {
                    if let ExprKind::Str(key) = &strip_paren(index).kind {
                        self.0.push(key.as_str());
                    }
                }
                _ => {}
            }
            visit::walk_expr(self, e);
        }
    }
    V(out).visit_expr(expr);
}

/// The length unit the module gives a key of a section table: where it
/// multiplies a read of the key by a length unit, in millimeters per unit
/// (`secs[i].position * meter`: 1000). `None` for a key it multiplies by more
/// than one; a key it never does is absent. A bare number is not assumed to be
/// in any unit.
fn station_units(module: &Module, consts: &mut ConstEval) -> HashMap<String, Option<f64>> {
    struct Products<'a>(Vec<(&'a Expr, &'a Expr)>);
    impl<'a> Visitor<'a> for Products<'a> {
        fn visit_expr(&mut self, e: &'a Expr) {
            if let ExprKind::Binary { op: BinaryOp::Mul, lhs, rhs } = &e.kind {
                self.0.push((lhs.as_ref(), rhs.as_ref()));
            }
            visit::walk_expr(self, e);
        }
    }
    // A unit is a name: reading anything else as one would cost the whole module's arithmetic.
    let is_name = |e: &&Expr| matches!(strip_paren(e).kind, ExprKind::Ident(_) | ExprKind::Qualified { .. });
    let mut products = Products(Vec::new());
    products.visit_module(module);
    let mut units: HashMap<String, Option<f64>> = HashMap::new();
    let mut keys: Vec<&str> = Vec::new();
    for (lhs, rhs) in products.0.iter().filter(|(lhs, rhs)| is_name(lhs) || is_name(rhs)) {
        let (per_unit, other) = match (length_mm(consts.value(lhs)), length_mm(consts.value(rhs))) {
            (Some(per_unit), None) => (per_unit, rhs),
            (None, Some(per_unit)) => (per_unit, lhs),
            // Neither side is a length unit, or both are.
            _ => continue,
        };
        read_keys(other, &mut keys);
        for key in &keys {
            let kept = match units.get(*key) {
                Some(Some(previous)) if *previous == per_unit => Some(per_unit),
                None => Some(per_unit),
                _ => None,
            };
            units.insert(key.to_string(), kept);
        }
    }
    units
}

/// The coordinates of a 2D point, in millimeters: a vector of two lengths
/// (`vector(x, y)`, `[x, y] as Vector`, `v * millimeter`, a sum of those), or of two bare numbers.
fn point2(consts: &mut ConstEval, e: &Expr, declared: Option<&HashSet<&str>>) -> Option<Point2> {
    match consts.value_in(e, &scope_of(declared))? {
        ConstValue::Vector(items) if items.len() == 2 => Some(Point2 { x: items.first()?.mm()?, y: items.get(1)?.mm()? }),
        _ => None,
    }
}

/// A ring of at least three 2D points: an array literal.
fn point2_array(consts: &mut ConstEval, e: &Expr, declared: Option<&HashSet<&str>>) -> Option<Vec<Point2>> {
    let ExprKind::Array(items) = &strip_paren(e).kind else { return None };
    if items.len() < 3 {
        return None;
    }
    items.iter().map(|item| point2(consts, item, declared)).collect()
}

fn cross2(p: Point2, q: Point2, r: Point2) -> f64 {
    (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x)
}

fn segments_properly_cross(a: Point2, b: Point2, c: Point2, d: Point2) -> bool {
    let min_ab_x = a.x.min(b.x);
    let max_ab_x = a.x.max(b.x);
    let min_cd_x = c.x.min(d.x);
    let max_cd_x = c.x.max(d.x);
    if max_ab_x < min_cd_x || max_cd_x < min_ab_x {
        return false;
    }
    let min_ab_y = a.y.min(b.y);
    let max_ab_y = a.y.max(b.y);
    let min_cd_y = c.y.min(d.y);
    let max_cd_y = c.y.max(d.y);
    if max_ab_y < min_cd_y || max_cd_y < min_ab_y {
        return false;
    }

    let len_ab = (b.x - a.x).hypot(b.y - a.y);
    let len_cd = (d.x - c.x).hypot(d.y - c.y);
    let scale = len_ab.max(len_cd).max(1.0);
    let eps = 1e-9 * scale;

    let d1 = cross2(c, d, a);
    let d2 = cross2(c, d, b);
    let d3 = cross2(a, b, c);
    let d4 = cross2(a, b, d);

    let opp12 = (d1 > eps && d2 < -eps) || (d1 < -eps && d2 > eps);
    let opp34 = (d3 > eps && d4 < -eps) || (d3 < -eps && d4 > eps);
    opp12 && opp34
}

fn next_ring_idx(i: usize, n: usize) -> usize {
    let next = i.saturating_add(1);
    if next >= n {
        0
    } else {
        next
    }
}

fn first_self_intersection(pts: &[Point2]) -> Option<(usize, usize)> {
    let n = pts.len();
    if n < 4 {
        return None;
    }
    for i in 0..n {
        let a = pts.get(i)?;
        let b = pts.get(next_ring_idx(i, n))?;
        for j in i.saturating_add(2)..n {
            if i == 0 && j == n.saturating_sub(1) {
                continue;
            }
            let c = pts.get(j)?;
            let d = pts.get(next_ring_idx(j, n))?;
            if segments_properly_cross(*a, *b, *c, *d) {
                return Some((i, j));
            }
        }
    }
    None
}

fn signed_area(pts: &[Point2]) -> f64 {
    let n = pts.len();
    if n < 3 {
        return 0.0;
    }
    let mut sum = 0.0;
    for i in 0..n {
        let (Some(p), Some(q)) = (pts.get(i), pts.get(next_ring_idx(i, n))) else { continue };
        sum += p.x * q.y - q.x * p.y;
    }
    0.5 * sum
}

fn bbox(pts: &[Point2]) -> Option<(f64, f64, f64, f64)> {
    let first = pts.first()?;
    let (mut x0, mut x1, mut y0, mut y1) = (first.x, first.x, first.y, first.y);
    for p in pts.iter().skip(1) {
        x0 = x0.min(p.x);
        x1 = x1.max(p.x);
        y0 = y0.min(p.y);
        y1 = y1.max(p.y);
    }
    Some((x0, x1, y0, y1))
}

fn centroid(pts: &[Point2]) -> Option<Point2> {
    if pts.is_empty() {
        return None;
    }
    let area = signed_area(pts);
    if area.abs() > 1e-6 {
        let n = pts.len();
        let (mut cx, mut cy) = (0.0, 0.0);
        for i in 0..n {
            let (Some(p), Some(q)) = (pts.get(i), pts.get(next_ring_idx(i, n))) else { continue };
            let factor = p.x * q.y - q.x * p.y;
            cx += (p.x + q.x) * factor;
            cy += (p.y + q.y) * factor;
        }
        let denom = 6.0 * area;
        if denom.abs() > GEOM_EPS {
            return Some(Point2 { x: cx / denom, y: cy / denom });
        }
    }
    let (mut sx, mut sy) = (0.0, 0.0);
    let mut count = 0.0;
    for p in pts {
        sx += p.x;
        sy += p.y;
        count += 1.0;
    }
    (count > 0.0).then_some(Point2 { x: sx / count, y: sy / count })
}
