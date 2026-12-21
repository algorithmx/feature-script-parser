//! Conservative relations between feature operations and the body queries they consume.
//!
//! Separates local call-site invariants (`opPattern` literal array counts),
//! negative identity contracts (destructive `opBoolean` `UNION` never creates a
//! body under its own ID), control-flow dominance (`boolean-union-tools`),
//! heuristic near-miss suggestions, and the lifecycle of a body
//! (`invalid-operation-body-query`: a body that stopped existing is not found).

use crate::facts_ir::CallGraph;
use crate::model::{GKind, ModuleModel, NsKind};
use crate::Finding;
use fs_syntax::ast::*;
use fs_syntax::visit::{self, Visitor};
use fs_syntax::Span;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt;

const MAX_NEAR_MISS_LEN: usize = 256;
/// How many `var`s a use is read through.
const MAX_CARRY_DEPTH: u32 = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OperationCoverage {
    pub opaque_operation_helpers: usize,
    pub unverified_kernel_ops: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ReturnIdEffect {
    None,
    ParamSubId {
        param_idx: usize,
        suffix: Vec<String>,
        kind: ProducerKind,
    },
    ProducedBody {
        param_idx: usize,
    },
    /// The query of one body: under the `Id` parameter plus `suffix`, made
    /// there by the helper (`kind`), or by the caller when `kind` is `None`.
    Query {
        param_idx: usize,
        suffix: Vec<String>,
        kind: Option<ProducerKind>,
    },
}

/// What a local helper does to the operation and body IDs it is given: the
/// parameter whose ID it uses for tools-only UNIONs only, the ID it returns,
/// and the parameters it queries bodies of. Summaries let a caller apply a
/// helper's effects at the call site instead of treating it as opaque.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HelperSummary {
    /// The `Id` the helper works under ([`Roles`]).
    id_param: Option<usize>,
    pure_union_id_param: Option<usize>,
    return_id: ReturnIdEffect,
    body_query_params: Vec<usize>,
    body_query_array_params: Vec<usize>,
    /// The parameters whose bodies the helper ends: deleted, or consumed as
    /// tools of a boolean -- where it does that for certain. The parameter,
    /// whether an element of the array it is, and what ends them.
    body_end_params: Vec<(usize, bool, BodyEndCause)>,
    /// The helper performs no operation and hands its `Context` to nobody: a
    /// call of it creates nothing.
    inert: bool,
}

/// A body of a parameter that the helper ends, as read at the operation.
struct ParamEnd {
    param: usize,
    element: bool,
    cause: BodyEndCause,
    /// The exits depending on a condition the helper had in front of it.
    exits_before: usize,
}

/// Where a helper's `Context` and `Id` parameters are: by type constraint,
/// else by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Roles {
    context_at: Option<usize>,
    id_at: Option<usize>,
}

impl Roles {
    fn of(params: &[Param]) -> Self {
        let typed_or_named =
            |p: &Param, ty: &str, name: &str| p.ty.as_ref().is_some_and(|t| t.name == ty) || (p.ty.is_none() && p.name.name == name);
        let context_at = params.iter().position(|p| typed_or_named(p, "Context", "context"));
        // Another parameter than the `Context`: one named `context` is not also the `Id`.
        let id_at = params.iter().enumerate().position(|(at, p)| Some(at) != context_at && typed_or_named(p, "Id", "id"));
        Self { context_at, id_at }
    }
}

/// A function the module declares once, and where it takes its `Context` and `Id`.
struct LocalHelper<'a> {
    name: &'a str,
    roles: Roles,
}

