//! Kernel-free pure-2D literal profile and loft section-table analysis.
//!
//! Covers statically checkable 2D geometric invariants on literal `vector(x, y)`
//! rings and section tables proven to feed closed `skLineSegment` / `opLoft`
//! consumers, without linking any 3D B-rep kernel (`StubKernel` stays geometry-free).

use crate::scope::literal_key;
use crate::{Budget, Finding};
use fs_syntax::ast::*;
use fs_syntax::visit::{self, Visitor};
use fs_syntax::Span;
use std::collections::{HashMap, HashSet};

const MAX_POLYGON_VERTICES: usize = 512;
const GEOM_EPS: f64 = 1e-9;

#[derive(Clone, Copy, Debug)]
struct Point2 {
    x: f64,
    y: f64,
}

#[derive(Clone, Debug)]
struct Section<'a> {
    pos: f64,
    points: Vec<Point2>,
    span: Span,
    _marker: std::marker::PhantomData<&'a ()>,
}

pub fn check(module: &Module, budget: &Budget, out: &mut Vec<Finding>) {
    let ground = ConsumerGrounding::build(module);

    // 1. Check top-level constants grounded in sketch/loft consumers.
    for item in &module.items {
        if budget.exhausted() {
            return;
        }
        if let ItemKind::Const(v) = &item.kind {
            if let Some(init) = &v.init {
                let is_loft = ground.loft_consts.contains(&v.name.name);
                let is_sketch = ground.sketch_consts.contains(&v.name.name);
                if is_loft || is_sketch {
                    check_literal_table_or_ring(init, &v.name.name, is_loft, out);
                }
            }
        }
    }

    // 2. Check local constants, inline closed skLineSegment chains, and pairwise loft-span loops.
    for (idx, body_fn) in ground.bodies.iter().enumerate() {
        if budget.exhausted() {
            return;
        }
        let reaches_loft = ground.reaches_loft.get(idx).copied().unwrap_or(false);
        let reaches_sketch = ground.reaches_sketch.get(idx).copied().unwrap_or(false);
        if reaches_loft || reaches_sketch {
            let mut local_checker = LocalBodyChecker { reaches_loft, reaches_sketch, out };
            local_checker.visit_block(body_fn.body);
        }
        check_inline_sk_line_segments(body_fn.body, out);
        check_pairwise_loft_loop(body_fn.body, out);
    }
}

struct BodyEntry<'a> {
    name: Option<String>,
    body: &'a Block,
}

struct ConsumerGrounding<'a> {
    bodies: Vec<BodyEntry<'a>>,
    reaches_sketch: Vec<bool>,
    reaches_loft: Vec<bool>,
    sketch_consts: HashSet<String>,
    loft_consts: HashSet<String>,
}

impl<'a> ConsumerGrounding<'a> {
    fn build(module: &'a Module) -> Self {
        let mut bodies: Vec<BodyEntry<'a>> = Vec::new();
        let mut seen_spans: HashSet<(u32, u32)> = HashSet::new();

        for (_, decl, sig, _) in crate::ast_util::features(module) {
            if seen_spans.insert((sig.body.span.start, sig.body.span.end)) {
                bodies.push(BodyEntry { name: Some(decl.name.name.clone()), body: &sig.body });
            }
        }
        for item in &module.items {
            match &item.kind {
                ItemKind::Function(f) if seen_spans.insert((f.sig.body.span.start, f.sig.body.span.end)) => {
                    bodies.push(BodyEntry { name: Some(f.name.name.clone()), body: &f.sig.body });
                }
                ItemKind::Operator(o) if seen_spans.insert((o.sig.body.span.start, o.sig.body.span.end)) => {
                    bodies.push(BodyEntry { name: None, body: &o.sig.body });
                }
                _ => {}
            }
        }

        let mut name_to_idx: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, b) in bodies.iter().enumerate() {
            if let Some(n) = &b.name {
                name_to_idx.entry(n.clone()).or_default().push(i);
            }
        }

