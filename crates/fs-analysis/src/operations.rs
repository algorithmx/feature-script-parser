//! Conservative relations between feature operations and the body queries they consume.
//!
//! Only literal operation IDs, local const aliases and query expressions whose
//! creators are known here participate. Dynamic control flow and every other
//! expression are unknown, not evidence of an empty query.

use crate::model::ModuleModel;
use crate::Finding;
use fs_syntax::ast::*;
use fs_syntax::visit::{self, Visitor};
use fs_syntax::Span;
use std::collections::{BTreeSet, HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Producer {
    Body,
    Union,
    Opaque,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OperationKind {
    Boolean,
    Pattern,
    Transform,
    Other,
}

struct Operation<'a> {
    kind: OperationKind,
    span: Span,
    definition: Option<&'a [MapEntry]>,
    dynamic: bool,
}

struct Flow<'a> {
    model: &'a ModuleModel<'a>,
    consts: HashMap<String, &'a Expr>,
    dynamic_consts: HashSet<String>,
    producers: HashMap<String, Producer>,
    dynamic_producers: HashSet<String>,
    operations: Vec<Operation<'a>>,
}

impl<'a> Flow<'a> {
    fn new(model: &'a ModuleModel<'a>) -> Self {
        Self {
            model,
            consts: HashMap::new(),
            dynamic_consts: HashSet::new(),
            producers: HashMap::new(),
            dynamic_producers: HashSet::new(),
            operations: Vec::new(),
        }
    }

    fn collect_call(&mut self, e: &'a Expr, dynamic: bool, model: &ModuleModel) {
        let ExprKind::Call { callee, args } = &e.kind else { return };
        let ExprKind::Ident(name) = &callee.kind else { return };
        if !matches!(args.first().map(unparen).map(|e| &e.kind), Some(ExprKind::Ident(context)) if context == "context") {
            return;
        }
        let Some(id_expr) = args.get(1) else { return };
        let Some(id) = id_key(id_expr, &self.consts, &self.dynamic_consts, &mut HashSet::new()) else { return };
        let std_operation = std_callee(model, name);
        let kind = match name.as_str() {
            "opBoolean" if std_operation => OperationKind::Boolean,
            "opPattern" if std_operation => OperationKind::Pattern,
            "opTransform" if std_operation => OperationKind::Transform,
            _ => OperationKind::Other,
        };
        let definition = args.get(2).and_then(|e| match &unparen(e).kind {
            ExprKind::Map(entries) => Some(entries.as_slice()),
            _ => None,
        });
        let producer = match (kind, name.as_str()) {
            (_, "fCuboid") if std_operation => Producer::Body,
            (OperationKind::Boolean, _)
                if member_field(definition, "operationType", &self.consts, &self.dynamic_consts).as_deref() == Some("UNION") =>
            {
                Producer::Union
            }
            (OperationKind::Boolean, _) | (OperationKind::Transform, _) | (OperationKind::Other, _) => Producer::Opaque,
            (OperationKind::Pattern, _) => Producer::Body,
        };
        self.producers
            .entry(id.clone())
            .and_modify(|old| {
                if *old != producer {
                    *old = Producer::Opaque;
                }
            })
            .or_insert(producer);
        if dynamic {
            self.dynamic_producers.insert(id);
        }
        if kind != OperationKind::Other {
            self.operations.push(Operation { kind, span: e.span, definition, dynamic });
        }
    }
}

fn std_callee(model: &ModuleModel, name: &str) -> bool {
    !model.globals.contains_key(name) && model.std_has(name) && model.is_std_symbol(name)
}

struct Collector<'m, 'a> {
    flow: &'m mut Flow<'a>,
    model: &'m ModuleModel<'a>,
    control_depth: u32,
}

impl<'a> Visitor<'a> for Collector<'_, 'a> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match &stmt.kind {
            StmtKind::Const(v) => {
                if let Some(init) = &v.init {
                    self.flow.consts.insert(v.name.name.clone(), init);
                    if self.control_depth > 0 {
                        self.flow.dynamic_consts.insert(v.name.name.clone());
                    } else {
                        self.flow.dynamic_consts.remove(&v.name.name);
                    }
                }
            }
            StmtKind::If { .. } | StmtKind::For { .. } | StmtKind::ForIn { .. } | StmtKind::While { .. } | StmtKind::Try { .. } => {
                self.control_depth = self.control_depth.saturating_add(1);
                visit::walk_stmt(self, stmt);
                self.control_depth = self.control_depth.saturating_sub(1);
                return;
            }
            _ => {}
        }
        visit::walk_stmt(self, stmt);
    }

    fn visit_expr(&mut self, e: &'a Expr) {
        if matches!(e.kind, ExprKind::Function(_) | ExprKind::Lambda { .. }) {
            return;
        }
        self.flow.collect_call(e, self.control_depth > 0, self.model);
        visit::walk_expr(self, e);
    }
}

