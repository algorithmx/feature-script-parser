//! Calls checked against the documented std signatures and local overloads:
//! arity, argument types, definition-map fields, and the static type
//! inference they rely on.

use super::{literal_key, PredCtx, Resolver};
use crate::model::{GKind, NsKind};
use crate::stdlib::{is_standard_type, StdField, StdSymbol};
use crate::units::{
    combine_add_sub, combine_div, combine_mul, scalar_add_compatible, scalar_const_dim, vector_const_dim, DimVec, ExprDim, ScalarDim,
    VectorDim,
};
use crate::Finding;
use fs_syntax::ast::*;
use fs_syntax::Span;
use std::collections::HashSet;

struct DefinitionContext<'a> {
    symbol: &'a StdSymbol,
    parameter: &'a str,
    graph_is_some: bool,
}

impl Resolver<'_, '_> {
    // ---------------- calls (schema-driven) ----------------

    /// `pipe`: the span of the whole pipe expression for `x->f(a)`, else None.
    pub(super) fn call(&mut self, span: Span, callee: &Expr, args: &[Expr], receiver: Option<&Expr>, pipe: Option<Span>) {
        // While the callee itself is resolved, an unknown name is worded as
        // Onshape 3132 words it ("Function f with 1 argument(s) not found",
        // checks 19, 24b) and reported at the callee's name, in a pipe call at
        // the start of the pipe expression (check 24b [F]). The arguments are
        // resolved without it (corpus: a name inside a piped lambda was
        // reported at the pipe).
        let saved = (self.callee_arity, self.callee_span);
        self.callee_arity = Some(args.len().saturating_add(usize::from(receiver.is_some())));
        self.callee_span = pipe.or_else(|| matches!(callee.kind, ExprKind::Ident(_) | ExprKind::Qualified { .. }).then_some(callee.span));
        let at = self.callee_span.unwrap_or(span);
        self.callee_depth = self.callee_depth.saturating_add(1);
        self.expr(callee, false);
        self.callee_depth = self.callee_depth.saturating_sub(1);
        (self.callee_arity, self.callee_span) = saved;
        for a in args {
            self.expr(a, false);
        }
        let (name, ns) = match &callee.kind {
            ExprKind::Ident(n) => (n.as_str(), None),
            ExprKind::Qualified { namespace, name } if self.model.namespaces.get(&namespace.name) == Some(&NsKind::Std) => {
                (name.name.as_str(), Some(namespace.name.as_str()))
            }
            // A namespaced import of another tab of the document that resolves: the
            // tab's own declarations are checked (check 46c [I]: "Function
            // T46::scratchFunction with 2 argument(s) not found").
            ExprKind::Qualified { namespace, name } if self.model.namespaces.get(&namespace.name) == Some(&NsKind::Local) => {
                (name.name.as_str(), Some(namespace.name.as_str()))
            }
            _ => return,
        };
        // A tab of the document is named with its namespace, the way Onshape names
        // it (check 46c [I]); the standard library's namespaces are not.
        let local_ns = ns.is_some_and(|ns| self.model.namespaces.get(ns) == Some(&NsKind::Local));
        let display = match (ns, local_ns) {
            (Some(ns), true) => format!("{ns}::{name}"),
            _ => name.to_string(),
        };
        let std_only = ns.is_some();
        if !std_only && self.local_visible(name) {
            return; // calling a lambda held in a variable: no static signature
        }
        let all_args: Vec<&Expr> = receiver.into_iter().chain(args.iter()).collect();
        let n = all_args.len();
        let local: Vec<Vec<Option<String>>> =
            if std_only { vec![] } else { self.model.local_overloads(name).iter().map(|g| g.params.clone()).collect() };
        let has_local = !local.is_empty();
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
            if !sigs.get(..n_documented).unwrap_or_default().iter().any(|(q, _)| *q == p) {
                sigs.push((p, None));
            }
        }
        let arity_ok: Vec<_> = sigs.iter().filter(|(p, _)| p.len() == n).collect();
        if arity_ok.is_empty() {
            // The std at the file's version may have had an overload of this
            // arity: the std copy the linter reads is a later one, and a file
            // written against the older std is not wrong (the std's history
            // says so: `createBendAttribute` took six arguments at 975 and
            // takes seven now).
            //
            // The history is the mirror's, not Onshape's: where the mirror has
            // no record of the name, the finding stands.
            if (!std.is_empty() || !source.is_empty())
                && self.model.file_version.is_some_and(|v| crate::history::arities_at(name, v).is_some_and(|arities| arities.contains(&n)))
            {
                return;
            }
            let mut arities: Vec<usize> = sigs.iter().map(|(p, _)| p.len()).collect();
            arities.sort();
            arities.dedup();
            let doc = match std.first() {
                Some(s) => format!(" (documented at {})", s.url()),
                None if source_only && !local_ns => format!(" (std-source: {src_module})"),
                None => String::new(),
            };
            // Onshape 3132: yellow "Function twoArgs with 1 argument(s) not found"
            // (onshape-cases 31 [A] [C]).
            // Marked where Onshape 3132 marks it: for `x->f(...)` at the start of the pipe
            // expression (check 11 [C]: 38:60).
            let f = Finding::new(
                "call-arity",
                at,
                format!(
                    "Function {display} with {n} argument(s) not found (overloads take {}){doc}",
                    arities.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(" or ")
                ),
            );
            // Not version-sensitive: Onshape still reports a removed std overload
            // at the file's old header, and the call throws (check 11b). Red
            // at module level, yellow inside bodies (check 24d).
            let f = f.with_severity(self.by_context("call-arity", self.eager));
            self.out.push(if source_only && !local_ns { f.std_source() } else { f });
            return;
        }
        // The bounds of a quantity parameter in a feature precondition are
        // analysed by the bounds pass with Onshape's messages, and a spec map
        // is accepted there without its tag (checks 16b [D], 16c [L]): outside
        // a precondition the untagged map fails at runtime, as before.
        if self.pred_ctx == Some(PredCtx::FeaturePrecondition) && ns.is_none() && args.len() == 2 {
            if let Some(kind) = crate::bounds::bound_kind_for_predicate(name) {
                if let Some(second) = args.get(1) {
                    if crate::bounds::is_spec_map(self.model, second, kind) {
                        return;
                    }
                }
            }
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
            let Some((params, sym)) = arity_ok.iter().min_by_key(|(p, _)| mismatches(p)).copied() else { return };
            let several = arity_ok.len() > 1;
            if let Some((i, (p, a))) =
                params.iter().zip(&inferred).enumerate().find(|(_, (p, a))| !self.compatible(a.as_deref(), p.as_deref()))
            {
                let doc = match sym {
                    Some(s) => format!(" (documented at {})", s.url()),
                    None if source_only && !local_ns => format!(" (std-source: {src_module})"),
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
                // With several overloads Onshape says "No matching function for
                // regenError(ErrorStringEnum (string), string)" (check 05 [A]).
                let head = if several {
                    format!("No matching function for {display}({call_types}); closest overload {display}({sig_types})")
                } else {
                    format!("Call {display}({call_types}) does not match {display}({sig_types})")
                };
                let at = all_args.get(i).map(|a| a.span).unwrap_or_default();
                let f = Finding::new(rule, at, format!("{head}: argument {} is `{got}`, expected `is {want}`{doc}", i.saturating_add(1)));
                self.out.push(if source_only && !local_ns { f.std_source() } else { f });
            }
            return;
        }
        // Definition-map fields: only when exactly one documented std overload matches.
        let std_matches: Vec<&StdSymbol> = satisfied.iter().filter_map(|(_, s)| *s).collect();
        if std_matches.len() == 1 && satisfied.len() == 1 {
            if let Some(sym) = std_matches.first() {
                self.definition_fields(sym, &all_args);
            }
        }
        if name == "vector" && !local_ns && !has_local && (ns.is_some() || self.model.std_has("vector")) {
            self.check_vector_call(span, &all_args);
        }
    }