        let n = bodies.len();
        let mut direct_sketch = vec![false; n];
        let mut direct_loft = vec![false; n];
        let mut callees: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut idents_per_body: Vec<HashSet<String>> = vec![HashSet::new(); n];

        for (i, b) in bodies.iter().enumerate() {
            let mut scan = BodyScan {
                name_to_idx: &name_to_idx,
                has_sketch_ring: false,
                has_loft: false,
                callees: Vec::new(),
                idents: HashSet::new(),
            };
            scan.visit_block(b.body);
            if let Some(slot) = direct_sketch.get_mut(i) {
                *slot = scan.has_sketch_ring;
            }
            if let Some(slot) = direct_loft.get_mut(i) {
                *slot = scan.has_loft;
            }
            if let Some(slot) = callees.get_mut(i) {
                *slot = scan.callees;
            }
            if let Some(slot) = idents_per_body.get_mut(i) {
                *slot = scan.idents;
            }
        }

        let mut reaches_sketch = direct_sketch;
        let mut reaches_loft = direct_loft;
        loop {
            let mut changed = false;
            for i in 0..n {
                let mut add_s = false;
                let mut add_l = false;
                if let Some(cs) = callees.get(i) {
                    for &c in cs {
                        if reaches_sketch.get(c).copied().unwrap_or(false) {
                            add_s = true;
                        }
                        if reaches_loft.get(c).copied().unwrap_or(false) {
                            add_l = true;
                        }
                    }
                }
                if add_s && !reaches_sketch.get(i).copied().unwrap_or(false) {
                    if let Some(slot) = reaches_sketch.get_mut(i) {
                        *slot = true;
                        changed = true;
                    }
                }
                if add_l && !reaches_loft.get(i).copied().unwrap_or(false) {
                    if let Some(slot) = reaches_loft.get_mut(i) {
                        *slot = true;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }

        let mut sketch_consts = HashSet::new();
        let mut loft_consts = HashSet::new();
        for i in 0..n {
            let rs = reaches_sketch.get(i).copied().unwrap_or(false);
            let rl = reaches_loft.get(i).copied().unwrap_or(false);
            if !rs && !rl {
                continue;
            }
            if let Some(ids) = idents_per_body.get(i) {
                for id in ids {
                    if rs {
                        sketch_consts.insert(id.clone());
                    }
                    if rl {
                        loft_consts.insert(id.clone());
                    }
                }
            }
        }

        Self { bodies, reaches_sketch, reaches_loft, sketch_consts, loft_consts }
    }
}

struct BodyScan<'a> {
    name_to_idx: &'a HashMap<String, Vec<usize>>,
    has_sketch_ring: bool,
    has_loft: bool,
    callees: Vec<usize>,
    idents: HashSet<String>,
}

impl<'a> Visitor<'a> for BodyScan<'_> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match &stmt.kind {
            StmtKind::For { body, .. } | StmtKind::ForIn { body, .. } | StmtKind::While { body, .. } => {
                if block_has_sk_line_segment_stmt(body) {
                    self.has_sketch_ring = true;
                }
                visit::walk_stmt(self, stmt);
            }
            _ => visit::walk_stmt(self, stmt),
        }
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        match &expr.kind {
            ExprKind::Ident(n) => {
                self.idents.insert(n.clone());
            }
            ExprKind::Call { callee, .. } => {
                if let ExprKind::Ident(n) = &unparen(callee).kind {
                    if n == "opLoft" {
                        self.has_loft = true;
                    }
                    if let Some(indices) = self.name_to_idx.get(n) {
                        self.callees.extend(indices.iter().copied());
                    }
                }
                visit::walk_expr(self, expr);
            }
            _ => visit::walk_expr(self, expr),
        }
    }
}