/// Check the statically known relations in each feature independently.
pub fn check(module: &Module, model: &ModuleModel, out: &mut Vec<Finding>) {
    for (_, _, sig, _) in crate::ast_util::features(module) {
        let mut flow = Flow::new(model);
        Collector { flow: &mut flow, model, control_depth: 0 }.visit_block(&sig.body);
        for operation in &flow.operations {
            if operation.dynamic {
                continue;
            }
            let Some(definition) = operation.definition else { continue };
            match operation.kind {
                OperationKind::Pattern => check_pattern(operation.span, definition, out),
                OperationKind::Boolean => check_boolean(&flow, operation.span, definition, out),
                OperationKind::Transform => {
                    if let Some(bodies) = field(definition, "bodies") {
                        check_query(&flow, bodies, out);
                    }
                }
                OperationKind::Other => {}
            }
        }
    }
}

fn check_pattern(span: Span, definition: &[MapEntry], out: &mut Vec<Finding>) {
    let (Some(transforms), Some(names)) = (field(definition, "transforms"), field(definition, "instanceNames")) else { return };
    let (ExprKind::Array(transforms), ExprKind::Array(names)) = (&unparen(transforms).kind, &unparen(names).kind) else { return };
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

fn check_boolean(flow: &Flow, span: Span, definition: &[MapEntry], out: &mut Vec<Finding>) {
    for name in ["targets", "tools"] {
        if let Some(query) = field(definition, name) {
            check_query(flow, query, out);
        }
    }
    if member_field(Some(definition), "operationType", &flow.consts, &flow.dynamic_consts).as_deref() != Some("UNION")
        || matches!(field(definition, "targetsAndToolsNeedGrouping").map(unparen).map(|e| &e.kind), Some(ExprKind::Bool(true)))
    {
        return;
    }
    let (Some(targets), Some(tools)) = (field(definition, "targets"), field(definition, "tools")) else { return };
    let targets_query = query(flow, targets, &mut HashSet::new());
    let tools_query = query(flow, tools, &mut HashSet::new());
    let (Some(target_creators), Some(tool_creators)) = (targets_query.creators, tools_query.creators) else { return };
    let missing: Vec<String> = target_creators.difference(&tool_creators).cloned().collect();
    if !missing.is_empty() {
        out.push(Finding::new(
            "boolean-union-tools",
            span,
            format!("UNION target body creator(s) {missing:?} are absent from the tools; every target must also be a tool, or use a tools-only union"),
        ));
    }
}

#[derive(Default)]
struct Query {
    creators: Option<BTreeSet<String>>,
    sites: Vec<CreatedSite>,
}

struct CreatedSite {
    id: Option<String>,
    span: Span,
}

fn check_query(flow: &Flow, expr: &Expr, out: &mut Vec<Finding>) {
    let query = query(flow, expr, &mut HashSet::new());
    let candidates: BTreeSet<String> = flow
        .producers
        .iter()
        .filter(|(id, producer)| **producer == Producer::Body && !flow.dynamic_producers.contains(*id))
        .map(|(id, _)| id.clone())
        .collect();
    for site in query.sites {
        let Some(id) = site.id else { continue };
        if flow.dynamic_producers.contains(&id) {
            continue;
        }
        match flow.producers.get(&id) {
            Some(Producer::Union) => out.push(Finding::new(
                "invalid-operation-body-query",
                site.span,
                format!("qCreatedBy targets UNION operation {id}, which preserves the earliest tool body's identity instead of creating a body under the union ID; query a surviving tool creator"),
            )),
            None => {
                if let Some(hit) = id_suggestion(&id, &candidates) {
                    out.push(Finding::new(
                        "invalid-operation-body-query",
                        site.span,
                        format!("qCreatedBy references unknown body-producing operation {id}; did you mean {hit}?"),
                    ));
                }
            }
            _ => {}
        }
    }
}

fn query(flow: &Flow, expr: &Expr, resolving: &mut HashSet<String>) -> Query {
    let e = unparen(expr);
    match &e.kind {
        ExprKind::Ident(name) => {
            if flow.dynamic_consts.contains(name) {
                return Query::default();
            }
            if !resolving.insert(name.clone()) {
                return Query::default();
            }
            let result = flow.consts.get(name).map_or_else(Query::default, |init| query(flow, init, resolving));
            resolving.remove(name);
            result
        }
        ExprKind::Call { callee, args } => {
            let ExprKind::Ident(name) = &callee.kind else { return Query::default() };
            if !std_callee(flow.model, name) {
                return Query::default();
            }
            match name.as_str() {
                "qCreatedBy" => {
                    let (Some(id_expr), Some(entity_type)) = (args.first(), args.get(1)) else { return Query::default() };
                    if member_name(entity_type, &flow.consts, &flow.dynamic_consts).as_deref() != Some("BODY") {
                        return Query::default();
                    }
                    let id = id_key(id_expr, &flow.consts, &flow.dynamic_consts, &mut HashSet::new());
                    let creators = if id.as_ref().is_some_and(|id| flow.dynamic_producers.contains(id)) {
                        None
                    } else {
                        id.as_ref().and_then(|id| match flow.producers.get(id) {
                            Some(Producer::Union) => Some(BTreeSet::new()),
                            Some(Producer::Body) => Some(BTreeSet::from([id.clone()])),
                            Some(Producer::Opaque) | None => None,
                        })
                    };
                    Query { creators, sites: vec![CreatedSite { id, span: e.span }] }
                }
                "qUnion" => {
                    let Some(ExprKind::Array(parts)) = args.first().map(unparen).map(|e| &e.kind) else { return Query::default() };
                    let mut result = Query { creators: Some(BTreeSet::new()), sites: vec![] };
                    for part in parts {
                        let part = query(flow, part, resolving);
                        result.sites.extend(part.sites);
                        result.creators = match (result.creators, part.creators) {
                            (Some(mut left), Some(right)) => {
                                left.extend(right);
                                Some(left)
                            }
                            _ => None,
                        };
                    }
                    result
                }
                _ => Query::default(),
            }
        }
        _ => Query::default(),
    }
}

fn id_suggestion<'a>(id: &str, candidates: &'a BTreeSet<String>) -> Option<&'a str> {
    let mut distances = candidates.iter().map(|candidate| (crate::imports::edit_distance(id, candidate), candidate.as_str()));
    let best = distances.by_ref().map(|(distance, _)| distance).min()?;
    if best > 3 {
        return None;
    }
    let mut best_matches = candidates.iter().filter(move |candidate| crate::imports::edit_distance(id, candidate) == best);
    let first = best_matches.next()?;
    if best_matches.next().is_some() {
        return None;
    }
    Some(first.as_str())
}