impl HelperSummary {
    /// Does the helper do nothing but tools-only UNIONs, each under its `Id`
    /// parameter (such as `unionBodies(context, unionId, bodyIds)`)? It never
    /// creates a body under an ID of its own.
    pub fn is_pure_union(&self) -> bool {
        self.pure_union_id_param.is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProducerKind {
    Body,
    Union,
    Opaque,
}

impl ProducerKind {
    fn join(self, other: Self) -> Self {
        if self == other {
            self
        } else {
            Self::Opaque
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct IdKey {
    root: String,
    parts: Vec<String>,
}

impl IdKey {
    fn root(name: impl Into<String>) -> Self {
        Self { root: name.into(), parts: Vec::new() }
    }

    fn is_prefix_of(&self, other: &Self) -> bool {
        self.root == other.root && other.parts.get(..self.parts.len()) == Some(self.parts.as_slice())
    }

    fn parent(&self) -> Option<(&str, &[String])> {
        let (_, parent_parts) = self.parts.split_last()?;
        Some((self.root.as_str(), parent_parts))
    }

    fn last_part(&self) -> Option<&str> {
        self.parts.last().map(String::as_str)
    }
}

/// The part a summarized helper's returned body is recorded under: the call's
/// operation ID plus this ([`ReturnIdEffect::ProducedBody`]).
const RETURNED_BODY: &str = "#return";

impl fmt::Display for IdKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `makeId("name")` has an empty root and the name for its first part.
        let (head, parts) = match self.parts.split_first() {
            Some((first, rest)) if self.root.is_empty() => (format!("makeId({first:?})"), rest),
            None if self.root.is_empty() => (String::from("newId()"), &[][..]),
            _ => (self.root.clone(), self.parts.as_slice()),
        };
        write!(f, "{head}")?;
        for part in parts.iter().filter(|part| part.as_str() != RETURNED_BODY) {
            write!(f, " + {part:?}")?;
        }
        if parts.iter().any(|part| part.as_str() == RETURNED_BODY) {
            f.write_str(" (returned)")?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ControlStep {
    IfThen(u32),
    IfElse(u32),
    Loop(u32),
    TryBody(u32),
    TryCatch(u32),
    TernaryThen(u32),
    TernaryElse(u32),
    SwitchCase(u32),
    ShortCircuit(u32),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ControlPath(Vec<ControlStep>);

impl ControlPath {
    fn is_prefix_of(&self, other: &Self) -> bool {
        other.0.get(..self.0.len()) == Some(self.0.as_slice())
    }

    fn shared_loop(&self, other: &Self) -> bool {
        self.0.iter().zip(&other.0).take_while(|(a, b)| a == b).any(|(step, _)| matches!(step, ControlStep::Loop(_)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct VarId(u32);

#[derive(Clone, Debug, Default)]
enum QueryNode {
    #[default]
    Unknown,
    CreatedBy(CreatedSite),
    VarRef(VarId),
    Union(Vec<QueryNode>),
    Filter(Box<QueryNode>),
    Intersect(Vec<QueryNode>),
    Opaque,
}

#[derive(Clone, Debug, Default)]
struct SymbolicQuery {
    node: QueryNode,
    sites: Vec<CreatedSite>,
}

#[derive(Clone, Debug)]
struct CreatedSite {
    id: IdKey,
    span: Span,
}

#[derive(Clone, Debug)]
enum StaticVal {
    Unknown,
    Var(VarId),
    Str(String),
    Bool(bool),
    Context,
    Undefined,
    /// `arr[0]` for a local array `arr`.
    ArrayFirst(String),
    EnumMember {
        enum_name: String,
        member: String,
    },
    Id(IdKey),
    Query(SymbolicQuery),
}

impl StaticVal {
    fn as_id(&self) -> Option<&IdKey> {
        match self {
            Self::Id(id) => Some(id),
            _ => None,
        }
    }

    fn is_absent_or_false(&self) -> bool {
        matches!(self, Self::Bool(false) | Self::Undefined)
    }

    fn is_enum(&self, expected_enum: &str, expected_member: &str) -> bool {
        matches!(self, Self::EnumMember { enum_name, member } if enum_name == expected_enum && member == expected_member)
    }
}

struct Env {
    frames: Vec<HashMap<String, StaticVal>>,
}

impl Env {
    fn new() -> Self {
        Self { frames: vec![HashMap::new()] }
    }

    fn push(&mut self) {
        self.frames.push(HashMap::new());
    }

    fn pop(&mut self) {
        if self.frames.len() > 1 {
            self.frames.pop();
        }
    }

    fn bind(&mut self, name: String, val: StaticVal) {
        if let Some(top) = self.frames.last_mut() {
            top.insert(name, val);
        }
    }

    fn get(&self, name: &str) -> Option<&StaticVal> {
        self.frames.iter().rev().find_map(|frame| frame.get(name))
    }

    fn is_locally_bound(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    /// The frame that binds `name` (0: the parameters), when one does.
    fn binding_depth(&self, name: &str) -> Option<usize> {
        self.frames.iter().rposition(|frame| frame.contains_key(name))
    }
}

struct ProducerRecord {
    kind: ProducerKind,
    path: ControlPath,
    order: usize,
}

/// How a body stops existing where it does. Only what holds whatever the
/// geometry is is recorded: a `UNION` merges the tools that intersect or abut,
/// and each merged group keeps the identity of its earliest tool
/// (`geomOperations.fs`), so whether one of its later tools survives is not
/// known here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BodyEndCause {
    /// `opDeleteBodies` deleted it.
    Deleted,
    /// A boolean whose `keepTools` is off consumed it as a tool, whether or
    /// not it touched a target.
    Consumed { operation: &'static str },
}

struct BodyEnd {
    cause: BodyEndCause,
    path: ControlPath,
    order: usize,
}

/// A value given to a `var`: the query it holds, and where it was given.
struct VarWrite {
    node: QueryNode,
    path: ControlPath,
    order: usize,
}

/// A helper that could not be read in full may have created anything under
/// the ID it was given. The prefix stands for that ID and everything under it,
/// beside [`Self::known`]: what a summarized helper produces exactly.
struct OpaquePrefix {
    prefix: IdKey,
    /// The IDs under `prefix` whose producer kind the call records exactly
    /// (what the helper returns): the prefix covers only the other IDs.
    known: Vec<IdKey>,
    path: ControlPath,
    order: usize,
}

enum Consumer {
    Pattern {
        span: Span,
        definition: Vec<MapEntry>,
    },
    BooleanUnion {
        span: Span,
        path: ControlPath,
        order: usize,
        targets: Option<SymbolicQuery>,
        tools: Option<SymbolicQuery>,
        grouping_off: bool,
        queries: Vec<SymbolicQuery>,
    },
    QueryUse {
        span: Span,
        path: ControlPath,
        order: usize,
        queries: Vec<SymbolicQuery>,
    },
}

struct Flow {
    producers_by_id: HashMap<IdKey, Vec<ProducerRecord>>,
    opaque_prefixes: Vec<OpaquePrefix>,
    consumers: Vec<Consumer>,
    body_ends: HashMap<IdKey, Vec<BodyEnd>>,
    var_writes: HashMap<VarId, Vec<VarWrite>>,
    var_names: HashMap<VarId, String>,
    poisoned_var_names: HashSet<String>,
    coverage: OperationCoverage,
}

impl Flow {
    fn new() -> Self {
        Self {
            producers_by_id: HashMap::new(),
            opaque_prefixes: Vec::new(),
            consumers: Vec::new(),
            body_ends: HashMap::new(),
            var_writes: HashMap::new(),
            var_names: HashMap::new(),
            poisoned_var_names: HashSet::new(),
            coverage: OperationCoverage::default(),
        }
    }

    fn record_producer(&mut self, id: IdKey, kind: ProducerKind, path: ControlPath, order: usize) {
        self.producers_by_id.entry(id).or_default().push(ProducerRecord { kind, path, order });
    }
}

struct BodyJob<'a> {
    sig: &'a FunctionSig,
    is_feature_root: bool,
}

struct Collector<'g, 'm, 'a> {
    graph: &'g CallGraph<'m, 'a>,
    model: &'m ModuleModel<'a>,
    summaries: &'g HashMap<String, HelperSummary>,
    env: Env,
    flow: Flow,
    path: ControlPath,
    next_branch: u32,
    next_var: u32,
    next_order: usize,
    context_names: HashSet<String>,
    nested_bodies: Vec<&'a FunctionSig>,
    nested_lambdas: Vec<(&'a [Param], &'a LambdaBody)>,
    call_results: HashMap<(u32, u32), StaticVal>,
    body_vars: HashSet<String>,
    array_body_vars: HashSet<String>,
    var_id_lists: HashMap<VarId, Vec<CreatedSite>>,
    poisoned_id_lists: HashSet<VarId>,
    const_id_lists: HashMap<String, Vec<CreatedSite>>,
    returned_exprs: Vec<&'a Expr>,
    has_unknown_op: bool,
    param_names: Vec<&'a str>,
    /// A loop variable that reads a parameter array: the parameter, and the
    /// frame that binds the variable.
    loop_elements: HashMap<String, (usize, usize)>,
    /// `qCreatedBy` of a parameter, or of an element of one: the parameter,
    /// and whether of an element.
    param_queries: Vec<(usize, bool)>,
    param_ends: Vec<ParamEnd>,
    /// Parameters the helper assigns to, or whose loop variable it assigns
    /// to: what it loops over is then not what the caller passed.
    reassigned_params: HashSet<usize>,
    /// `return`, `throw`, `break` and `continue` that depend on a condition:
    /// the helper may stop, or an iteration may be cut short, before an
    /// operation that follows.
    conditional_exits: usize,
    saw_operation: bool,
    hands_context: bool,
}

impl<'g, 'm, 'a> Collector<'g, 'm, 'a> {
    fn new(graph: &'g CallGraph<'m, 'a>, summaries: &'g HashMap<String, HelperSummary>, params: &'a [Param]) -> Self {
        let model = graph.model();
        let mut env = Env::new();
        let mut context_names = HashSet::new();
        let mut id_names = Vec::new();
        for param in params {
            let ty_name = param.ty.as_ref().map(|t| t.name.as_str());
            if ty_name == Some("Context") || (ty_name.is_none() && param.name.name == "context") {
                context_names.insert(param.name.name.clone());
            }
            if ty_name == Some("Id") || (ty_name.is_none() && param.name.name == "id") {
                id_names.push(param.name.name.clone());
            } else {
                let is_context = context_names.contains(&param.name.name);
                env.bind(param.name.name.clone(), if is_context { StaticVal::Context } else { StaticVal::Unknown });
            }
        }
        for id_name in id_names {
            env.bind(id_name.clone(), StaticVal::Id(IdKey::root(id_name)));
        }
        Self {
            graph,
            model,
            summaries,
            env,
            flow: Flow::new(),
            path: ControlPath::default(),
            next_branch: 0,
            next_var: 0,
            next_order: 0,
            context_names,
            nested_bodies: Vec::new(),
            nested_lambdas: Vec::new(),
            call_results: HashMap::new(),
            body_vars: HashSet::new(),
            array_body_vars: HashSet::new(),
            var_id_lists: HashMap::new(),
            poisoned_id_lists: HashSet::new(),
            const_id_lists: HashMap::new(),
            returned_exprs: Vec::new(),
            has_unknown_op: false,
            param_names: params.iter().map(|p| p.name.name.as_str()).collect(),
            loop_elements: HashMap::new(),
            param_queries: Vec::new(),
            param_ends: Vec::new(),
            reassigned_params: HashSet::new(),
            conditional_exits: 0,
            saw_operation: false,
            hands_context: false,
        }
    }

    fn param_index(&self, name: &str) -> Option<usize> {
        self.param_names.iter().position(|p| *p == name)
    }

    /// The parameter array `iter` names, when it names one and nothing shadows it.
    fn param_array_of(&self, iter: &Expr) -> Option<usize> {
        let ExprKind::Ident(name) = &unparen(iter).kind else { return None };
        if self.env.binding_depth(name) != Some(0) {
            return None;
        }
        self.param_index(name)
    }

    /// The function of the module a callee names, when it names exactly one.
    fn local_helper(&self, callee: &'a Expr) -> Option<LocalHelper<'a>> {
        let ExprKind::Ident(name) = &unparen(callee).kind else { return None };
        if self.env.is_locally_bound(name) {
            return None;
        }
        let [unit] = self.graph.units_named(name) else { return None };
        let unit = self.graph.units().get(*unit)?;
        Some(LocalHelper { name, roles: Roles::of(unit.params) })
    }

    fn next_var_id(&mut self) -> VarId {
        let id = VarId(self.next_var);
        self.next_var = self.next_var.saturating_add(1);
        id
    }

    fn next_branch_id(&mut self) -> u32 {
        self.next_branch = self.next_branch.saturating_add(1);
        self.next_branch
    }

    fn next_order(&mut self) -> usize {
        let cur = self.next_order;
        self.next_order = self.next_order.saturating_add(1);
        cur
    }

    fn is_std_symbol(&self, name: &str) -> bool {
        !self.env.is_locally_bound(name) && self.model.std_has(name) && self.model.is_std_symbol(name)
    }

    fn std_callee_name<'e>(&self, callee: &'e Expr) -> Option<&'e str> {
        match &unparen(callee).kind {
            ExprKind::Ident(name) if self.is_std_symbol(name) => Some(name.as_str()),
            ExprKind::Qualified { namespace, name }
                if self.model.namespaces.get(&namespace.name) == Some(&NsKind::Std) && self.model.ns_has(&namespace.name, &name.name) =>
            {
                Some(name.name.as_str())
            }
            _ => None,
        }
    }

    fn eval_val(&self, expr: &Expr) -> StaticVal {
        self.eval_val_depth(expr, &mut HashSet::new(), 0)
    }

    fn eval_val_depth(&self, expr: &Expr, resolving_globals: &mut HashSet<String>, depth: u32) -> StaticVal {
        if depth > 16 {
            return StaticVal::Unknown;
        }
        let e = unparen(expr);
        match &e.kind {
            ExprKind::Str(s) => StaticVal::Str(s.clone()),
            ExprKind::Bool(b) => StaticVal::Bool(*b),
            ExprKind::Undefined => StaticVal::Undefined,
            ExprKind::Ident(name) => {
                if let Some(val) = self.env.get(name) {
                    return val.clone();
                }
                if name == "ANY_ID" && self.is_std_symbol("ANY_ID") {
                    return StaticVal::Str("*".to_string());
                }
                if let Some(g) = self.model.effective_global(name) {
                    if g.kind == GKind::Const && resolving_globals.insert(name.clone()) {
                        let val =
                            g.init.map_or(StaticVal::Unknown, |init| self.eval_val_depth(init, resolving_globals, depth.saturating_add(1)));
                        resolving_globals.remove(name);
                        return val;
                    }
                }
                StaticVal::Unknown
            }
            ExprKind::Member { object, name, safe: false } => {
                let enum_name = match &unparen(object).kind {
                    ExprKind::Ident(n) if self.is_std_symbol(n) => Some(n.as_str()),
                    ExprKind::Qualified { namespace, name: en }
                        if self.model.namespaces.get(&namespace.name) == Some(&NsKind::Std)
                            && self.model.ns_has(&namespace.name, &en.name) =>
                    {
                        Some(en.name.as_str())
                    }
                    _ => None,
                };
                if let Some(enum_name) = enum_name {
                    if matches!(enum_name, "BooleanOperationType" | "EntityType")
                        && self.model.enum_members(enum_name).is_some_and(|m| m.contains(&name.name))
                    {
                        return StaticVal::EnumMember { enum_name: enum_name.to_string(), member: name.name.clone() };
                    }
                }
                StaticVal::Unknown
            }
            ExprKind::Binary { op: BinaryOp::Concat, lhs, rhs } => {
                let l = self.eval_val_depth(lhs, resolving_globals, depth.saturating_add(1));
                let r = self.eval_val_depth(rhs, resolving_globals, depth.saturating_add(1));
                match (l, r) {
                    (StaticVal::Str(a), StaticVal::Str(b)) => StaticVal::Str(format!("{a}{b}")),
                    _ => StaticVal::Unknown,
                }
            }
            ExprKind::Binary { op: BinaryOp::Add, lhs, rhs } => {
                let Some(mut base) = self.eval_val_depth(lhs, resolving_globals, depth.saturating_add(1)).as_id().cloned() else {
                    return StaticVal::Unknown;
                };
                if let Some(part) = self.eval_id_addend(rhs, resolving_globals, depth.saturating_add(1)) {
                    match part {
                        IdAddend::Component(s) if !s.starts_with('*') => {
                            base.parts.push(s);
                            StaticVal::Id(base)
                        }
                        IdAddend::SubId(sub) if sub.root.is_empty() => {
                            base.parts.extend(sub.parts);
                            StaticVal::Id(base)
                        }
                        _ => StaticVal::Unknown,
                    }
                } else {
                    StaticVal::Unknown
                }
            }
            ExprKind::Call { .. } | ExprKind::Pipe { .. } => {
                if let Some(cached) = self.call_results.get(&(e.span.start, e.span.end)) {
                    return cached.clone();
                }
                let Some((callee, args)) = extract_call(e) else { return StaticVal::Unknown };
                let Some(name) = self.std_callee_name(callee) else { return StaticVal::Unknown };
                match name {
                    "makeId" => {
                        let Some(arg) = args.first() else { return StaticVal::Unknown };
                        if let StaticVal::Str(s) = self.eval_val_depth(arg, resolving_globals, depth.saturating_add(1)) {
                            if !s.starts_with('*') {
                                return StaticVal::Id(IdKey { root: String::new(), parts: vec![s] });
                            }
                        }
                        StaticVal::Unknown
                    }
                    "qNothing"
                    | "qCreatedBy"
                    | "qUnion"
                    | "qBodyType"
                    | "qEntityFilter"
                    | "qModifiableEntityFilter"
                    | "qConstructionFilter"
                    | "qSketchFilter"
                    | "qNthElement"
                    | "qOwnedByBody"
                    | "qOwnerBody"
                    | "qSubtraction"
                    | "qIntersection" => StaticVal::Query(self.eval_query_depth(e, resolving_globals, depth.saturating_add(1))),
                    _ => StaticVal::Unknown,
                }
            }
            _ => StaticVal::Unknown,
        }
    }

    fn eval_id_addend(&self, expr: &Expr, resolving_globals: &mut HashSet<String>, depth: u32) -> Option<IdAddend> {
        let e = unparen(expr);
        if let ExprKind::Number(n) = &e.kind {
            if n.is_finite() && n.fract() == 0.0 {
                let s = if *n == 0.0 { "0".to_string() } else { format!("{n}") };
                return Some(IdAddend::Component(s));
            }
            return None;
        }
        match self.eval_val_depth(e, resolving_globals, depth) {
            StaticVal::Str(s) => Some(IdAddend::Component(s)),
            StaticVal::Id(id) => Some(IdAddend::SubId(id)),
            _ => None,
        }
    }

    fn eval_query(&self, expr: &Expr) -> SymbolicQuery {
        self.eval_query_depth(expr, &mut HashSet::new(), 0)
    }

    fn eval_query_depth(&self, expr: &Expr, resolving_globals: &mut HashSet<String>, depth: u32) -> SymbolicQuery {
        if depth > 16 {
            return SymbolicQuery::default();
        }
        let e = unparen(expr);
        match &e.kind {
            ExprKind::Ident(_) => match self.eval_val_depth(e, resolving_globals, depth.saturating_add(1)) {
                StaticVal::Query(q) => q,
                StaticVal::Var(vid) => SymbolicQuery { node: QueryNode::VarRef(vid), sites: Vec::new() },
                _ => SymbolicQuery::default(),
            },
            ExprKind::Call { .. } | ExprKind::Pipe { .. } => {
                let Some((callee, args)) = extract_call(e) else { return SymbolicQuery::default() };
                let Some(name) = self.std_callee_name(callee) else { return SymbolicQuery::default() };
                let next_depth = depth.saturating_add(1);
                match name {
                    "qNothing" if args.is_empty() => SymbolicQuery { node: QueryNode::Union(Vec::new()), sites: Vec::new() },
                    "qCreatedBy" => {
                        let Some(id_expr) = args.first() else { return SymbolicQuery::default() };
                        let has_entity_type = args.get(1);
                        let is_body = has_entity_type
                            .is_some_and(|et| self.eval_val_depth(et, resolving_globals, next_depth).is_enum("EntityType", "BODY"));
                        if !is_body {
                            return SymbolicQuery::default();
                        }
                        let Some(id) = self.eval_val_depth(id_expr, resolving_globals, next_depth).as_id().cloned() else {
                            return SymbolicQuery::default();
                        };
                        let site = CreatedSite { id, span: e.span };
                        SymbolicQuery { node: QueryNode::CreatedBy(site.clone()), sites: vec![site] }
                    }
                    "qUnion" => {
                        let parts: Vec<&Expr> = match args.as_slice() {
                            [single] => {
                                let ExprKind::Array(items) = &unparen(single).kind else {
                                    return SymbolicQuery::default();
                                };
                                items.iter().collect()
                            }
                            many if (2..=4).contains(&many.len()) => many.to_vec(),
                            _ => return SymbolicQuery::default(),
                        };
                        let mut nodes = Vec::with_capacity(parts.len());
                        let mut sites = Vec::new();
                        for part in parts {
                            let q = self.eval_query_depth(part, resolving_globals, next_depth);
                            sites.extend(q.sites);
                            nodes.push(q.node);
                        }
                        SymbolicQuery { node: QueryNode::Union(nodes), sites }
                    }
                    "qBodyType" => {
                        let (Some(sub), Some(_)) = (args.first(), args.get(1)) else {
                            return SymbolicQuery::default();
                        };
                        let sub_q = self.eval_query_with_body_filter(sub, resolving_globals, next_depth);
                        SymbolicQuery { node: QueryNode::Filter(Box::new(sub_q.node)), sites: sub_q.sites }
                    }
                    "qEntityFilter" => {
                        let (Some(sub), Some(et)) = (args.first(), args.get(1)) else {
                            return SymbolicQuery::default();
                        };
                        let sub_q = if self.eval_val_depth(et, resolving_globals, next_depth).is_enum("EntityType", "BODY") {
                            self.eval_query_with_body_filter(sub, resolving_globals, next_depth)
                        } else {
                            self.eval_query_depth(sub, resolving_globals, next_depth)
                        };
                        SymbolicQuery { node: QueryNode::Filter(Box::new(sub_q.node)), sites: sub_q.sites }
                    }
                    "qModifiableEntityFilter" | "qConstructionFilter" | "qSketchFilter" | "qNthElement" => {
                        let Some(sub) = args.first() else { return SymbolicQuery::default() };
                        let sub_q = self.eval_query_depth(sub, resolving_globals, next_depth);
                        SymbolicQuery { node: QueryNode::Filter(Box::new(sub_q.node)), sites: sub_q.sites }
                    }
                    "qSubtraction" => {
                        let (Some(lhs), Some(rhs)) = (args.first(), args.get(1)) else {
                            return SymbolicQuery::default();
                        };
                        let lq = self.eval_query_depth(lhs, resolving_globals, next_depth);
                        let rq = self.eval_query_depth(rhs, resolving_globals, next_depth);
                        let mut sites = lq.sites;
                        sites.extend(rq.sites);
                        SymbolicQuery { node: QueryNode::Filter(Box::new(lq.node)), sites }
                    }
                    "qIntersection" => {
                        let parts: Vec<&Expr> = match args.as_slice() {
                            [single] => {
                                let ExprKind::Array(items) = &unparen(single).kind else {
                                    return SymbolicQuery::default();
                                };
                                items.iter().collect()
                            }
                            many if many.len() == 2 => many.to_vec(),
                            _ => return SymbolicQuery::default(),
                        };
                        let mut sites = Vec::new();
                        let mut nodes = Vec::with_capacity(parts.len());
                        for part in parts {
                            let q = self.eval_query_depth(part, resolving_globals, next_depth);
                            sites.extend(q.sites);
                            nodes.push(q.node);
                        }
                        SymbolicQuery { node: QueryNode::Intersect(nodes), sites }
                    }
                    "qOwnedByBody" | "qOwnerBody" => {
                        let mut sites = Vec::new();
                        for arg in args {
                            sites.extend(self.eval_query_depth(arg, resolving_globals, next_depth).sites);
                        }
                        SymbolicQuery { node: QueryNode::Opaque, sites }
                    }
                    _ => SymbolicQuery::default(),
                }
            }
            _ => SymbolicQuery::default(),
        }
    }

    fn eval_query_with_body_filter(&self, expr: &Expr, resolving_globals: &mut HashSet<String>, depth: u32) -> SymbolicQuery {
        let e = unparen(expr);
        if let Some((callee, args)) = extract_call(e) {
            if self.std_callee_name(callee) == Some("qCreatedBy") && args.len() == 1 {
                if let Some(id) = self.eval_val_depth(args.first().unwrap_or(&e), resolving_globals, depth).as_id().cloned() {
                    let site = CreatedSite { id, span: e.span };
                    return SymbolicQuery { node: QueryNode::CreatedBy(site.clone()), sites: vec![site] };
                }
            }
        }
        self.eval_query_depth(expr, resolving_globals, depth)
    }

    /// Record what a call that takes the body's `Context` does. `false`: it
    /// was not read, no argument being the `Context` where the callee takes it.
    fn record_call(&mut self, expr: &'a Expr) -> bool {
        let Some((callee, args)) = extract_call(expr) else { return false };
        let std_name = self.std_callee_name(callee).map(str::to_string);
        // A function of the module takes its `Context` and `Id` where it declares them.
        let helper = if std_name.is_none() { self.local_helper(callee) } else { None };
        let (context_at, id_at) = match (&std_name, &helper) {
            (Some(_), _) => (Some(0), Some(1)),
            (None, Some(h)) => (h.roles.context_at, h.roles.id_at),
            // A callee the module does not declare: by convention.
            (None, None) => (Some(0), Some(1)),
        };
        let Some(at) = context_at else { return false };
        let has_context = matches!(args.get(at).map(|e| &unparen(e).kind), Some(ExprKind::Ident(n)) if self.context_names.contains(n));
        if !has_context {
            return false;
        }
        let order = self.next_order();
        let path = self.path.clone();

        let id_val = id_at.and_then(|i| args.get(i)).map(|e| self.eval_val(e)).unwrap_or(StaticVal::Unknown);
        let op_id = id_val.as_id().cloned();
        let definition = args.get(2).and_then(|e| match &unparen(e).kind {
            ExprKind::Map(entries) => Some(entries.as_slice()),
            _ => None,
        });

        if let Some(name) = std_name.as_deref() {
            if is_unverified_kernel_op(name) {
                self.flow.coverage.unverified_kernel_ops = self.flow.coverage.unverified_kernel_ops.saturating_add(1);
            }
            if !is_non_creating_std_utility(name) {
                self.saw_operation = true;
            }
        }

        match std_name.as_deref() {
            Some(name) if is_body_producer(name) => {
                self.has_unknown_op = true;
                if let Some(ExprKind::Ident(v)) = args.get(1).map(|e| &unparen(e).kind) {
                    self.body_vars.insert(v.clone());
                }
                if let Some(id) = op_id {
                    self.flow.record_producer(id, ProducerKind::Body, path.clone(), order);
                }
                if name == "opPattern" {
                    if let Some(entries) = definition {
                        self.flow.consumers.push(Consumer::Pattern { span: expr.span, definition: entries.to_vec() });
                        self.push_field_queries(entries, &["entities"], expr.span, path, order);
                    }
                } else if name == "opThicken" {
                    if let Some(entries) = definition {
                        self.push_field_queries(entries, &["entities"], expr.span, path, order);
                    }
                } else if name == "opCreateCompositePart" {
                    if let Some(entries) = definition {
                        self.push_field_queries(entries, &["bodies"], expr.span, path, order);
                    }
                }
            }
            Some("opBoolean") => {
                let operation = field(definition, "operationType").and_then(|e| match self.eval_val(e) {
                    StaticVal::EnumMember { enum_name, member } if enum_name == "BooleanOperationType" => Some(member),
                    _ => None,
                });
                let is_union = operation.as_deref() == Some("UNION");
                let keep_tools_off = field(definition, "keepTools").is_none_or(|e| self.eval_val(e).is_absent_or_false());
                let make_solid_off = field(definition, "makeSolid").is_none_or(|e| self.eval_val(e).is_absent_or_false());
                let producer_kind = if is_union && keep_tools_off && make_solid_off {
                    ProducerKind::Union
                } else {
                    self.has_unknown_op = true;
                    ProducerKind::Opaque
                };
                if let Some(id) = op_id {
                    self.flow.record_producer(id, producer_kind, path.clone(), order);
                } else {
                    self.has_unknown_op = true;
                }
                if let Some(entries) = definition {
                    let targets = field(Some(entries), "targets").map(|e| self.eval_query(e));
                    let tools = field(Some(entries), "tools").map(|e| self.eval_query(e));
                    let grouping_off =
                        field(Some(entries), "targetsAndToolsNeedGrouping").is_none_or(|e| self.eval_val(e).is_absent_or_false());
                    let queries: Vec<SymbolicQuery> = targets.iter().cloned().chain(tools.iter().cloned()).collect();
                    if is_union {
                        self.flow.consumers.push(Consumer::BooleanUnion {
                            span: expr.span,
                            path,
                            order,
                            targets,
                            tools,
                            grouping_off,
                            queries,
                        });
                    } else {
                        // An `INTERSECTION` keeps the identity of its earliest tool: which
                        // tool that is, is not read here.
                        if keep_tools_off {
                            if let Some(consumed_by) = operation.as_deref().and_then(consuming_operation) {
                                self.end_bodies(tools, BodyEndCause::Consumed { operation: consumed_by }, &path, order);
                                if let Some(expr) = field(Some(entries), "tools") {
                                    self.record_param_ends(expr, BodyEndCause::Consumed { operation: consumed_by });
                                }
                            }
                        }
                        if !queries.is_empty() {
                            self.flow.consumers.push(Consumer::QueryUse { span: expr.span, path, order, queries });
                        }
                    }
                }
            }
            Some("opTransform") => {
                self.has_unknown_op = true;
                if let Some(id) = op_id {
                    self.flow.record_producer(id, ProducerKind::Opaque, path.clone(), order);
                }
                if let Some(entries) = definition {
                    self.push_field_queries(entries, &["bodies"], expr.span, path, order);
                }
            }
            Some("opDeleteBodies") => {
                self.has_unknown_op = true;
                if let Some(id) = op_id {
                    self.flow.record_producer(id, ProducerKind::Opaque, path.clone(), order);
                }
                if let Some(entries) = definition {
                    self.push_field_queries(entries, &["entities"], expr.span, path.clone(), order);
                    // Entities other than bodies delete their owning bodies.
                    let deleted = field(Some(entries), "entities").map(|e| self.eval_query(e));
                    self.end_bodies(deleted, BodyEndCause::Deleted, &path, order);
                    if let Some(entities) = field(Some(entries), "entities") {
                        self.record_param_ends(entities, BodyEndCause::Deleted);
                    }
                }
            }
            Some("opShell") | Some("opFlipOrientation") => {
                self.has_unknown_op = true;
                if let Some(id) = op_id {
                    self.flow.record_producer(id, ProducerKind::Opaque, path.clone(), order);
                }
                if let Some(entries) = definition {
                    self.push_field_queries(entries, &["entities"], expr.span, path, order);
                }
            }
            Some("opSplitPart") => {
                self.has_unknown_op = true;
                if let Some(id) = op_id {
                    self.flow.record_producer(id, ProducerKind::Opaque, path.clone(), order);
                }
                if let Some(entries) = definition {
                    self.push_field_queries(entries, &["targets", "tool"], expr.span, path, order);
                }
            }
            Some("opBodyDraft") => {
                self.has_unknown_op = true;
                if let Some(id) = op_id {
                    self.flow.record_producer(id, ProducerKind::Opaque, path.clone(), order);
                }
                if let Some(entries) = definition {
                    self.push_field_queries(entries, &["bodies"], expr.span, path, order);
                }
            }
            Some("opModifyCompositePart") => {
                self.has_unknown_op = true;
                if let Some(id) = op_id {
                    self.flow.record_producer(id, ProducerKind::Opaque, path.clone(), order);
                }
                if let Some(entries) = definition {
                    self.push_field_queries(entries, &["composite", "toAdd", "toRemove"], expr.span, path, order);
                }
            }
            Some(name) if is_non_creating_std_utility(name) => {}
            Some(_) => {
                // Other std operation (e.g. newSketch, opFillet, ...): record at exact ID as Opaque.
                self.has_unknown_op = true;
                if let Some(id) = op_id {
                    self.flow.record_producer(id, ProducerKind::Opaque, path, order);
                }
            }
            None => {
                let summary = helper.as_ref().and_then(|h| self.summaries.get(h.name)).cloned();
                if let Some(summary) = summary {
                    // Beside what it is known for, the call may have created anything under its `Id`.
                    let opaque = summary.pure_union_id_param.is_none() && !summary.inert;
                    self.saw_operation = self.saw_operation || opaque || summary.pure_union_id_param.is_some();
                    if opaque {
                        self.has_unknown_op = true;
                    }
                    if let Some(uidx) = summary.pure_union_id_param {
                        if let Some(id) = args.get(uidx).map(|e| self.eval_val(e)).and_then(|v| v.as_id().cloned()) {
                            self.flow.record_producer(id, ProducerKind::Union, path.clone(), order);
                        }
                    }
                    let mut known = Vec::new();
                    match &summary.return_id {
                        ReturnIdEffect::None => {}
                        ReturnIdEffect::ParamSubId { param_idx, suffix, kind } => {
                            if let Some(mut ret_id) = args.get(*param_idx).map(|e| self.eval_val(e)).and_then(|v| v.as_id().cloned()) {
                                ret_id.parts.extend(suffix.iter().cloned());
                                self.flow.record_producer(ret_id.clone(), *kind, path.clone(), order);
                                self.call_results.insert((expr.span.start, expr.span.end), StaticVal::Id(ret_id.clone()));
                                known.push(ret_id);
                            }
                        }
                        ReturnIdEffect::ProducedBody { param_idx } => {
                            if let Some(mut ret_id) = args.get(*param_idx).map(|e| self.eval_val(e)).and_then(|v| v.as_id().cloned()) {
                                ret_id.parts.push(RETURNED_BODY.to_string());
                                self.flow.record_producer(ret_id.clone(), ProducerKind::Body, path.clone(), order);
                                self.call_results.insert((expr.span.start, expr.span.end), StaticVal::Id(ret_id.clone()));
                                known.push(ret_id);
                            }
                        }
                        ReturnIdEffect::Query { param_idx, suffix, kind } => {
                            if let Some(mut ret_id) = args.get(*param_idx).map(|e| self.eval_val(e)).and_then(|v| v.as_id().cloned()) {
                                ret_id.parts.extend(suffix.iter().cloned());
                                if let Some(kind) = kind {
                                    self.flow.record_producer(ret_id.clone(), *kind, path.clone(), order);
                                    known.push(ret_id.clone());
                                }
                                // The caller finds the body where the helper says it is.
                                let site = CreatedSite { id: ret_id, span: expr.span };
                                self.call_results.insert(
                                    (expr.span.start, expr.span.end),
                                    StaticVal::Query(SymbolicQuery { node: QueryNode::CreatedBy(site.clone()), sites: vec![site] }),
                                );
                            }
                        }
                    }
                    if opaque {
                        if let Some(id) = op_id {
                            self.flow.record_producer(id.clone(), ProducerKind::Opaque, path.clone(), order);
                            self.flow.opaque_prefixes.push(OpaquePrefix { prefix: id, known, path: path.clone(), order });
                        }
                    }
                    for &pidx in &summary.body_query_params {
                        if let Some(arg_expr) = args.get(pidx) {
                            if let Some(id) = self.eval_val(arg_expr).as_id().cloned() {
                                let site = CreatedSite { id, span: arg_expr.span };
                                self.flow.consumers.push(Consumer::QueryUse {
                                    span: expr.span,
                                    path: path.clone(),
                                    order,
                                    queries: vec![SymbolicQuery { node: QueryNode::CreatedBy(site.clone()), sites: vec![site] }],
                                });
                            }
                        }
                    }
                    for &pidx in &summary.body_query_array_params {
                        if let Some(arg_expr) = args.get(pidx) {
                            let sites = self.eval_id_array(arg_expr);
                            if !sites.is_empty() {
                                self.flow.consumers.push(Consumer::QueryUse {
                                    span: expr.span,
                                    path: path.clone(),
                                    order,
                                    queries: vec![SymbolicQuery { node: QueryNode::Opaque, sites }],
                                });
                            }
                        }
                    }
                    // What the helper ends of the bodies it is given ends here: for the bodies
                    // this body made, and for a parameter of this function handed on, whose
                    // bodies this function then ends for its own caller.
                    for &(pidx, element, cause) in &summary.body_end_params {
                        let Some(arg_expr) = args.get(pidx) else { continue };
                        if element {
                            for site in self.eval_id_array(arg_expr) {
                                let end = BodyEnd { cause, path: path.clone(), order };
                                self.flow.body_ends.entry(site.id).or_default().push(end);
                            }
                        } else if let Some(id) = self.eval_val(arg_expr).as_id().cloned() {
                            let end = BodyEnd { cause, path: path.clone(), order };
                            self.flow.body_ends.entry(id).or_default().push(end);
                        }
                        // The array handed on as it is, or with one element of this function's array.
                        let handed_on = if !element {
                            self.param_read(arg_expr, false)
                        } else {
                            match &unparen(arg_expr).kind {
                                ExprKind::Array(items) if items.len() == 1 => items.first().and_then(|one| self.param_read(one, false)),
                                ExprKind::Ident(name) if self.env.binding_depth(name) == Some(0) => {
                                    self.param_index(name).map(|idx| (idx, true))
                                }
                                _ => None,
                            }
                        };
                        if let Some(read) = handed_on {
                            self.record_param_end(read, cause);
                        }
                    }
                } else {
                    // A helper that could not be read (another tab, several overloads, a cycle): it may create arbitrary child operations under `id`.
                    self.has_unknown_op = true;
                    self.saw_operation = true;
                    self.flow.coverage.opaque_operation_helpers = self.flow.coverage.opaque_operation_helpers.saturating_add(1);
                    if let Some(id) = op_id {
                        self.flow.record_producer(id.clone(), ProducerKind::Opaque, path.clone(), order);
                        self.flow.opaque_prefixes.push(OpaquePrefix { prefix: id, known: Vec::new(), path, order });
                    }
                }
            }
        }
        true
    }

    /// `qCreatedBy` of a parameter's ID, or of an element of a parameter
    /// array: the caller must have made that body before it calls.
    fn record_param_query(&mut self, expr: &Expr) {
        let Some((callee, args)) = extract_call(expr) else { return };
        if self.std_callee_name(callee) != Some("qCreatedBy") {
            return;
        }
        let of_body = match args.get(1) {
            None => true,
            Some(filter) => self.eval_val(filter).is_enum("EntityType", "BODY"),
        };
        if !of_body {
            return;
        }
        let Some(id_expr) = args.first().copied() else { return };
        if let Some(read) = self.param_read(id_expr, true) {
            self.param_queries.push(read);
        }
    }

    /// The parameter whose body `qCreatedBy(idExpr, BODY)` names: the
    /// parameter itself, or an element of the array it is -- by its name, by
    /// a loop variable over it, by an index into it (`indexed`), or by an
    /// alias of its ID. `true`: an element.
    fn param_read(&self, id_expr: &Expr, indexed: bool) -> Option<(usize, bool)> {
        match &unparen(id_expr).kind {
            ExprKind::Ident(name) => {
                if self.env.binding_depth(name) == Some(0) {
                    self.param_index(name).map(|idx| (idx, false))
                } else if let Some(&(idx, depth)) = self.loop_elements.get(name) {
                    // A loop variable over a parameter array, unless shadowed since.
                    (self.env.binding_depth(name) == Some(depth)).then_some((idx, true))
                } else {
                    None
                }
            }
            ExprKind::Index { object, .. } => {
                if !indexed {
                    return None;
                }
                let ExprKind::Ident(array) = &unparen(object).kind else { return None };
                if self.env.binding_depth(array) != Some(0) {
                    return None;
                }
                self.param_index(array).map(|idx| (idx, true))
            }
            _ => {
                // An alias of the parameter's ID.
                match self.eval_val(id_expr) {
                    StaticVal::Id(id) if id.parts.is_empty() => self.param_index(&id.root).map(|idx| (idx, false)),
                    _ => None,
                }
            }
        }
    }

    /// The parameters whose bodies `expr` names, which an operation of the
    /// helper ends: `qCreatedBy` of a parameter's ID, or of an element of a
    /// parameter array the helper loops over -- also inside a union, which
    /// names every body its parts do. A filter or an intersection over it
    /// would name only some, so nothing under one is read.
    fn record_param_ends(&mut self, expr: &'a Expr, cause: BodyEndCause) {
        let mut reads = Vec::new();
        self.collect_ended_params(expr, 0, &mut reads);
        for read in reads {
            self.record_param_end(read, cause);
        }
    }

    /// A body of a parameter that the helper ends -- with an operation of its
    /// own, or with a call of a helper that does. Kept only where the helper
    /// ends it for certain: at its own top level, after no exit depending on a
    /// condition; or once for every element of the array, which an operation
    /// of its own does only inside the loop over it (a loop may not run).
    fn record_param_end(&mut self, read: (usize, bool), cause: BodyEndCause) {
        let on_top = self.path.0.is_empty();
        let in_element_loop = matches!(self.path.0.as_slice(), [ControlStep::Loop(_)]);
        if !on_top && !in_element_loop {
            return;
        }
        let (param, element) = read;
        if in_element_loop && !element {
            return;
        }
        let exits_before = self.conditional_exits;
        self.param_ends.push(ParamEnd { param, element, cause, exits_before });
    }

    fn collect_ended_params(&self, expr: &'a Expr, depth: u32, out: &mut Vec<(usize, bool)>) {
        if depth > MAX_CARRY_DEPTH {
            return;
        }
        let Some((callee, args)) = extract_call(expr) else { return };
        match self.std_callee_name(callee) {
            Some("qUnion") => {
                let depth = depth.saturating_add(1);
                for arg in args {
                    match &unparen(arg).kind {
                        ExprKind::Array(items) => {
                            for item in items {
                                self.collect_ended_params(item, depth, out);
                            }
                        }
                        _ => self.collect_ended_params(arg, depth, out),
                    }
                }
            }
            Some("qCreatedBy") => {
                let of_body = match args.get(1) {
                    None => true,
                    Some(filter) => self.eval_val(filter).is_enum("EntityType", "BODY"),
                };
                if !of_body {
                    return;
                }
                if let Some(id_expr) = args.first() {
                    // An index into the array: how far a loop over it reaches is not read.
                    if let Some(read) = self.param_read(id_expr, false) {
                        out.push(read);
                    }
                }
            }
            _ => {}
        }
    }

    fn eval_id_array(&self, expr: &Expr) -> Vec<CreatedSite> {
        let e = unparen(expr);
        match &e.kind {
            ExprKind::Array(items) => {
                items.iter().filter_map(|item| self.eval_val(item).as_id().cloned().map(|id| CreatedSite { id, span: item.span })).collect()
            }
            ExprKind::Ident(name) => {
                if let Some(sites) = self.const_id_lists.get(name) {
                    return sites.clone();
                }
                if let Some(StaticVal::Var(vid)) = self.env.get(name) {
                    if !self.poisoned_id_lists.contains(vid) && !self.flow.poisoned_var_names.contains(name) {
                        return self.var_id_lists.get(vid).cloned().unwrap_or_default();
                    }
                }
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// Each body this body made that `query` may name stops existing here.
    fn end_bodies(&mut self, query: Option<SymbolicQuery>, cause: BodyEndCause, path: &ControlPath, order: usize) {
        let Some(query) = query else { return };
        let mut visiting = HashSet::new();
        let (_, Some(ids)) = resolve_creators(&query.node, &self.flow, path, order, &mut visiting) else {
            return;
        };
        for id in ids {
            self.flow.body_ends.entry(id).or_default().push(BodyEnd { cause, path: path.clone(), order });
        }
    }

    fn push_field_queries(&mut self, entries: &[MapEntry], fields: &[&str], span: Span, path: ControlPath, order: usize) {
        let mut queries = Vec::new();
        for name in fields {
            if let Some(expr) = field(Some(entries), name) {
                queries.push(self.eval_query(expr));
            }
        }
        if !queries.is_empty() {
            self.flow.consumers.push(Consumer::QueryUse { span, path, order, queries });
        }
    }
}

impl<'a> Visitor<'a> for Collector<'_, '_, 'a> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match &stmt.kind {
            StmtKind::Const(v) => {
                let val = v.init.as_ref().map_or(StaticVal::Unknown, |init| {
                    self.visit_expr(init);
                    if let ExprKind::Array(items) = &unparen(init).kind {
                        let sites: Vec<CreatedSite> = items
                            .iter()
                            .filter_map(|item| self.eval_val(item).as_id().cloned().map(|id| CreatedSite { id, span: item.span }))
                            .collect();
                        if !sites.is_empty() && sites.len() == items.len() {
                            self.const_id_lists.insert(v.name.name.clone(), sites);
                        }
                    }
                    match &unparen(init).kind {
                        // `ids[0]`: the first of what `ids` collected.
                        ExprKind::Index { object, index, .. } => match (&unparen(index).kind, &unparen(object).kind) {
                            (ExprKind::Number(n), ExprKind::Ident(array)) if *n == 0.0 => StaticVal::ArrayFirst(array.clone()),
                            _ => self.eval_val(init),
                        },
                        _ => self.eval_val(init),
                    }
                });
                self.env.bind(v.name.name.clone(), val);
            }
            StmtKind::Var(v) => {
                let vid = self.next_var_id();
                if let Some(init) = &v.init {
                    self.visit_expr(init);
                    let q = self.eval_query(init);
                    let written = VarWrite { node: q.node, path: self.path.clone(), order: self.next_order() };
                    self.flow.var_writes.entry(vid).or_default().push(written);
                    if let ExprKind::Array(items) = &unparen(init).kind {
                        let sites: Vec<CreatedSite> = items
                            .iter()
                            .filter_map(|item| self.eval_val(item).as_id().cloned().map(|id| CreatedSite { id, span: item.span }))
                            .collect();
                        if sites.len() == items.len() {
                            self.var_id_lists.insert(vid, sites);
                        } else {
                            self.poisoned_id_lists.insert(vid);
                        }
                    } else {
                        self.poisoned_id_lists.insert(vid);
                    }
                } else {
                    self.flow.var_writes.entry(vid).or_default();
                    self.poisoned_id_lists.insert(vid);
                }
                self.flow.var_names.insert(vid, v.name.name.clone());
                self.env.bind(v.name.name.clone(), StaticVal::Var(vid));
            }
            StmtKind::Block(b) => {
                self.env.push();
                visit::walk_block(self, b);
                self.env.pop();
            }
            StmtKind::If { cond, then, else_ } => {
                self.visit_expr(cond);
                let branch = self.next_branch_id();
                self.path.0.push(ControlStep::IfThen(branch));
                self.env.push();
                self.visit_stmt(then);
                self.env.pop();
                self.path.0.pop();
                if let Some(else_stmt) = else_ {
                    self.path.0.push(ControlStep::IfElse(branch));
                    self.env.push();
                    self.visit_stmt(else_stmt);
                    self.env.pop();
                    self.path.0.pop();
                }
            }
            StmtKind::For { init, cond, step, body } => {
                self.env.push();
                if let Some(init) = init {
                    match init.as_ref() {
                        ForInit::Var(v) => {
                            if let Some(e) = &v.init {
                                self.visit_expr(e);
                            }
                            self.env.bind(v.name.name.clone(), StaticVal::Unknown);
                        }
                        ForInit::Expr(e) => self.visit_expr(e),
                    }
                }
                let branch = self.next_branch_id();
                self.path.0.push(ControlStep::Loop(branch));
                if let Some(c) = cond {
                    self.visit_expr(c);
                }
                if let Some(s) = step {
                    self.visit_expr(s);
                }
                self.env.push();
                self.visit_stmt(body);
                self.env.pop();
                self.path.0.pop();
                self.env.pop();
            }
            StmtKind::ForIn { declared, key, value, iter, body } => {
                self.visit_expr(iter);
                let branch = self.next_branch_id();
                self.path.0.push(ControlStep::Loop(branch));
                self.env.push();
                // The loop variable may read a parameter array: a query of it
                // is a query of one of the caller's bodies.
                let element_of = if *declared { self.param_array_of(iter).map(|idx| (value.name.clone(), idx)) } else { None };
                if *declared {
                    if let Some(k) = key {
                        self.env.bind(k.name.clone(), StaticVal::Unknown);
                    }
                    self.env.bind(value.name.clone(), StaticVal::Unknown);
                }
                let previous = element_of.as_ref().and_then(|(name, idx)| {
                    let depth = self.env.frames.len().saturating_sub(1);
                    self.loop_elements.insert(name.clone(), (*idx, depth))
                });
                self.visit_stmt(body);
                if let Some((name, _)) = &element_of {
                    match previous {
                        Some(old) => {
                            self.loop_elements.insert(name.clone(), old);
                        }
                        None => {
                            self.loop_elements.remove(name);
                        }
                    }
                }
                self.env.pop();
                self.path.0.pop();
            }
            StmtKind::While { cond, body } => {
                let branch = self.next_branch_id();
                self.path.0.push(ControlStep::Loop(branch));
                self.visit_expr(cond);
                self.env.push();
                self.visit_stmt(body);
                self.env.pop();
                self.path.0.pop();
            }
            StmtKind::Try { body, catch, .. } => {
                let branch = self.next_branch_id();
                self.path.0.push(ControlStep::TryBody(branch));
                self.env.push();
                visit::walk_block(self, body);
                self.env.pop();
                self.path.0.pop();
                if let Some(catch) = catch {
                    self.path.0.push(ControlStep::TryCatch(branch));
                    self.env.push();
                    if let Some(param) = &catch.param {
                        self.env.bind(param.name.clone(), StaticVal::Unknown);
                    }
                    visit::walk_block(self, &catch.body);
                    self.env.pop();
                    self.path.0.pop();
                }
            }
            StmtKind::Return(Some(expr)) => {
                self.visit_expr(expr);
                self.returned_exprs.push(expr);
                if !self.path.0.is_empty() {
                    self.conditional_exits = self.conditional_exits.saturating_add(1);
                }
            }
            StmtKind::Return(None) | StmtKind::Throw(_) if !self.path.0.is_empty() => {
                self.conditional_exits = self.conditional_exits.saturating_add(1);
                visit::walk_stmt(self, stmt);
            }
            StmtKind::Break | StmtKind::Continue => {
                self.conditional_exits = self.conditional_exits.saturating_add(1);
            }
            _ => visit::walk_stmt(self, stmt),
        }
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        match &expr.kind {
            ExprKind::Function(sig) => {
                collect_assigned_idents_block(&sig.body, &mut self.flow.poisoned_var_names);
                self.nested_bodies.push(sig);
            }
            ExprKind::Lambda { params, body, .. } => {
                match body.as_ref() {
                    LambdaBody::Block(b) => collect_assigned_idents_block(b, &mut self.flow.poisoned_var_names),
                    LambdaBody::Expr(e) => collect_assigned_idents_expr(e, &mut self.flow.poisoned_var_names),
                }
                self.nested_lambdas.push((params.as_slice(), body.as_ref()));
            }
            ExprKind::Assign { op, target, value } => {
                self.visit_expr(target);
                self.visit_expr(value);
                // An element of a parameter array replaced: what a loop over it
                // reads is then not what the caller passed.
                if let ExprKind::Index { object, .. } = &unparen(target).kind {
                    if let ExprKind::Ident(array) = &unparen(object).kind {
                        if self.env.binding_depth(array) == Some(0) {
                            if let Some(idx) = self.param_index(array) {
                                self.reassigned_params.insert(idx);
                            }
                        }
                    }
                }
                if let ExprKind::Ident(name) = &unparen(target).kind {
                    if let Some(&(idx, _)) = self.loop_elements.get(name) {
                        self.reassigned_params.insert(idx);
                    }
                    if self.env.binding_depth(name) == Some(0) {
                        if let Some(idx) = self.param_index(name) {
                            self.reassigned_params.insert(idx);
                        }
                    }
                    if let Some(StaticVal::Var(vid)) = self.env.get(name).cloned() {
                        let node = if *op == AssignOp::Assign { self.eval_query(value).node } else { QueryNode::Unknown };
                        let written = VarWrite { node, path: self.path.clone(), order: self.next_order() };
                        self.flow.var_writes.entry(vid).or_default().push(written);
                        let mut handled_list = false;
                        if *op == AssignOp::Assign {
                            if let Some((callee, args)) = extract_call(unparen(value)) {
                                if self.std_callee_name(callee) == Some("append") && args.len() == 2 {
                                    if let (Some(first), Some(elem)) = (args.first(), args.get(1)) {
                                        if matches!(&unparen(first).kind, ExprKind::Ident(n) if n == name) {
                                            handled_list = true;
                                            let is_body_var =
                                                matches!(&unparen(elem).kind, ExprKind::Ident(b) if self.body_vars.contains(b));
                                            let elem_id = self.eval_val(elem).as_id().cloned();
                                            let is_body_prod = elem_id
                                                .as_ref()
                                                .is_some_and(|id| joined_producer_kind(&self.flow, id) == Some(ProducerKind::Body));
                                            if is_body_var || is_body_prod {
                                                self.array_body_vars.insert(name.clone());
                                            }
                                            if let Some(id) = elem_id {
                                                if let Some(list) = self.var_id_lists.get_mut(&vid) {
                                                    list.push(CreatedSite { id, span: elem.span });
                                                }
                                            } else {
                                                self.poisoned_id_lists.insert(vid);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if !handled_list {
                            self.poisoned_id_lists.insert(vid);
                        }
                    }
                }
            }
            ExprKind::Try { expr: inner, .. } => {
                let branch = self.next_branch_id();
                self.path.0.push(ControlStep::TryBody(branch));
                self.visit_expr(inner);
                self.path.0.pop();
            }
            ExprKind::Ternary { cond, then, else_ } => {
                self.visit_expr(cond);
                let branch = self.next_branch_id();
                self.path.0.push(ControlStep::TernaryThen(branch));
                self.visit_expr(then);
                self.path.0.pop();
                self.path.0.push(ControlStep::TernaryElse(branch));
                self.visit_expr(else_);
                self.path.0.pop();
            }
            ExprKind::Switch { scrutinee, cases } => {
                self.visit_expr(scrutinee);
                for entry in cases {
                    self.visit_expr(&entry.key);
                    let branch = self.next_branch_id();
                    self.path.0.push(ControlStep::SwitchCase(branch));
                    self.visit_expr(&entry.value);
                    self.path.0.pop();
                }
            }
            ExprKind::Binary { op: BinaryOp::And | BinaryOp::Or | BinaryOp::Coalesce, lhs, rhs } => {
                self.visit_expr(lhs);
                let branch = self.next_branch_id();
                self.path.0.push(ControlStep::ShortCircuit(branch));
                self.visit_expr(rhs);
                self.path.0.pop();
            }
            ExprKind::Call { .. } | ExprKind::Pipe { .. } => {
                if let ExprKind::Pipe { receiver, call } = &expr.kind {
                    self.visit_expr(receiver);
                    if let ExprKind::Call { callee, args } = &call.kind {
                        self.visit_expr(callee);
                        for arg in args {
                            self.visit_expr(arg);
                        }
                    } else {
                        self.visit_expr(call);
                    }
                } else {
                    visit::walk_expr(self, expr);
                }
                self.record_param_query(expr);
                if !self.record_call(expr) && extract_call(expr).is_some_and(|(_, args)| args.iter().any(|arg| reads_context(self, arg))) {
                    // The `Context` reaches a call that was not read as taking it.
                    self.hands_context = true;
                }
            }
            _ => visit::walk_expr(self, expr),
        }
    }
}

enum IdAddend {
    Component(String),
    SubId(IdKey),
}

fn unparen(expr: &Expr) -> &Expr {
    match &expr.kind {
        ExprKind::Paren(inner) => unparen(inner),
        _ => expr,
    }
}

fn extract_call(expr: &Expr) -> Option<(&Expr, Vec<&Expr>)> {
    match &expr.kind {
        ExprKind::Call { callee, args } => Some((callee.as_ref(), args.iter().collect())),
        ExprKind::Pipe { receiver, call } => {
            let ExprKind::Call { callee, args } = &call.kind else { return None };
            let mut all = Vec::with_capacity(args.len().saturating_add(1));
            all.push(receiver.as_ref());
            all.extend(args.iter());
            Some((callee.as_ref(), all))
        }
        _ => None,
    }
}

fn field<'a>(entries: Option<&'a [MapEntry]>, name: &str) -> Option<&'a Expr> {
    entries?.iter().find(|entry| crate::scope::literal_key(&entry.key).as_deref() == Some(name)).map(|entry| &entry.value)
}

fn union_sets(left: Option<BTreeSet<IdKey>>, right: Option<BTreeSet<IdKey>>) -> Option<BTreeSet<IdKey>> {
    match (left, right) {
        (Some(mut l), Some(r)) => {
            l.extend(r);
            Some(l)
        }
        _ => None,
    }
}

/// The boolean operations whose tools are consumed when `keepTools` is off.
fn consuming_operation(member: &str) -> Option<&'static str> {
    match member {
        "SUBTRACTION" => Some("SUBTRACTION"),
        "SUBTRACT_COMPLEMENT" => Some("SUBTRACT_COMPLEMENT"),
        _ => None,
    }
}

fn is_body_producer(name: &str) -> bool {
    matches!(
        name,
        "fCuboid"
            | "fCylinder"
            | "fCone"
            | "fEllipsoid"
            | "opPattern"
            | "opExtrude"
            | "opRevolve"
            | "opSweep"
            | "opLoft"
            | "opThicken"
            | "opSphere"
            | "opEnclose"
            | "opFillSurface"
            | "opBoundarySurface"
            | "opExtractSurface"
            | "opRuledSurface"
            | "opConstrainedSurface"
            | "opCreateBSplineSurface"
            | "opCreateCompositePart"
    )
}

fn is_non_creating_std_utility(name: &str) -> bool {
    matches!(
        name,
        "transformResultIfNecessary"
            | "processSubfeatureStatus"
            | "setErrorEntities"
            | "setHighlightedEntities"
            | "reportFeatureInfo"
            | "reportFeatureWarning"
            | "addManipulators"
            | "setFeatureComputedParameter"
            | "setProperty"
            | "setAttribute"
            | "setAttributes"
            | "debug"
            | "addDebugEntities"
            | "addDebugLine"
            | "addDebugPoint"
            | "addDebugArrow"
            | "getRemainderPatternTransform"
    )
}

fn is_unverified_kernel_op(name: &str) -> bool {
    !is_non_creating_std_utility(name) && (name.starts_with("op") || matches!(name, "fCuboid" | "fCylinder" | "fCone" | "fEllipsoid"))
}

/// Check the statically known operation and query relations in each feature,
/// function, operator, and lambda body independently.
pub fn check(module: &Module, model: &ModuleModel, out: &mut Vec<Finding>) {
    let graph = CallGraph::build(module, model);
    let _ = check_with_coverage(&graph, &helper_summaries(&graph), out);
}

/// Summaries of the module's local helpers, by name ([`HelperSummary`]), each
/// read once every helper it calls is ([`CallGraph::order`]: callees before
/// callers), so that a chain of helpers is read to its end. A helper that
/// calls itself, directly or through others, has no callee that is settled
/// first: it has no summary, and a call of it is opaque. A pass that needs
/// what a helper does to its IDs (the 2D pass asks which helpers are pure
/// UNIONs) reads them here instead of guessing from names.
pub fn helper_summaries(graph: &CallGraph) -> HashMap<String, HelperSummary> {
    let mut summaries: HashMap<String, HelperSummary> = HashMap::new();
    for &at in graph.order() {
        let Some(unit) = graph.units().get(at) else { continue };
        let (Some(name), Some(sig)) = (unit.name, unit.sig) else { continue };
        // A name with several overloads: which one a call reaches is not read here.
        if graph.in_cycle(at) || graph.model().local_overloads(name).len() != 1 {
            continue;
        }
        if let Some(summary) = summarize(graph, &summaries, sig) {
            summaries.insert(name.to_string(), summary);
        }
    }
    summaries
}

/// What one helper does to the IDs and the bodies it is given. `None` when it
/// takes no `Context`, or when nothing of it is known beyond that.
fn summarize(graph: &CallGraph, callees: &HashMap<String, HelperSummary>, sig: &FunctionSig) -> Option<HelperSummary> {
    let roles = Roles::of(&sig.params);
    // A helper without a `Context` parameter is not an operation helper.
    roles.context_at?;
    let mut collector = Collector::new(graph, callees, &sig.params);
    collector.visit_block(&sig.body);

    // No operation, the `Context` handed to nobody and no nested function that
    // could capture either: a call of the helper creates nothing.
    let inert =
        !collector.saw_operation && !collector.hands_context && collector.nested_bodies.is_empty() && collector.nested_lambdas.is_empty();

    // The `Id` the helper works under.
    let id = roles.id_at.filter(|&at| sig.params.get(at).is_some());
    let id_name = id.and_then(|at| sig.params.get(at)).map(|p| p.name.name.as_str());

    let pure_union_id_param = match (id, id_name) {
        (Some(at), Some(name))
            if !collector.has_unknown_op && collector.flow.opaque_prefixes.is_empty() && !collector.flow.producers_by_id.is_empty() =>
        {
            let all_union = collector
                .flow
                .producers_by_id
                .keys()
                .all(|key| key.root == name && joined_producer_kind(&collector.flow, key) == Some(ProducerKind::Union));
            all_union.then_some(at)
        }
        _ => None,
    };

    let mut return_id = ReturnIdEffect::None;
    if id.is_some() && id_name.is_some() && !collector.returned_exprs.is_empty() {
        let mut agreed: Option<ReturnIdEffect> = None;
        let mut consistent = true;
        for &ret in &collector.returned_exprs {
            let effect = returned_effect(&collector, ret, id.zip(id_name), &sig.params);
            if effect == ReturnIdEffect::None {
                consistent = false;
                break;
            }
            match &agreed {
                None => agreed = Some(effect),
                Some(prev) if prev != &effect => {
                    consistent = false;
                    break;
                }
                Some(_) => {}
            }
        }
        if consistent {
            return_id = agreed.unwrap_or(ReturnIdEffect::None);
        }
    }

    let mut body_query_params = Vec::new();
    let mut body_query_array_params = Vec::new();
    for &(idx, element) in &collector.param_queries {
        if element {
            if !body_query_array_params.contains(&idx) {
                body_query_array_params.push(idx);
            }
        } else {
            // A body the helper makes itself under that parameter is not one the caller must have made.
            let self_made = sig.params.get(idx).is_some_and(|p| collector.flow.producers_by_id.keys().any(|key| key.root == p.name.name));
            if !self_made && !body_query_params.contains(&idx) {
                body_query_params.push(idx);
            }
        }
    }

    let mut body_end_params = Vec::new();
    for end in &collector.param_ends {
        // Certain where nothing can stop the helper first: before the operation,
        // for one at its top level; anywhere, for one inside a loop over the
        // array, whose later iterations that would cut short.
        let unconditional = if end.element { collector.conditional_exits == 0 } else { end.exits_before == 0 };
        let kept = (end.param, end.element, end.cause);
        if unconditional && !collector.reassigned_params.contains(&end.param) && !body_end_params.contains(&kept) {
            body_end_params.push(kept);
        }
    }

    let plain = pure_union_id_param.is_none()
        && return_id == ReturnIdEffect::None
        && !inert
        && body_query_params.is_empty()
        && body_query_array_params.is_empty()
        && body_end_params.is_empty();
    if plain {
        return None;
    }
    Some(HelperSummary { id_param: id, pure_union_id_param, return_id, body_query_params, body_query_array_params, body_end_params, inert })
}

/// What a helper returns about the parameters it is given. `id`: its `Id`
/// parameter, where it is and how it is named.
fn returned_effect(collector: &Collector<'_, '_, '_>, ret: &Expr, id: Option<(usize, &str)>, params: &[Param]) -> ReturnIdEffect {
    let Some((id_at, id_name)) = id else { return ReturnIdEffect::None };
    match collector.eval_val(ret) {
        StaticVal::Id(key) => {
            if key.root != id_name {
                return ReturnIdEffect::None;
            }
            // An opaque helper of the body given a prefix of the ID may have
            // produced a body exactly there: the kind is not exact.
            match joined_producer_kind(&collector.flow, &key) {
                Some(kind @ (ProducerKind::Body | ProducerKind::Union)) if !under_opaque_prefix(&collector.flow, &key) => {
                    ReturnIdEffect::ParamSubId { param_idx: id_at, suffix: key.parts, kind }
                }
                _ => ReturnIdEffect::None,
            }
        }
        // `const first = ids[0]; return first;` where `ids` collected the bodies the helper made.
        StaticVal::ArrayFirst(array) if collector.array_body_vars.contains(&array) => ReturnIdEffect::ProducedBody { param_idx: id_at },
        StaticVal::Query(query) => {
            let [site] = query.sites.as_slice() else {
                return ReturnIdEffect::None;
            };
            // The body is under the ID of one of the parameters: that
            // parameter says where the caller finds it.
            match params.iter().position(|p| p.name.name == site.id.root) {
                None => ReturnIdEffect::None,
                Some(param_idx) => {
                    let kind = match joined_producer_kind(&collector.flow, &site.id) {
                        Some(kind @ (ProducerKind::Body | ProducerKind::Union)) if !under_opaque_prefix(&collector.flow, &site.id) => {
                            Some(kind)
                        }
                        _ => None,
                    };
                    ReturnIdEffect::Query { param_idx, suffix: site.id.parts.clone(), kind }
                }
            }
        }
        _ => match &unparen(ret).kind {
            ExprKind::Index { object, index, .. } => match (&unparen(index).kind, &unparen(object).kind) {
                (ExprKind::Number(n), ExprKind::Ident(array)) if *n == 0.0 && collector.array_body_vars.contains(array) => {
                    ReturnIdEffect::ProducedBody { param_idx: id_at }
                }
                _ => ReturnIdEffect::None,
            },
            _ => ReturnIdEffect::None,
        },
    }
}

/// Does `expr` read the body's `Context`, directly or through a `const`?
fn reads_context(collector: &Collector<'_, '_, '_>, expr: &Expr) -> bool {
    struct V<'c, 'g, 'm, 'a>(&'c Collector<'g, 'm, 'a>, &'c mut bool);
    impl<'e, 'c, 'g, 'm, 'a> Visitor<'e> for V<'c, 'g, 'm, 'a> {
        fn visit_expr(&mut self, e: &'e Expr) {
            if let ExprKind::Ident(name) = &e.kind {
                if matches!(self.0.env.get(name), Some(StaticVal::Context)) {
                    *self.1 = true;
                }
            }
            visit::walk_expr(self, e);
        }
    }
    let mut found = false;
    V(collector, &mut found).visit_expr(expr);
    found
}

/// [`check`], with the helpers' summaries from [`helper_summaries`] so that a
/// caller computes them once, and what the pass could not verify.
pub fn check_with_coverage(graph: &CallGraph, summaries: &HashMap<String, HelperSummary>, out: &mut Vec<Finding>) -> OperationCoverage {
    let mut coverage = OperationCoverage::default();
    let feature_sig_spans = crate::ast_util::feature_sig_spans(graph.module());
    let mut jobs: Vec<BodyJob<'_>> = Vec::new();
    let mut lambdas: Vec<(&[Param], &LambdaBody)> = Vec::new();

    for (_, _, sig, _) in crate::ast_util::features(graph.module()) {
        jobs.push(BodyJob { sig, is_feature_root: true });
    }

    struct TopCollector<'b, 'a> {
        feature_sig_spans: &'b HashSet<(u32, u32)>,
        jobs: &'b mut Vec<BodyJob<'a>>,
        lambdas: &'b mut Vec<(&'a [Param], &'a LambdaBody)>,
    }

    impl<'a> Visitor<'a> for TopCollector<'_, 'a> {
        fn visit_function_sig(&mut self, sig: &'a FunctionSig) {
            if !self.feature_sig_spans.contains(&(sig.span.start, sig.span.end)) {
                self.jobs.push(BodyJob { sig, is_feature_root: false });
            }
        }

        fn visit_expr(&mut self, expr: &'a Expr) {
            match &expr.kind {
                ExprKind::Function(sig) => {
                    if !self.feature_sig_spans.contains(&(sig.span.start, sig.span.end)) {
                        self.jobs.push(BodyJob { sig, is_feature_root: false });
                    }
                }
                ExprKind::Lambda { params, body, .. } => {
                    self.lambdas.push((params.as_slice(), body.as_ref()));
                }
                _ => visit::walk_expr(self, expr),
            }
        }
    }

    let mut top = TopCollector { feature_sig_spans: &feature_sig_spans, jobs: &mut jobs, lambdas: &mut lambdas };
    top.visit_module(graph.module());

    let mut idx = 0usize;
    while let Some((sig, is_feature_root)) = jobs.get(idx).map(|j| (j.sig, j.is_feature_root)) {
        idx = idx.saturating_add(1);
        let mut collector = Collector::new(graph, summaries, &sig.params);
        collector.visit_block(&sig.body);
        evaluate_flow(&collector.flow, is_feature_root, out);
        coverage.opaque_operation_helpers =
            coverage.opaque_operation_helpers.saturating_add(collector.flow.coverage.opaque_operation_helpers);
        coverage.unverified_kernel_ops = coverage.unverified_kernel_ops.saturating_add(collector.flow.coverage.unverified_kernel_ops);
        for nested in collector.nested_bodies {
            jobs.push(BodyJob { sig: nested, is_feature_root: false });
        }
        lambdas.extend(collector.nested_lambdas);
    }

    let mut lidx = 0usize;
    while let Some((params, body)) = lambdas.get(lidx).copied() {
        lidx = lidx.saturating_add(1);
        let mut collector = Collector::new(graph, summaries, params);
        match body {
            LambdaBody::Block(block) => collector.visit_block(block),
            LambdaBody::Expr(expr) => collector.visit_expr(expr),
        }
        evaluate_flow(&collector.flow, false, out);
        coverage.opaque_operation_helpers =
            coverage.opaque_operation_helpers.saturating_add(collector.flow.coverage.opaque_operation_helpers);
        coverage.unverified_kernel_ops = coverage.unverified_kernel_ops.saturating_add(collector.flow.coverage.unverified_kernel_ops);
        for sig in collector.nested_bodies {
            let mut sub = Collector::new(graph, summaries, &sig.params);
            sub.visit_block(&sig.body);
            evaluate_flow(&sub.flow, false, out);
            coverage.opaque_operation_helpers =
                coverage.opaque_operation_helpers.saturating_add(sub.flow.coverage.opaque_operation_helpers);
            coverage.unverified_kernel_ops = coverage.unverified_kernel_ops.saturating_add(sub.flow.coverage.unverified_kernel_ops);
            lambdas.extend(sub.nested_lambdas);
        }
        lambdas.extend(collector.nested_lambdas);
    }
    coverage
}

fn evaluate_flow(flow: &Flow, is_feature_root: bool, out: &mut Vec<Finding>) {
    for consumer in &flow.consumers {
        match consumer {
            Consumer::Pattern { span, definition } => check_pattern(*span, definition, out),
            Consumer::BooleanUnion { span, path, order, targets, tools, grouping_off, queries } => {
                for query in queries {
                    check_query(flow, is_feature_root, path, *order, query, *span, out);
                }
                if *grouping_off {
                    check_boolean_union_tools(flow, *span, path, *order, targets.as_ref(), tools.as_ref(), out);
                }
            }
            Consumer::QueryUse { span, path, order, queries } => {
                for query in queries {
                    check_query(flow, is_feature_root, path, *order, query, *span, out);
                }
            }
        }
    }
}

fn check_pattern(span: Span, definition: &[MapEntry], out: &mut Vec<Finding>) {
    let (Some(transforms), Some(names)) = (field(Some(definition), "transforms"), field(Some(definition), "instanceNames")) else {
        return;
    };
    let (ExprKind::Array(transforms), ExprKind::Array(names)) = (&unparen(transforms).kind, &unparen(names).kind) else {
        return;
    };
    if transforms.len() != names.len() {
        out.push(Finding::new(
            "pattern-instance-name-count",
            span,
            format!(
                "opPattern requires one instance name per transform: {} transform(s), {} instance name(s)",
                transforms.len(),
                names.len()
            ),
        ));
    }
}

fn has_dominating_body_producer(flow: &Flow, id: &IdKey, consumer_path: &ControlPath, consumer_order: usize) -> bool {
    let Some(records) = flow.producers_by_id.get(id) else { return false };
    let mut saw_dominating_body = false;
    for rec in records {
        if rec.path.is_prefix_of(consumer_path) && rec.order < consumer_order {
            match rec.kind {
                ProducerKind::Body => saw_dominating_body = true,
                ProducerKind::Union | ProducerKind::Opaque => {}
            }
        }
    }
    saw_dominating_body
}

fn collect_assigned_idents_block(block: &Block, out: &mut HashSet<String>) {
    struct V<'a>(&'a mut HashSet<String>);
    impl<'e> Visitor<'e> for V<'_> {
        fn visit_expr(&mut self, expr: &'e Expr) {
            if let ExprKind::Assign { target, .. } = &expr.kind {
                if let ExprKind::Ident(name) = &unparen(target).kind {
                    self.0.insert(name.clone());
                }
            }
            visit::walk_expr(self, expr);
        }
    }
    V(out).visit_block(block);
}

fn collect_assigned_idents_expr(expr: &Expr, out: &mut HashSet<String>) {
    struct V<'a>(&'a mut HashSet<String>);
    impl<'e> Visitor<'e> for V<'_> {
        fn visit_expr(&mut self, e: &'e Expr) {
            if let ExprKind::Assign { target, .. } = &e.kind {
                if let ExprKind::Ident(name) = &unparen(target).kind {
                    self.0.insert(name.clone());
                }
            }
            visit::walk_expr(self, e);
        }
    }
    V(out).visit_expr(expr);
}

fn resolve_creators(
    node: &QueryNode,
    flow: &Flow,
    consumer_path: &ControlPath,
    consumer_order: usize,
    visiting: &mut HashSet<VarId>,
) -> (Option<BTreeSet<IdKey>>, Option<BTreeSet<IdKey>>) {
    match node {
        QueryNode::Unknown | QueryNode::Opaque => (None, None),
        QueryNode::CreatedBy(site) => {
            if covered_by_opaque_prefix(flow, &site.id, consumer_path, consumer_order) {
                return (None, None);
            }
            match joined_producer_kind(flow, &site.id) {
                Some(ProducerKind::Body) => {
                    let set = BTreeSet::from([site.id.clone()]);
                    (Some(set.clone()), Some(set))
                }
                Some(ProducerKind::Union) if !has_non_union_descendant(flow, &site.id) => (Some(BTreeSet::new()), Some(BTreeSet::new())),
                _ => (None, None),
            }
        }
        QueryNode::VarRef(vid) => {
            if flow.var_names.get(vid).is_some_and(|n| flow.poisoned_var_names.contains(n)) {
                return (None, None);
            }
            let Some(writes) = flow.var_writes.get(vid) else { return (None, None) };
            if writes.is_empty() {
                return (None, None);
            }
            if !visiting.insert(*vid) {
                return (None, Some(BTreeSet::new()));
            }
            let mut upper = Some(BTreeSet::new());
            for write in writes {
                let (_, wu) = resolve_creators(&write.node, flow, consumer_path, consumer_order, visiting);
                upper = union_sets(upper, wu);
            }
            visiting.remove(vid);
            (None, upper)
        }
        QueryNode::Union(parts) => {
            let mut exact = Some(BTreeSet::new());
            let mut upper = Some(BTreeSet::new());
            for part in parts {
                let (pe, pu) = resolve_creators(part, flow, consumer_path, consumer_order, visiting);
                exact = union_sets(exact, pe);
                upper = union_sets(upper, pu);
            }
            (exact, upper)
        }
        QueryNode::Filter(inner) => {
            let (_, upper) = resolve_creators(inner, flow, consumer_path, consumer_order, visiting);
            (None, upper)
        }
        QueryNode::Intersect(parts) => {
            let mut upper: Option<BTreeSet<IdKey>> = None;
            for part in parts {
                let (_, pu) = resolve_creators(part, flow, consumer_path, consumer_order, visiting);
                if let Some(u) = pu {
                    upper = Some(match upper {
                        Some(prev) => prev.intersection(&u).cloned().collect(),
                        None => u,
                    });
                }
            }
            (None, upper)
        }
    }
}

fn check_boolean_union_tools(
    flow: &Flow,
    span: Span,
    consumer_path: &ControlPath,
    consumer_order: usize,
    targets: Option<&SymbolicQuery>,
    tools: Option<&SymbolicQuery>,
    out: &mut Vec<Finding>,
) {
    let (Some(targets), Some(tools)) = (targets, tools) else { return };
    let (Some(target_creators), _) = resolve_creators(&targets.node, flow, consumer_path, consumer_order, &mut HashSet::new()) else {
        return;
    };
    let (_, Some(tool_creators)) = resolve_creators(&tools.node, flow, consumer_path, consumer_order, &mut HashSet::new()) else {
        return;
    };
    let mut missing = Vec::new();
    for creator in &target_creators {
        if !has_dominating_body_producer(flow, creator, consumer_path, consumer_order) {
            continue;
        }
        let covered = tool_creators.iter().any(|tool_id| tool_id.is_prefix_of(creator));
        if !covered {
            missing.push(creator.to_string());
        }
    }
    if !missing.is_empty() {
        out.push(Finding::new(
            "boolean-union-tools",
            span,
            format!("UNION target body creator(s) {missing:?} are absent from the tools; every target must also be a tool, or use a tools-only union"),
        ));
    }
}

fn joined_producer_kind(flow: &Flow, id: &IdKey) -> Option<ProducerKind> {
    let records = flow.producers_by_id.get(id)?;
    let mut iter = records.iter();
    let first = iter.next()?.kind;
    Some(iter.fold(first, |acc, rec| acc.join(rec.kind)))
}

fn has_non_union_descendant(flow: &Flow, id: &IdKey) -> bool {
    flow.producers_by_id
        .keys()
        .any(|other| other != id && id.is_prefix_of(other) && joined_producer_kind(flow, other) != Some(ProducerKind::Union))
}

fn has_any_descendant(flow: &Flow, id: &IdKey) -> bool {
    flow.producers_by_id.keys().any(|other| other != id && id.is_prefix_of(other))
}

/// Does `opaque` stand for what may be at `id`? The prefix of a helper that
/// could not be read in full covers its ID and everything under it -- beside
/// [`OpaquePrefix::known`], the IDs a summarized helper produces exactly. The
/// prefix the call of a summarized helper pushes is a prefix of what the helper
/// returns (the call's ID plus a suffix); it covers the other, unknown
/// descendants only, and does not mask the record it is known for. The prefix
/// of another such helper (`helper(context, id)` beside `helper(context, id + "x")`)
/// does.
fn covers(opaque: &OpaquePrefix, id: &IdKey) -> bool {
    opaque.prefix.is_prefix_of(id) && !opaque.known.iter().any(|known| known == id)
}

fn covered_by_opaque_prefix(flow: &Flow, id: &IdKey, consumer_path: &ControlPath, consumer_order: usize) -> bool {
    flow.opaque_prefixes
        .iter()
        .any(|opaque| covers(opaque, id) && (opaque.order < consumer_order || opaque.path.shared_loop(consumer_path)))
}

/// Is `id` covered by the prefix of an opaque helper at all, whatever the path
/// or the order? Such a helper may have produced a body exactly there.
fn under_opaque_prefix(flow: &Flow, id: &IdKey) -> bool {
    flow.opaque_prefixes.iter().any(|opaque| covers(opaque, id))
}

fn check_query(
    flow: &Flow,
    is_feature_root: bool,
    consumer_path: &ControlPath,
    consumer_order: usize,
    query: &SymbolicQuery,
    span: Span,
    out: &mut Vec<Finding>,
) {
    let mut candidates: BTreeSet<&IdKey> = BTreeSet::new();
    for (id, records) in &flow.producers_by_id {
        if joined_producer_kind(flow, id) == Some(ProducerKind::Body)
            && records
                .iter()
                .any(|rec| rec.kind == ProducerKind::Body && rec.path.is_prefix_of(consumer_path) && rec.order < consumer_order)
        {
            candidates.insert(id);
        }
    }

    for site in &query.sites {
        let id = &site.id;
        if covered_by_opaque_prefix(flow, id, consumer_path, consumer_order) {
            continue;
        }
        match joined_producer_kind(flow, id) {
            Some(ProducerKind::Union) => {
                if (!is_feature_root && id.parts.is_empty()) || has_non_union_descendant(flow, id) {
                    continue;
                }
                out.push(Finding::new(
                    "invalid-operation-body-query",
                    site.span,
                    format!(
                        "qCreatedBy targets UNION operation {id}, which preserves the earliest tool body's identity instead of creating a body under the union ID; query a surviving tool creator"
                    ),
                ));
            }
            None => {
                if !is_feature_root || id.parts.is_empty() || has_any_descendant(flow, id) {
                    continue;
                }
                if let Some(hit) = id_suggestion(id, &candidates) {
                    out.push(Finding::new(
                        "invalid-operation-body-query",
                        site.span,
                        format!("qCreatedBy references unknown body-producing operation {id}; did you mean {hit}?"),
                    ));
                }
            }
            Some(ProducerKind::Body) => {
                if let Some(end) = ended_before(flow, id, consumer_path, consumer_order) {
                    let message = match end.cause {
                        BodyEndCause::Deleted => {
                            format!("qCreatedBy targets {id}, a body opDeleteBodies deleted before this query, so the query is empty at regeneration")
                        }
                        BodyEndCause::Consumed { operation } => format!(
                            "qCreatedBy targets {id}, a tool body the {operation} consumed before this query (keepTools is off), so the query is empty at regeneration; keep the tools, or query a body that survives"
                        ),
                    };
                    out.push(Finding::new("invalid-operation-body-query", site.span, message));
                }
            }
            Some(ProducerKind::Opaque) => {}
        }
    }

    // What the use reads through a `var` that was given its value once, before.
    let mut carried = Vec::new();
    carried_sites(&query.node, flow, consumer_path, consumer_order, "", 0, &mut carried);
    for (id, holder) in carried {
        if query.sites.iter().any(|site| site.id == id) {
            continue;
        }
        if covered_by_opaque_prefix(flow, &id, consumer_path, consumer_order) {
            continue;
        }
        match joined_producer_kind(flow, &id) {
            Some(ProducerKind::Union) => {
                if (!is_feature_root && id.parts.is_empty()) || has_non_union_descendant(flow, &id) {
                    continue;
                }
                out.push(Finding::new(
                    "invalid-operation-body-query",
                    span,
                    format!(
                        "`{holder}` holds the query of UNION operation {id}, which preserves the earliest tool body's identity instead of creating a body under the union ID; query a surviving tool creator"
                    ),
                ));
            }
            Some(ProducerKind::Body) => {
                if let Some(end) = ended_before(flow, &id, consumer_path, consumer_order) {
                    let gone = match end.cause {
                        BodyEndCause::Deleted => "a body opDeleteBodies deleted".to_string(),
                        BodyEndCause::Consumed { operation } => format!("a tool body the {operation} consumed"),
                    };
                    out.push(Finding::new(
                        "invalid-operation-body-query",
                        span,
                        format!("`{holder}` holds the query of {id}, {gone} before this use, so the query is empty at regeneration"),
                    ));
                }
            }
            _ => {}
        }
    }
}

/// The operations whose bodies `node` names through a `var`: each `var` on
/// the way was given its value once, before, on a path that leads to the use,
/// so that value is what the use reads. One given another value anywhere (a
/// branch, a loop, a function of the body) is not read. `holder`: the name of
/// the `var` the use reads.
fn carried_sites(
    node: &QueryNode,
    flow: &Flow,
    use_path: &ControlPath,
    use_order: usize,
    holder: &str,
    depth: u32,
    out: &mut Vec<(IdKey, String)>,
) {
    if depth > MAX_CARRY_DEPTH {
        return;
    }
    match node {
        QueryNode::VarRef(vid) => {
            let Some(name) = flow.var_names.get(vid).map(String::as_str) else { return };
            if flow.poisoned_var_names.contains(name) {
                return;
            }
            let Some([only]) = flow.var_writes.get(vid).map(Vec::as_slice) else { return };
            if only.path.is_prefix_of(use_path) && only.order < use_order {
                carried_sites(&only.node, flow, use_path, use_order, name, depth.saturating_add(1), out);
            }
        }
        QueryNode::Union(parts) => {
            for part in parts {
                carried_sites(part, flow, use_path, use_order, holder, depth, out);
            }
        }
        QueryNode::Filter(inner) => carried_sites(inner, flow, use_path, use_order, holder, depth, out),
        QueryNode::CreatedBy(site) => out.push((site.id.clone(), holder.to_string())),
        QueryNode::Unknown | QueryNode::Opaque | QueryNode::Intersect(_) => {}
    }
}

/// The latest event before the query, on a path that leads to it, by which the
/// body stopped existing -- unless the body was made again in between.
fn ended_before<'f>(flow: &'f Flow, id: &IdKey, consumer_path: &ControlPath, consumer_order: usize) -> Option<&'f BodyEnd> {
    let end = flow
        .body_ends
        .get(id)?
        .iter()
        .filter(|end| end.path.is_prefix_of(consumer_path) && end.order < consumer_order)
        .max_by_key(|end| end.order)?;
    let made_again = flow.producers_by_id.get(id).is_some_and(|records| {
        records.iter().any(|rec| {
            rec.kind == ProducerKind::Body && rec.path.is_prefix_of(consumer_path) && rec.order > end.order && rec.order < consumer_order
        })
    });
    if made_again {
        None
    } else {
        Some(end)
    }
}

fn id_suggestion<'a>(id: &IdKey, candidates: &'a BTreeSet<&'a IdKey>) -> Option<&'a IdKey> {
    let target_parent = id.parent()?;
    let target_last = id.last_part()?;
    let target_len = target_last.chars().count();
    if target_len > MAX_NEAR_MISS_LEN {
        return None;
    }

    let mut best_dist: Option<usize> = None;
    let mut best_candidate: Option<&'a IdKey> = None;
    let mut tied = false;

    for &candidate in candidates {
        if candidate.parent() != Some(target_parent) {
            continue;
        }
        let Some(cand_last) = candidate.last_part() else { continue };
        let cand_len = cand_last.chars().count();
        if cand_len > MAX_NEAR_MISS_LEN || cand_last == target_last {
            continue;
        }
        let max_len = target_len.max(cand_len);
        let d = crate::imports::edit_distance(target_last, cand_last);
        if d > 3 || d.saturating_mul(2) > max_len {
            continue;
        }
        match best_dist {
            None => {
                best_dist = Some(d);
                best_candidate = Some(candidate);
                tied = false;
            }
            Some(bd) if d < bd => {
                best_dist = Some(d);
                best_candidate = Some(candidate);
                tied = false;
            }
            Some(bd) if d == bd => {
                tied = true;
            }
            Some(_) => {}
        }
    }

    if tied {
        None
    } else {
        best_candidate
    }
}