fn block_has_sk_line_segment_stmt(stmt: &Stmt) -> bool {
    struct Finder(bool);
    impl<'a> Visitor<'a> for Finder {
        fn visit_expr(&mut self, expr: &'a Expr) {
            if self.0 {
                return;
            }
            if let ExprKind::Call { callee, .. } = &expr.kind {
                if matches!(&unparen(callee).kind, ExprKind::Ident(n) if n == "skLineSegment") {
                    self.0 = true;
                    return;
                }
            }
            visit::walk_expr(self, expr);
        }
    }
    let mut f = Finder(false);
    f.visit_stmt(stmt);
    f.0
}

struct LocalBodyChecker<'o> {
    reaches_loft: bool,
    reaches_sketch: bool,
    out: &'o mut Vec<Finding>,
}

impl<'a> Visitor<'a> for LocalBodyChecker<'_> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        if let StmtKind::Const(v) = &stmt.kind {
            if let Some(init) = &v.init {
                if self.reaches_loft || self.reaches_sketch {
                    check_literal_table_or_ring(init, &v.name.name, self.reaches_loft, self.out);
                }
            }
        }
        visit::walk_stmt(self, stmt);
    }
}

fn check_literal_table_or_ring(expr: &Expr, name: &str, is_loft: bool, out: &mut Vec<Finding>) {
    let e = unparen(expr);
    let ExprKind::Array(items) = &e.kind else { return };
    if items.is_empty() {
        return;
    }

    // Try 2D point ring first.
    if items.len() >= 4 && items.len() <= MAX_POLYGON_VERTICES {
        let mut pts = Vec::with_capacity(items.len());
        let mut all_pts = true;
        for item in items {
            if let Some(pt) = extract_point2(item) {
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

    // Try section table: array of map literals, each with a numeric station key and a 2D point array key.
    if let Some(sections) = extract_section_table(items) {
        check_section_table(&sections, name, is_loft, out);
    }
}

fn extract_section_table<'a>(items: &'a [Expr]) -> Option<Vec<Section<'a>>> {
    if items.len() < 2 {
        return None;
    }
    let first_entries = match &unparen(items.first()?).kind {
        ExprKind::Map(entries) => entries,
        _ => return None,
    };
    let mut num_keys = Vec::new();
    let mut pts_keys = Vec::new();
    for en in first_entries {
        let Some(k) = literal_key(&en.key) else { continue };
        if eval_literal_number(&en.value).is_some() {
            num_keys.push(k);
        } else if extract_point2_array(&en.value).is_some() {
            pts_keys.push(k);
        }
    }
    let pos_key = num_keys.first()?.clone();
    let pts_key = pts_keys.first()?.clone();

    let mut sections = Vec::with_capacity(items.len());
    for item in items {
        let u = unparen(item);
        let ExprKind::Map(entries) = &u.kind else { return None };
        let pos_expr = entries.iter().find(|en| literal_key(&en.key).as_deref() == Some(pos_key.as_str()))?;
        let pts_expr = entries.iter().find(|en| literal_key(&en.key).as_deref() == Some(pts_key.as_str()))?;
        let pos = eval_literal_number(&pos_expr.value)?;
        let points = extract_point2_array(&pts_expr.value)?;
        if points.len() > MAX_POLYGON_VERTICES {
            return None;
        }
        sections.push(Section { pos, points, span: u.span, _marker: std::marker::PhantomData });
    }
    Some(sections)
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
        } else if delta.abs() < 0.1 {
            out.push(Finding::new(
                "loft-section-tight-spacing",
                curr.span,
                format!("section at position {} in `{name}` is only {:.4} mm from previous station {}", curr.pos, delta.abs(), prev.pos),
            ));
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

fn check_inline_sk_line_segments(body: &Block, out: &mut Vec<Finding>) {
    struct InlineScan<'o> {
        out: &'o mut Vec<Finding>,
    }
    impl<'a> Visitor<'a> for InlineScan<'_> {
        fn visit_block(&mut self, block: &'a Block) {
            let mut segs: Vec<(Point2, Point2, Span)> = Vec::new();
            for stmt in &block.stmts {
                if let StmtKind::Expr(expr) = &stmt.kind {
                    if let Some((start, end)) = extract_sk_line_segment(expr) {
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
    let mut scan = InlineScan { out };
    scan.visit_block(body);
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

fn extract_sk_line_segment(expr: &Expr) -> Option<(Point2, Point2)> {
    let ExprKind::Call { callee, args } = &unparen(expr).kind else { return None };
    if !matches!(&unparen(callee).kind, ExprKind::Ident(n) if n == "skLineSegment") {
        return None;
    }
    let def = args.get(2)?;
    let ExprKind::Map(entries) = &unparen(def).kind else { return None };
    let start_e = entries.iter().find(|en| literal_key(&en.key).as_deref() == Some("start"))?;
    let end_e = entries.iter().find(|en| literal_key(&en.key).as_deref() == Some("end"))?;
    Some((extract_point2(&start_e.value)?, extract_point2(&end_e.value)?))
}

fn check_pairwise_loft_loop(body: &Block, out: &mut Vec<Finding>) {
    struct LoopFinder {
        loop_lofts: Vec<(Span, Option<String>)>,
        has_union: bool,
    }
    impl<'a> Visitor<'a> for LoopFinder {
        fn visit_stmt(&mut self, stmt: &'a Stmt) {
            match &stmt.kind {
                StmtKind::For { body, .. } | StmtKind::ForIn { body, .. } | StmtKind::While { body, .. } => {
                    let mut inner = InnerLoftScan { two_profile_lofts: Vec::new(), appended_var: None };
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
            if let ExprKind::Call { callee, args } = &expr.kind {
                if let ExprKind::Ident(n) = &unparen(callee).kind {
                    if n == "opBoolean" {
                        if let Some(ExprKind::Map(entries)) = args.get(2).map(|e| &unparen(e).kind) {
                            let is_union = entries.iter().any(|en| {
                                literal_key(&en.key).as_deref() == Some("operationType")
                                    && matches!(
                                        &unparen(&en.value).kind,
                                        ExprKind::Member { object, name, safe: false }
                                            if matches!(&unparen(object).kind, ExprKind::Ident(o) if o == "BooleanOperationType")
                                                && name.name == "UNION"
                                    )
                            });
                            if is_union {
                                self.has_union = true;
                            }
                        }
                    } else if n.ends_with("unionBodies") {
                        self.has_union = true;
                    }
                }
            }
            visit::walk_expr(self, expr);
        }
    }
    struct InnerLoftScan {
        two_profile_lofts: Vec<Span>,
        appended_var: Option<String>,
    }
    impl<'a> Visitor<'a> for InnerLoftScan {
        fn visit_expr(&mut self, expr: &'a Expr) {
            match &expr.kind {
                ExprKind::Call { callee, args } => {
                    if matches!(&unparen(callee).kind, ExprKind::Ident(n) if n == "opLoft") {
                        if let Some(ExprKind::Map(entries)) = args.get(2).map(|e| &unparen(e).kind) {
                            let two_profiles = entries.iter().any(|en| {
                                literal_key(&en.key).as_deref() == Some("profileSubqueries")
                                    && matches!(&unparen(&en.value).kind, ExprKind::Array(items) if items.len() == 2)
                            });
                            if two_profiles {
                                self.two_profile_lofts.push(expr.span);
                            }
                        }
                    }
                }
                ExprKind::Assign { op: AssignOp::Assign, target, value } => {
                    if let ExprKind::Ident(tname) = &unparen(target).kind {
                        if let ExprKind::Call { callee, args } = &unparen(value).kind {
                            if matches!(&unparen(callee).kind, ExprKind::Ident(n) if n == "append")
                                && args.first().is_some_and(|a| matches!(&unparen(a).kind, ExprKind::Ident(an) if an == tname))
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
    let mut finder = LoopFinder { loop_lofts: Vec::new(), has_union: false };
    finder.visit_block(body);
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

fn extract_point2_array(expr: &Expr) -> Option<Vec<Point2>> {
    let ExprKind::Array(items) = &unparen(expr).kind else { return None };
    if items.len() < 3 {
        return None;
    }
    let mut pts = Vec::with_capacity(items.len());
    for item in items {
        pts.push(extract_point2(item)?);
    }
    Some(pts)
}

fn extract_point2(expr: &Expr) -> Option<Point2> {
    let e = unparen(expr);
    match &e.kind {
        ExprKind::Binary { op: BinaryOp::Mul, lhs, rhs } => {
            if let Some(scale) = eval_length_scale(rhs) {
                let p = extract_point2(lhs)?;
                return Some(Point2 { x: p.x * scale, y: p.y * scale });
            }
            if let Some(scale) = eval_length_scale(lhs) {
                let p = extract_point2(rhs)?;
                return Some(Point2 { x: p.x * scale, y: p.y * scale });
            }
            None
        }
        ExprKind::As { expr: inner, ty } if ty.name == "Vector" => {
            let ExprKind::Array(items) = &unparen(inner).kind else { return None };
            if items.len() == 2 {
                let x = eval_length_or_number(items.first()?)?;
                let y = eval_length_or_number(items.get(1)?)?;
                Some(Point2 { x, y })
            } else {
                None
            }
        }
        ExprKind::Call { callee, args } if matches!(&unparen(callee).kind, ExprKind::Ident(n) if n == "vector") => match args.as_slice() {
            [a, b] => Some(Point2 { x: eval_length_or_number(a)?, y: eval_length_or_number(b)? }),
            [single] => {
                let ExprKind::Array(items) = &unparen(single).kind else { return None };
                if items.len() == 2 {
                    Some(Point2 { x: eval_length_or_number(items.first()?)?, y: eval_length_or_number(items.get(1)?)? })
                } else {
                    None
                }
            }
            _ => None,
        },
        _ => None,
    }
}

fn eval_length_scale(expr: &Expr) -> Option<f64> {
    match &unparen(expr).kind {
        ExprKind::Ident(n) => length_unit_mm(n),
        _ => eval_literal_number(expr),
    }
}

fn length_unit_mm(name: &str) -> Option<f64> {
    Some(match name {
        "millimeter" => 1.0,
        "centimeter" => 10.0,
        "meter" => 1000.0,
        "inch" => 25.4,
        "foot" => 304.8,
        "yard" => 914.4,
        _ => return None,
    })
}

fn eval_length_or_number(expr: &Expr) -> Option<f64> {
    if let Some(n) = eval_literal_number(expr) {
        return Some(n);
    }
    if let ExprKind::Binary { op: BinaryOp::Mul, lhs, rhs } = &unparen(expr).kind {
        if let (Some(n), Some(u)) = (eval_literal_number(lhs), eval_length_scale(rhs)) {
            return Some(n * u);
        }
        if let (Some(u), Some(n)) = (eval_length_scale(lhs), eval_literal_number(rhs)) {
            return Some(u * n);
        }
    }
    None
}

fn eval_literal_number(expr: &Expr) -> Option<f64> {
    let v = match &unparen(expr).kind {
        ExprKind::Number(n) => *n,
        ExprKind::Unary { op: UnaryOp::Neg, expr: inner } => -eval_literal_number(inner)?,
        ExprKind::Binary { op, lhs, rhs } => {
            let l = eval_literal_number(lhs)?;
            let r = eval_literal_number(rhs)?;
            match op {
                BinaryOp::Add => l + r,
                BinaryOp::Sub => l - r,
                BinaryOp::Mul => l * r,
                BinaryOp::Div => {
                    if r.abs() <= GEOM_EPS {
                        return None;
                    }
                    l / r
                }
                _ => return None,
            }
        }
        _ => return None,
    };
    v.is_finite().then_some(v)
}

fn unparen(expr: &Expr) -> &Expr {
    match &expr.kind {
        ExprKind::Paren(inner) => unparen(inner),
        _ => expr,
    }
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