fn field<'a>(entries: &'a [MapEntry], name: &str) -> Option<&'a Expr> {
    entries.iter().find(|entry| crate::scope::literal_key(&entry.key).as_deref() == Some(name)).map(|entry| &entry.value)
}

fn member_field(
    entries: Option<&[MapEntry]>,
    name: &str,
    consts: &HashMap<String, &Expr>,
    dynamic_consts: &HashSet<String>,
) -> Option<String> {
    entries.and_then(|entries| field(entries, name)).and_then(|e| member_name(e, consts, dynamic_consts))
}

fn member_name(expr: &Expr, consts: &HashMap<String, &Expr>, dynamic_consts: &HashSet<String>) -> Option<String> {
    let mut current = unparen(expr);
    let mut seen = HashSet::new();
    loop {
        match &current.kind {
            ExprKind::Member { name, .. } => return Some(name.name.clone()),
            ExprKind::Ident(name) if dynamic_consts.contains(name) || !seen.insert(name.clone()) => return None,
            ExprKind::Ident(name) => current = unparen(consts.get(name)?),
            _ => return None,
        }
    }
}

fn id_key(
    expr: &Expr,
    consts: &HashMap<String, &Expr>,
    dynamic_consts: &HashSet<String>,
    resolving: &mut HashSet<String>,
) -> Option<String> {
    match &unparen(expr).kind {
        ExprKind::Ident(name) if name == "id" => Some("id".into()),
        ExprKind::Ident(name) if dynamic_consts.contains(name) => None,
        ExprKind::Ident(name) => {
            if !resolving.insert(name.clone()) {
                return None;
            }
            let result = consts.get(name).and_then(|init| id_key(init, consts, dynamic_consts, resolving));
            resolving.remove(name);
            result
        }
        ExprKind::Str(text) => Some(format!("{text:?}")),
        ExprKind::Binary { op: BinaryOp::Add, lhs, rhs } => {
            Some(format!("({}+{})", id_key(lhs, consts, dynamic_consts, resolving)?, id_key(rhs, consts, dynamic_consts, resolving)?))
        }
        _ => None,
    }
}

fn unparen(expr: &Expr) -> &Expr {
    match &expr.kind {
        ExprKind::Paren(inner) => unparen(inner),
        _ => expr,
    }
}