    pub(super) fn definition_fields(&mut self, sym: &StdSymbol, args: &[&Expr]) {
        let (Some(params), Some(fields)) = (&sym.params, &sym.fields) else { return };
        let graph = self.model.graph.clone();
        let facts = graph.as_deref().and_then(|g| g.field_facts(&sym.name));
        for (i, p) in params.iter().enumerate() {
            let (Some(doc_fields), Some(arg)) = (fields.get(&p.name), args.get(i)) else { continue };
            let context = DefinitionContext { symbol: sym, parameter: &p.name, graph_is_some: graph.is_some() };
            self.definition_map(&context, arg, doc_fields, facts, &mut Vec::new());
        }
    }

    fn definition_map<'a>(
        &mut self,
        context: &DefinitionContext,
        arg: &'a Expr,
        doc_fields: &[StdField],
        facts: Option<&crate::stdgraph::FieldFacts>,
        ancestors: &mut Vec<&'a [MapEntry]>,
    ) {
        let DefinitionContext { symbol: sym, parameter, graph_is_some } = *context;
        let ExprKind::Map(entries) = &arg.kind else { return };
        let root = ancestors.is_empty();
        let mut present = HashSet::new();
        let mut all_literal = true;
        for en in entries {
            let Some(k) = literal_key(&en.key).filter(|k| !k.starts_with('#')) else {
                all_literal = false;
                continue;
            };
            present.insert(k.clone());
            if let Some(f) = doc_fields.iter().find(|f| f.name == k) {
                if let (Some(ft), Some(vt)) = (f.ty.as_deref().filter(|t| !t.is_empty()), self.infer(&en.value)) {
                    if !self.field_compatible(&vt, ft) {
                        self.report(
                            "definition-field-type",
                            en.value.span,
                            format!("field `{k}` of `{parameter}` is documented as `{ft}`, value is `{}` ({})", base(&vt), sym.url()),
                        );
                    }
                }
                if !f.fields.is_empty() {
                    ancestors.push(entries);
                    self.definition_map(context, &en.value, &f.fields, None, ancestors);
                    ancestors.pop();
                }
                continue;
            }
            if root && facts.is_some_and(|ff| ff.known.contains(&k)) {
                continue;
            }
            // The std at the file's version may have read this field: the std
            // copy the linter reads is a later one, and a file written against
            // the older std is not wrong.
            if root
                && self
                    .model
                    .file_version
                    .is_some_and(|v| crate::history::fields_at(&sym.name, v).is_some_and(|fields| fields.iter().any(|f| f == k.as_str())))
            {
                continue;
            }
            if let Some(path) = nested_field_path(doc_fields, &k).filter(|path| path.len() > 1) {
                self.out.push(Finding::new(
                    "unknown-definition-field",
                    en.key.span,
                    format!(
                        "`{k}` is misplaced in `{parameter}`: `{path}` documents it as a nested field for `{}` ({})",
                        sym.name,
                        sym.url(),
                        path = path.join(".")
                    ),
                ));
                continue;
            }
            // Did-you-mean against documented and std-source fields.
            let mut cands: Vec<&str> = doc_fields.iter().map(|f| f.name.as_str()).collect();
            if let Some(ff) = facts {
                cands.extend(ff.known.iter().map(|s| s.as_str()));
            }
            cands.sort_unstable();
            cands.dedup();
            let near = crate::imports::near_miss(&k, cands);
            let msg = match (near, facts) {
                (Some(c), _) => format!("`{k}` is not a field of `{parameter}` for `{}`; did you mean `{c}`? ({})", sym.name, sym.url()),
                (None, Some(ff)) => format!("`{k}` is neither a documented field of `{parameter}` for `{}` ({}) nor one the std source uses (std-source: {})", sym.name, sym.url(), ff.module),
                (None, None) if graph_is_some => format!("`{k}` is not a documented field of `{parameter}` for `{}` ({}; the docs list only some fields, and the std source hands the map to the runtime, so the field list cannot be confirmed)", sym.name, sym.url()),
                (None, None) => format!("`{k}` is not a documented field of `{parameter}` for `{}` ({}; the docs list only some fields of some functions: lint with --std to check the std source)", sym.name, sym.url()),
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
        if !all_literal {
            return;
        }
        for f in doc_fields.iter().filter(|f| f.requirement == "required") {
            if present.contains(&f.name) || (root && crate::facts::OnshapeFacts::get().field_not_required(&sym.name, &f.name, &present)) {
                continue;
            }
            // Documented as required; a warning only when the std source's
            // precondition requires it unconditionally, else info.
            match facts {
                Some(ff) if ff.required.contains(&f.name) => self.out.push(
                    Finding::new(
                        "missing-definition-field",
                        arg.span,
                        format!(
                            "`{}` requires field `{}` in `{parameter}` ({}; its precondition checks it, std-source: {})",
                            sym.name,
                            f.name,
                            sym.url(),
                            ff.module
                        ),
                    )
                    .std_source()
                    .with_severity(fs_syntax::Severity::Warning),
                ),
                Some(ff) if ff.optional.contains(&f.name) => {}
                _ => {
                    let why = if graph_is_some { "not confirmed by the std source" } else { "lint with --std to check the std source" };
                    self.report(
                        "missing-definition-field",
                        arg.span,
                        format!("`{}` requires field `{}` in `{parameter}` ({}; {why})", sym.name, f.name, sym.url()),
                    )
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
            let unknown_waiver = crate::facts::OnshapeFacts::get()
                .conditional_field_unknown(&sym.name, &f.name, |clause| condition_met(entries, ancestors, clause));
            let waived = crate::facts::OnshapeFacts::get()
                .conditional_field_not_required(&sym.name, &f.name, |clause| condition_met(entries, ancestors, clause));
            if !unknown_waiver && !waived && clauses.iter().all(|c| condition_met(entries, ancestors, c) == Some(Some(true))) {
                self.report(
                    "missing-conditional-definition-field",
                    arg.span,
                    format!(
                        "`{}` requires field `{}` in `{parameter}` here: documented as \"{}\" ({})",
                        sym.name,
                        f.name,
                        cond.text,
                        sym.url()
                    ),
                );
            }
        }
    }

    /// Field types in the doc tables are free text ("Query", "ValueWithUnits",
    /// "boolean", "array of Query", "Vector or Line"...). Only compare when
    /// the documented type is a single known type name.
    pub(super) fn field_compatible(&self, value_ty: &str, doc_ty: &str) -> bool {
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
    /// (<https://cad.onshape.com/FsDoc/type-tags.html>: one standard type plus at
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

    pub(super) fn infer_depth(&self, e: &Expr, depth: u32) -> Option<String> {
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
            K::Paren(i) => return self.infer_depth(i, depth.saturating_add(1)),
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
                if let Some(g) = self.model.effective_global(n) {
                    return match g.kind {
                        GKind::Const => {
                            g.decl_ty.as_deref().map(declared).or_else(|| g.init.and_then(|i| self.infer_depth(i, depth.saturating_add(1))))
                        }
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
                        let Some(Some(r)) = rets.into_iter().next() else { return None };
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

    pub(super) fn decl_ty_dim(ty: Option<&TypeRef>) -> Option<ExprDim> {
        match ty.map(|t| t.name.as_str()) {
            Some("number") => Some(ExprDim::Scalar(ScalarDim::BareNumber)),
            Some("ValueWithUnits") => Some(ExprDim::Scalar(ScalarDim::AnyQuantity)),
            _ => None,
        }
    }

    pub(super) fn infer_dim(&self, e: &Expr) -> Option<ExprDim> {
        self.infer_dim_depth(e, 0, &mut HashSet::new())
    }

    fn infer_dim_depth(&self, e: &Expr, depth: u32, globals: &mut HashSet<String>) -> Option<ExprDim> {
        if depth > 16 {
            return None;
        }
        use ExprKind as K;
        match &e.kind {
            K::Number(_) => Some(ExprDim::Scalar(ScalarDim::BareNumber)),
            K::Paren(i) => self.infer_dim_depth(i, depth.saturating_add(1), globals),
            K::Unary { op: UnaryOp::Neg, expr } => self.infer_dim_depth(expr, depth.saturating_add(1), globals),
            K::Binary { op, lhs, rhs } => {
                let l = self.infer_dim_depth(lhs, depth.saturating_add(1), globals)?;
                let r = self.infer_dim_depth(rhs, depth.saturating_add(1), globals)?;
                match op {
                    BinaryOp::Add | BinaryOp::Sub => combine_add_sub(l, r).ok().flatten(),
                    BinaryOp::Mul => combine_mul(l, r),
                    BinaryOp::Div => combine_div(l, r),
                    _ => None,
                }
            }
            K::As { expr, ty } => match ty.name.as_str() {
                "number" => Some(ExprDim::Scalar(ScalarDim::BareNumber)),
                "ValueWithUnits" => match self.infer_dim_depth(expr, depth.saturating_add(1), globals) {
                    Some(ExprDim::Scalar(ScalarDim::Quantity(d))) => Some(ExprDim::Scalar(ScalarDim::Quantity(d))),
                    _ => Some(ExprDim::Scalar(ScalarDim::AnyQuantity)),
                },
                "Vector" => {
                    let inner = crate::ast_util::strip_paren(expr);
                    if let K::Array(items) = &inner.kind {
                        let refs: Vec<&Expr> = items.iter().collect();
                        self.summarize_vector_items(&refs, depth.saturating_add(1), globals).map(ExprDim::Vector)
                    } else {
                        None
                    }
                }
                _ => None,
            },
            K::Ident(n) => {
                if let Some(l) = self.scopes.iter().rev().find_map(|s| s.vars.get(n)) {
                    return l.dim;
                }
                if let Some(g) = self.model.effective_global(n) {
                    if g.kind == GKind::Const {
                        if let Some(dt) = g.decl_ty.as_deref() {
                            if dt == "number" {
                                return Some(ExprDim::Scalar(ScalarDim::BareNumber));
                            }
                            if dt == "ValueWithUnits" {
                                return Some(ExprDim::Scalar(ScalarDim::AnyQuantity));
                            }
                        }
                        if globals.insert(n.clone()) {
                            let res = g.init.and_then(|i| self.infer_dim_depth(i, depth.saturating_add(1), globals));
                            globals.remove(n);
                            return res;
                        }
                    }
                    return None;
                }
                if self.model.std_has(n) {
                    if let Some(s) = scalar_const_dim(n) {
                        return Some(ExprDim::Scalar(s));
                    }
                    if let Some(v) = vector_const_dim(n) {
                        return Some(ExprDim::Vector(v));
                    }
                    return match self.model.std_const_type(n).as_deref() {
                        Some("number") => Some(ExprDim::Scalar(ScalarDim::BareNumber)),
                        Some("ValueWithUnits") => Some(ExprDim::Scalar(ScalarDim::AnyQuantity)),
                        _ => None,
                    };
                }
                None
            }
            K::Call { callee, args } => {
                let refs: Vec<&Expr> = args.iter().collect();
                self.infer_call_dim(callee, &refs, depth, globals)
            }
            K::Pipe { receiver, call } => {
                if let K::Call { callee, args } = &call.kind {
                    let mut refs = Vec::with_capacity(args.len().saturating_add(1));
                    refs.push(receiver.as_ref());
                    refs.extend(args.iter());
                    self.infer_call_dim(callee, &refs, depth, globals)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn infer_call_dim(&self, callee: &Expr, args: &[&Expr], depth: u32, globals: &mut HashSet<String>) -> Option<ExprDim> {
        let name = match &callee.kind {
            ExprKind::Ident(n) if !self.local_visible(n) && self.model.local_overloads(n).is_empty() && self.model.std_has(n) => n.as_str(),
            ExprKind::Qualified { namespace, name }
                if self.model.namespaces.get(&namespace.name) == Some(&NsKind::Std) && self.model.ns_has(&namespace.name, &name.name) =>
            {
                name.name.as_str()
            }
            _ => return None,
        };
        match name {
            "vector" => match args {
                [single] => {
                    let inner = crate::ast_util::strip_paren(single);
                    if let ExprKind::Array(items) = &inner.kind {
                        let refs: Vec<&Expr> = items.iter().collect();
                        self.summarize_vector_items(&refs, depth.saturating_add(1), globals).map(ExprDim::Vector)
                    } else {
                        None
                    }
                }
                [_, _] | [_, _, _] => self.summarize_vector_items(args, depth.saturating_add(1), globals).map(ExprDim::Vector),
                _ => None,
            },
            "zeroVector" | "normalize" => Some(ExprDim::Vector(VectorDim::Uniform(ScalarDim::BareNumber))),
            "angleBetween" => Some(ExprDim::Scalar(ScalarDim::Quantity(DimVec::ANGLE))),
            "norm" => match args.first().and_then(|a| self.infer_dim_depth(a, depth.saturating_add(1), globals)) {
                Some(ExprDim::Vector(VectorDim::Uniform(s))) => Some(ExprDim::Scalar(s)),
                _ => None,
            },
            _ => {
                let std = self.model.std_overloads(name);
                if std.is_empty() {
                    return None;
                }
                let rets: HashSet<_> = std.iter().map(|s| s.returns.as_deref()).collect();
                if rets.len() == 1 {
                    match rets.into_iter().next().flatten() {
                        Some("number") => Some(ExprDim::Scalar(ScalarDim::BareNumber)),
                        Some("ValueWithUnits") => Some(ExprDim::Scalar(ScalarDim::AnyQuantity)),
                        _ => None,
                    }
                } else {
                    None
                }
            }
        }
    }

    fn summarize_vector_items(&self, items: &[&Expr], depth: u32, globals: &mut HashSet<String>) -> Option<VectorDim> {
        if items.is_empty() {
            return None;
        }
        let mut combined: Option<ScalarDim> = None;
        let mut all_known = true;
        for item in items {
            match self.infer_dim_depth(item, depth, globals) {
                Some(ExprDim::Scalar(s)) => match combined {
                    None => combined = Some(s),
                    Some(prev) => match scalar_add_compatible(prev, s) {
                        Ok(next) => combined = Some(next),
                        Err(_) => return Some(VectorDim::Mixed),
                    },
                },
                _ => {
                    all_known = false;
                }
            }
        }
        if all_known {
            combined.map(VectorDim::Uniform)
        } else {
            None
        }
    }

    pub(super) fn check_vector_call(&mut self, span: Span, args: &[&Expr]) {
        match args {
            [single] => {
                let inner = crate::ast_util::strip_paren(single);
                if let ExprKind::Array(items) = &inner.kind {
                    let refs: Vec<&Expr> = items.iter().collect();
                    self.check_vector_items(span, &refs);
                }
            }
            [_, _] | [_, _, _] => self.check_vector_items(span, args),
            _ => {}
        }
    }

    pub(super) fn check_vector_items(&mut self, span: Span, items: &[&Expr]) {
        let mut seen: Option<ScalarDim> = None;
        for item in items {
            let Some(ExprDim::Scalar(s)) = self.infer_dim(item) else { continue };
            match seen {
                None => seen = Some(s),
                Some(prev) => match scalar_add_compatible(prev, s) {
                    Ok(next) => seen = Some(next),
                    Err(detail) => {
                        self.report("mixed-unit-vector", span, format!("mixed units in vector: {detail}"));
                        return;
                    }
                },
            }
        }
    }

    pub(super) fn check_binary_dim(&mut self, span: Span, op: BinaryOp, lhs: &Expr, rhs: &Expr) {
        if !matches!(op, BinaryOp::Add | BinaryOp::Sub) {
            return;
        }
        let (Some(l), Some(r)) = (self.infer_dim(lhs), self.infer_dim(rhs)) else {
            return;
        };
        if let Err(detail) = combine_add_sub(l, r) {
            self.report("unit-dimension-mismatch", span, detail);
        }
    }
}

fn nested_field_path(fields: &[StdField], name: &str) -> Option<Vec<String>> {
    for field in fields {
        if field.name == name {
            return Some(vec![field.name.clone()]);
        }
        if let Some(mut path) = nested_field_path(&field.fields, name) {
            path.insert(0, field.name.clone());
            return Some(path);
        }
    }
    None
}

fn clause_entry<'a>(entries: &'a [MapEntry], field: &str) -> Option<&'a MapEntry> {
    if let Some(exact) = entries.iter().find(|entry| literal_key(&entry.key).as_deref() == Some(field)) {
        return Some(exact);
    }
    let mut matches = entries.iter().filter(|entry| literal_key(&entry.key).is_some_and(|key| key.eq_ignore_ascii_case(field)));
    let first = matches.next()?;
    if matches.next().is_some() {
        None
    } else {
        Some(first)
    }
}

/// Evaluate a clause in the current map, then in each ancestor map. Absence
/// falls through; a present value (known or unknown) is the nearest answer.
fn condition_met(entries: &[MapEntry], ancestors: &[&[MapEntry]], c: &crate::stdlib::StdClause) -> Option<Option<bool>> {
    fn here(entries: &[MapEntry], c: &crate::stdlib::StdClause) -> Option<Option<bool>> {
        let en = clause_entry(entries, &c.field)?;
        let actual = match &en.value.kind {
            ExprKind::Bool(b) => b.to_string(),
            ExprKind::Member { object, name, .. } => {
                if matches!(&object.kind, ExprKind::Ident(object) if object.chars().next().is_some_and(char::is_uppercase)) {
                    name.name.clone()
                } else {
                    return Some(None);
                }
            }
            _ => return Some(None),
        };
        let hit = c.values.iter().any(|v| v.rsplit('.').next() == Some(actual.as_str()));
        Some(Some(hit != c.negated))
    }
    for current in std::iter::once(entries).chain(ancestors.iter().rev().copied()) {
        if let Some(result) = here(current, c) {
            return Some(result);
        }
    }
    None
}

/// Type from a declaration (`is T`, `returns T`): a standard type there only
/// bounds the value's standard type; the value may still carry a type tag
/// (type-tags.html). Marked with a leading `~`; see [`base`].
pub(super) fn declared(t: &str) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(src: &str) -> Vec<MapEntry> {
        let expr = fs_syntax::parse_expr(src).expect("map expression");
        match expr.kind {
            ExprKind::Map(entries) => entries,
            _ => panic!("not a map"),
        }
    }

    fn infer_references_clause() -> crate::stdlib::StdClause {
        crate::stdlib::StdClause { field: "inferReferences".into(), negated: false, values: vec!["true".into()] }
    }

    #[test]
    fn a_present_unknown_condition_does_not_fall_through_to_an_ancestor() {
        let clause = infer_references_clause();
        let root = entries(r#"{ "inferReferences" : true }"#);
        let unknown = entries(r#"{ "inferReferences" : INFER }"#);
        assert_eq!(condition_met(&unknown, &[&root], &clause), Some(None));

        let missing = entries("{}");
        assert_eq!(condition_met(&missing, &[&root], &clause), Some(Some(true)));
        let explicit_false = entries(r#"{ "inferReferences" : false }"#);
        assert_eq!(condition_met(&explicit_false, &[&root], &clause), Some(Some(false)));
    }
}
