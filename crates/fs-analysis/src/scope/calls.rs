//! Calls checked against the documented std signatures and local overloads:
//! arity, argument types, definition-map fields, and the static type
//! inference they rely on.

use super::dims::DimSummary;
use super::{literal_key, PredCtx, Resolver};
use crate::facts_ir::{ParamFact, Unit};
use crate::model::{GKind, NsKind};
use crate::stdlib::{is_standard_type, StdField, StdSymbol};
use crate::units::{
    combine_add_sub, combine_div, combine_mul, reads, result_dim, scalar_add_compatible, scalar_const_dim, std_result_dim,
    vector_const_dim, vector_of, ExprDim, ResultDim, ScalarDim, VectorDim,
};
use crate::Finding;
use fs_syntax::ast::*;
use fs_syntax::Span;
use std::collections::{BTreeSet, HashSet};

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
        // is accepted there without its tag (checks 16b [D], 16c [L]; through
        // a pipe, whose receiver is the parameter, check 56b): outside a
        // precondition the untagged map fails at runtime, as before.
        if self.pred_ctx == Some(PredCtx::FeaturePrecondition) && ns.is_none() && all_args.len() == 2 {
            if let Some(kind) = crate::bounds::bound_kind_for_predicate(name) {
                if let Some(second) = all_args.get(1) {
                    if crate::bounds::is_spec_map(self.model, second, kind) {
                        return;
                    }
                }
            }
        }
        // What a function of the module requires of its arguments: the sums of its body.
        // The types it reads the arguments to have are the constraints' too: each is read once.
        let types = if ns.is_none() { self.callee_requirements(name, &all_args) } else { None };
        let types = types.unwrap_or_else(|| all_args.iter().map(|a| self.infer_type(a)).collect());
        // Argument type constraints.
        let inferred: Vec<Option<String>> = types.iter().map(|t| t.tag.clone()).collect();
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
                let value = self.infer_type(&en.value);
                if let (Some(ft), Some(vt)) = (f.ty.as_deref().filter(|t| !t.is_empty()), value.tag.as_deref()) {
                    // The rule is about literal values. A type the walk computes (an arithmetic result,
                    // a call's return type) is left alone: the documentation's field types do not hold
                    // for those (`opRevolve` takes `angleForward` as the bare `2 * PI`, the Standard
                    // Library itself passes it so, where its field is documented `ValueWithUnits`).
                    if !value.computed && !self.field_compatible(vt, ft) {
                        self.report(
                            "definition-field-type",
                            en.value.span,
                            format!("field `{k}` of `{parameter}` is documented as `{ft}`, value is `{}` ({})", base(vt), sym.url()),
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
        // A value with units is no `number` (`units.fs` overloads `operator*` and `operator<`
        // for each apart), nor any other standard type but `map`, which it carries as a type
        // tag: "`(x as ValueWithUnits) is map == true`" (type-tags.html).
        if a == "ValueWithUnits" && is_standard_type(p) && p != "map" {
            return false;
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

    // ---------------- static type: what an expression's value is ----------------

    /// The static type of an expression's value: the type an `is` test can
    /// tell ([`StaticType::tag`]) and its physical dimension
    /// ([`StaticType::dim`]), from one walk.
    pub fn infer_type(&self, e: &Expr) -> StaticType {
        self.infer_at(e, 0, &mut Vec::new())
    }

    /// The type an `is` test can tell: a standard type or a tag.
    pub fn infer(&self, e: &Expr) -> Option<String> {
        self.infer_type(e).tag
    }

    /// The feature parameter `definition.<p>` names, and what the feature's
    /// precondition established about it. A local of a nested body with the
    /// same name as the definition (`definition`) is another variable.
    pub(super) fn parameter<'e>(&'e self, e: &'e Expr) -> Option<(&'e str, &'e ParamFact)> {
        let ExprKind::Member { object, name, safe: false } = &e.kind else { return None };
        let ExprKind::Ident(root) = &object.kind else { return None };
        // It is the feature's definition only where it resolves to the parameter the feature's function receives it in.
        let (facts, scope) = self.def_facts?;
        if facts.root() != root || self.scopes.iter().rposition(|s| s.vars.contains_key(root.as_str())) != Some(scope) {
            return None;
        }
        Some((name.name.as_str(), facts.param(&name.name)?))
    }

    fn infer_at(&self, e: &Expr, depth: u32, reading: &mut Vec<String>) -> StaticType {
        use ExprKind as K;
        if depth > MAX_INFER_DEPTH {
            return StaticType::default();
        }
        let inner = depth.saturating_add(1);
        match &e.kind {
            K::Number(_) => StaticType::of_dim(ExprDim::Scalar(ScalarDim::BareNumber)),
            K::Str(_) => StaticType::tagged("string"),
            K::Bool(_) => StaticType::tagged("boolean"),
            K::Undefined => StaticType::tagged("undefined"),
            K::Array(_) => StaticType::tagged("array"),
            K::Map(_) => StaticType::tagged("map"),
            K::Function(_) | K::Lambda { .. } => StaticType::tagged("function"),
            K::New(_) => StaticType::tagged("box"),
            K::Is { .. } => StaticType::tagged("boolean"),
            K::Unary { op: UnaryOp::Not, .. } => StaticType::tagged("boolean"),
            K::Unary { op: UnaryOp::Neg, expr } => self.infer_at(expr, inner, reading).negated().computed(),
            K::Binary { op, lhs, rhs } => match op {
                BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge | BinaryOp::And | BinaryOp::Or => {
                    StaticType::tagged("boolean")
                }
                BinaryOp::Concat => StaticType::tagged("string"),
                BinaryOp::Add | BinaryOp::Sub => {
                    self.plus(&self.infer_at(lhs, inner, reading), &self.infer_at(rhs, inner, reading)).unwrap_or_default().computed()
                }
                BinaryOp::Mul => self.times(&self.infer_at(lhs, inner, reading), &self.infer_at(rhs, inner, reading)).computed(),
                BinaryOp::Div => self.over(&self.infer_at(lhs, inner, reading), &self.infer_at(rhs, inner, reading)).computed(),
                _ => StaticType::default(),
            },
            K::As { expr, ty } => {
                let value = self.infer_at(expr, inner, reading);
                // `number` casts away what it was; a cast to `Vector` makes an array literal one.
                let dim = match ty.name.as_str() {
                    "number" => Some(ExprDim::Scalar(ScalarDim::BareNumber)),
                    "ValueWithUnits" => match value.dim {
                        Some(dim @ ExprDim::Scalar(ScalarDim::Quantity(_))) => Some(dim),
                        _ => Some(ExprDim::Scalar(ScalarDim::AnyQuantity)),
                    },
                    "Vector" => match &crate::ast_util::strip_paren(expr).kind {
                        K::Array(items) => vector_of(items.iter().map(|item| self.infer_at(item, inner, reading).dim)).map(ExprDim::Vector),
                        _ => None,
                    },
                    _ => None,
                };
                StaticType { sym: value.sym, ..StaticType::tagged(ty.name.as_str()).with_dim(dim) }
            }
            K::Paren(inner_expr) => self.infer_at(inner_expr, inner, reading),
            K::Member { object, name, .. } => {
                // `definition.<p>` of the feature whose function is being read.
                if let Some((_, fact)) = self.parameter(e) {
                    return StaticType::fact(fact).computed();
                }
                if let K::Ident(object_name) = &object.kind {
                    if !self.local_visible(object_name) {
                        if let Some(members) = self.model.enum_members(object_name) {
                            if members.contains(&name.name) {
                                return StaticType::tagged(object_name);
                            }
                        }
                    }
                }
                StaticType::default()
            }
            K::Index { object, .. } => {
                if let Some(element) = self.parameter(object).and_then(|(_, fact)| fact.elem.as_deref()) {
                    return StaticType::fact(element).computed();
                }
                match self.infer_at(object, inner, reading).dim {
                    Some(ExprDim::Vector(VectorDim::Uniform(s))) => StaticType::of_dim(ExprDim::Scalar(s)).computed(),
                    _ => StaticType::default(),
                }
            }
            K::Ident(n) => {
                if let Some(at) = self.scopes.iter().rposition(|s| s.vars.contains_key(n)) {
                    if let Some(l) = self.scopes.get(at).and_then(|s| s.vars.get(n)) {
                        return l.value_type(at < self.function_base(), n, self.assigned);
                    }
                }
                if let Some(g) = self.model.effective_global(n) {
                    let (tag, dim) = match g.kind {
                        GKind::Const => {
                            // The initializer is read where it was written; a reference cycle gives nothing.
                            let init = if reading.iter().any(|r| r == n) {
                                StaticType::default()
                            } else {
                                reading.push(n.clone());
                                let value = g.init.map(|i| self.infer_at(i, inner, reading)).unwrap_or_default();
                                reading.pop();
                                value
                            };
                            (g.decl_ty.as_deref().map(declared).or(init.tag), g.decl_ty.as_deref().and_then(ty_dim).or(init.dim))
                        }
                        GKind::Function | GKind::Predicate => (Some("function".into()), None),
                        GKind::Enum => (Some("map".into()), None),
                        _ => (None, None),
                    };
                    return StaticType { tag, dim, ..StaticType::default() };
                }
                StaticType::named(self.model.std_const_type(n)).with_dim(self.std_const_dim(n))
            }
            K::Qualified { namespace, name } => match self.model.namespaces.get(&namespace.name) {
                Some(NsKind::Std) if self.model.ns_has(&namespace.name, &name.name) => {
                    StaticType::named(self.model.std_const_type(&name.name)).with_dim(self.std_const_dim(&name.name)).computed()
                }
                _ => StaticType::default(),
            },
            K::Ternary { then, else_, .. } => {
                // Either branch may be the one evaluated: what the sums in them need is no requirement.
                let must = self.must();
                self.set_must(false);
                let joined = self.infer_at(then, inner, reading).join(self.infer_at(else_, inner, reading)).computed();
                self.set_must(must);
                joined
            }
            K::Call { callee, args } => self.call_type(callee, args.iter().collect::<Vec<_>>().as_slice(), depth, reading),
            K::Pipe { receiver, call } => match &call.kind {
                K::Call { callee, args } => {
                    let mut all: Vec<&Expr> = Vec::with_capacity(args.len().saturating_add(1));
                    all.push(receiver.as_ref());
                    all.extend(args.iter());
                    self.call_type(callee, &all, depth, reading)
                }
                _ => StaticType::default(),
            },
            _ => StaticType::default(),
        }
    }

    /// The dimension of a Standard Library constant (`millimeter`, `WORLD_ORIGIN`).
    fn std_const_dim(&self, name: &str) -> Option<ExprDim> {
        if !self.model.std_has(name) {
            return None;
        }
        if let Some(s) = scalar_const_dim(name) {
            return Some(ExprDim::Scalar(s));
        }
        if let Some(v) = vector_const_dim(name) {
            return Some(ExprDim::Vector(v));
        }
        match self.model.std_const_type(name).as_deref() {
            Some("number") => Some(ExprDim::Scalar(ScalarDim::BareNumber)),
            Some("ValueWithUnits") => Some(ExprDim::Scalar(ScalarDim::AnyQuantity)),
            _ => None,
        }
    }

    /// The type a call gives its value.
    fn call_type(&self, callee: &Expr, args: &[&Expr], depth: u32, reading: &mut Vec<String>) -> StaticType {
        use ExprKind as K;
        let name = match &callee.kind {
            K::Ident(n) => {
                if self.local_visible(n) {
                    return StaticType::default();
                }
                let units = self.graph.units_named(n);
                if self.overloads(units, args).is_some() {
                    return self.local_call_type(n, units, args, depth, reading);
                }
                if !self.model.local_overloads(n).is_empty() {
                    return StaticType::default();
                }
                n.as_str()
            }
            K::Qualified { namespace, name } => match self.model.namespaces.get(&namespace.name) {
                Some(NsKind::Std) if self.model.ns_has(&namespace.name, &name.name) => name.name.as_str(),
                _ => return StaticType::default(),
            },
            _ => return StaticType::default(),
        };
        // Every documented overload declares the same return type, and it is a single type name.
        let rets: HashSet<Option<&str>> = self.model.std_overloads(name).iter().map(|s| s.returns.as_deref()).collect();
        let single = |r: &str| r.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        let tag = (rets.len() == 1).then(|| rets.iter().next().copied().flatten().filter(|r| single(r)).map(declared)).flatten();
        let dim = self.model.std_has(name).then(|| self.std_call_dim(name, &rets, args, depth, reading)).flatten();
        if tag.is_some() {
            StaticType { tag, dim, ..StaticType::default() }
        } else {
            StaticType { dim, ..StaticType::a_computed_one() }
        }
    }

    /// The dimension a Standard Library function returns: what its definition
    /// makes of its arguments ([`std_result_dim`]), else what every documented
    /// overload declares.
    fn std_call_dim(
        &self,
        name: &str,
        rets: &HashSet<Option<&str>>,
        args: &[&Expr],
        depth: u32,
        reading: &mut Vec<String>,
    ) -> Option<ExprDim> {
        use ExprKind as K;
        let Some(rule) = std_result_dim(name) else {
            return match rets.iter().next().copied().filter(|_| rets.len() == 1).flatten() {
                Some("number") => Some(ExprDim::Scalar(ScalarDim::BareNumber)),
                Some("ValueWithUnits") => Some(ExprDim::Scalar(ScalarDim::AnyQuantity)),
                _ => None,
            };
        };
        let inner = depth.saturating_add(1);
        if rule == ResultDim::VectorOfArguments {
            // `vector([x, y])` is a vector of the array literal's elements.
            let items: Vec<&Expr> = match args {
                [single] => match &crate::ast_util::strip_paren(single).kind {
                    K::Array(items) => items.iter().collect(),
                    _ => return None,
                },
                _ => args.to_vec(),
            };
            if items.len() != 2 && items.len() != 3 {
                return None;
            }
            return vector_of(items.iter().map(|item| self.infer_at(item, inner, reading).dim)).map(ExprDim::Vector);
        }
        let (first, second) = reads(rule);
        let mut element = |i: usize| -> Option<ScalarDim> {
            args.get(i).and_then(|a| match self.infer_at(a, inner, reading).dim {
                Some(ExprDim::Vector(VectorDim::Uniform(s))) => Some(s),
                _ => None,
            })
        };
        result_dim(rule, if first { element(0) } else { None }, if second { element(1) } else { None })
    }

    /// The type a call of a function of the module gives its value: what every
    /// overload declares, else what they all return ([`DimSummary`]).
    fn local_call_type(&self, name: &str, units: &[usize], args: &[&Expr], depth: u32, reading: &mut Vec<String>) -> StaticType {
        let overloads = self.overloads(units, args).unwrap_or_default();
        // The module may add overloads to a function of the Standard Library (`inverse`): the
        // type is the one they all declare, and what they return is not read from the module's alone.
        let std = self.model.std_overloads(name);
        let also_std = std.iter().any(|s| s.params.as_ref().is_some_and(|p| p.len() == args.len()));
        let returns = agreed(
            overloads
                .iter()
                .map(|(_, unit)| unit.returns.map(|t| t.name.as_str()))
                .chain(std.iter().filter(|s| s.params.as_ref().is_some_and(|p| p.len() == args.len())).map(|s| s.returns.as_deref())),
        )
        .flatten();
        let ret =
            if also_std { None } else { agreed(overloads.iter().filter_map(|(u, _)| self.dims.of(*u)).map(|s| (s.ret, s.ret_param))) };
        let inner = depth.saturating_add(1);
        let dim = match ret {
            Some((Some(dim), _)) => Some(dim),
            // It returns the value of one of its parameters: at the call that is the argument's.
            Some((_, Some(k))) => args.get(k).and_then(|a| self.infer_at(a, inner, reading).dim),
            _ => None,
        };
        StaticType { tag: returns.map(declared), dim: dim.or_else(|| returns.and_then(ty_dim)), ..StaticType::a_computed_one() }
    }

    /// The units a name calls whose parameter count fits a call, with their indices.
    fn overloads<'u>(&self, units: &'u [usize], args: &[&Expr]) -> Option<Vec<(usize, &'u Unit<'_>)>> {
        let overloads: Vec<(usize, &Unit)> = units
            .iter()
            .copied()
            .filter_map(|u| self.graph.units().get(u).filter(|unit| unit.params.len() == args.len()).map(|unit| (u, unit)))
            .collect();
        (!overloads.is_empty()).then_some(overloads)
    }

    /// What the functions a name calls require of their arguments (the sums of
    /// their bodies), at a call of that name; the types the arguments were read
    /// to have, where the module has functions of that name (`None` otherwise).
    fn callee_requirements(&mut self, name: &str, args: &[&Expr]) -> Option<Vec<StaticType>> {
        let overloads = self.overloads(self.graph.units_named(name), args)?;
        let types: Vec<StaticType> = args.iter().map(|a| self.infer_type(a)).collect();
        if self.summary.is_some() {
            // The findings of a function being summarized are not kept. A requirement on an
            // argument that is a parameter's value becomes one on that parameter.
            // Which overload runs is not known while its caller is read: what the caller
            // requires is what every overload of that arity requires, and nothing where one
            // of them has no summary.
            let summaries: Option<Vec<&DimSummary>> = overloads.iter().map(|(unit, _)| self.dims.of(*unit)).collect();
            let Some(summaries) = summaries else { return Some(types) };
            let Some(first) = summaries.first() else { return Some(types) };
            for (k, dims) in first.required.iter().enumerate() {
                let Some(t) = types.get(k).filter(|t| t.dim.is_none()) else { continue };
                for dim in dims {
                    if summaries.iter().all(|s| s.required.get(k).is_some_and(|other| other.contains(dim))) {
                        self.require(&t.sym, *dim);
                    }
                }
            }
            for &(i, j) in &first.together {
                if !summaries.iter().all(|s| s.together.contains(&(i, j))) {
                    continue;
                }
                if let (Some(a), Some(b)) = (types.get(i), types.get(j)) {
                    // Two known dimensions that do not add up are this body's own finding, made where the module is walked.
                    self.plus(a, b).ok();
                }
            }
            return Some(types);
        }
        let failures: Vec<Finding> = overloads
            .iter()
            .filter_map(|(unit, declaration)| self.dims.of(*unit).and_then(|s| self.violated(s, declaration, name, args, &types)))
            .collect();
        // One of the overloads is the one called (or the call matches none and fails anyway):
        // reported only when each of them fails, and once.
        if failures.len() == overloads.len() {
            self.out.extend(failures.into_iter().take(1));
        }
        Some(types)
    }

    /// The type of `lhs + rhs` (or of their difference). Where both dimensions
    /// are known, so is the result's (`units.fs`, `vector.fs`); where one side
    /// is the value of a parameter of the function being read, the other side
    /// says what that parameter must be ([`Self::require`]). `Err` says why the
    /// two cannot be added.
    pub(super) fn plus(&self, lhs: &StaticType, rhs: &StaticType) -> Result<StaticType, String> {
        // No declared operator takes a `Vector` and a scalar, whatever either's dimension is.
        if let Some(detail) = self.vector_with_scalar(lhs, rhs) {
            return Err(detail);
        }
        match (lhs.dim, rhs.dim) {
            (Some(l), Some(r)) => combine_add_sub(l, r).map(|dim| dim.map_or_else(StaticType::default, StaticType::of_dim)),
            (Some(dim), None) if !rhs.sym.is_empty() => {
                self.require(&rhs.sym, dim);
                Ok(StaticType { sym: rhs.sym.clone(), ..StaticType::default() })
            }
            (None, Some(dim)) if !lhs.sym.is_empty() => {
                self.require(&lhs.sym, dim);
                Ok(StaticType { sym: lhs.sym.clone(), ..StaticType::default() })
            }
            (None, None) if !(lhs.sym.is_empty() && rhs.sym.is_empty()) => {
                self.require_same(&lhs.sym, &rhs.sym);
                Ok(StaticType { sym: lhs.sym.union(&rhs.sym).cloned().collect(), ..StaticType::default() })
            }
            _ => Ok(StaticType::default()),
        }
    }

    /// Why no declared operator adds or subtracts these: a `Vector` beside a scalar.
    /// `vector.fs` declares `operator+` and `operator-` for two `Vector`, `units.fs`
    /// for two `ValueWithUnits`, and a bare `number` adds to a bare `number` only.
    /// `None` where they are not a `Vector` and a scalar, or where the module
    /// declares a binary operator that may take them.
    fn vector_with_scalar(&self, lhs: &StaticType, rhs: &StaticType) -> Option<String> {
        let vector =
            |t: &StaticType| matches!(t.dim, Some(ExprDim::Vector(_))) || t.tag.as_deref().is_some_and(|tag| base(tag) == "Vector");
        let scalar = |t: &StaticType| matches!(t.dim, Some(ExprDim::Scalar(_)));
        let scalar_first = if vector(lhs) && scalar(rhs) {
            false
        } else if scalar(lhs) && vector(rhs) {
            true
        } else {
            return None;
        };
        // A function of the module may overload the operator for them.
        if self.module_overloads_a_sum() {
            return None;
        }
        let side = if scalar_first { lhs } else { rhs };
        let Some(ExprDim::Scalar(dim)) = side.dim else { return None };
        let kind = match dim {
            ScalarDim::BareNumber => "number",
            _ => "ValueWithUnits",
        };
        let described = describe(ExprDim::Scalar(dim));
        let (kinds, operands) = if scalar_first {
            (format!("({kind}, Vector)"), format!("{described} and a `Vector`"))
        } else {
            (format!("(Vector, {kind})"), format!("a `Vector` and {described}"))
        };
        Some(format!(
            "cannot add or subtract {operands} (no `{kinds}` operator exists; `vector.fs` declares `operator+` and `operator-` for two `Vector` only)"
        ))
    }

    /// Does the module declare a binary `operator+` or `operator-`? It may take
    /// a `Vector` and a scalar, so their sums are not reported.
    fn module_overloads_a_sum(&self) -> bool {
        ["operator+", "operator-"]
            .iter()
            .any(|name| self.model.globals.get(*name).is_some_and(|gs| gs.iter().any(|g| g.kind == GKind::Operator && g.params.len() == 2)))
    }

    /// The type of `lhs * rhs`: the dimensions multiply, and a parameter's value
    /// scaled by a bare number is still that value.
    fn times(&self, lhs: &StaticType, rhs: &StaticType) -> StaticType {
        match (lhs.dim, rhs.dim) {
            (Some(l), Some(r)) => combine_mul(l, r).map_or_else(StaticType::default, StaticType::of_dim),
            (None, Some(ExprDim::Scalar(ScalarDim::BareNumber))) => StaticType { sym: lhs.sym.clone(), ..StaticType::default() },
            (Some(ExprDim::Scalar(ScalarDim::BareNumber)), None) => StaticType { sym: rhs.sym.clone(), ..StaticType::default() },
            _ => StaticType::default(),
        }
    }

    /// The type of `lhs / rhs`: the dimensions divide, and a parameter's value
    /// divided by a bare number is still that value.
    fn over(&self, lhs: &StaticType, rhs: &StaticType) -> StaticType {
        match (lhs.dim, rhs.dim) {
            (Some(l), Some(r)) => combine_div(l, r).map_or_else(StaticType::default, StaticType::of_dim),
            (None, Some(ExprDim::Scalar(ScalarDim::BareNumber))) => StaticType { sym: lhs.sym.clone(), ..StaticType::default() },
            _ => StaticType::default(),
        }
    }

    /// The parameters whose values a sum adds to a value of dimension `dim`
    /// must be of a dimension that adds to it.
    fn require(&self, syms: &BTreeSet<Rel>, dim: ExprDim) {
        // A vector that mixes units fails with everything: its own finding says so.
        if dim == ExprDim::Vector(VectorDim::Mixed) {
            return;
        }
        let Some(context) = self.summary.as_ref().filter(|context| context.borrow().must) else { return };
        let mut context = context.borrow_mut();
        for rel in syms {
            let Rel::Same(i) = rel;
            if let Some(slot) = context.required.get_mut(*i) {
                slot.insert(dim);
            }
        }
    }

    /// Two parameters a sum adds to each other must have one dimension.
    fn require_same(&self, lhs: &BTreeSet<Rel>, rhs: &BTreeSet<Rel>) {
        let Some(context) = self.summary.as_ref().filter(|context| context.borrow().must) else { return };
        let mut context = context.borrow_mut();
        for a in lhs {
            for b in rhs {
                let (Rel::Same(i), Rel::Same(j)) = (a, b);
                if i != j {
                    context.together.insert(((*i).min(*j), (*i).max(*j)));
                }
            }
        }
    }

    /// `vector(...)` mixes nothing it should not: its arguments, or the elements
    /// of the array literal it is given.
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
            let Some(ExprDim::Scalar(s)) = self.infer_type(item).dim else { continue };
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
        if let Err(detail) = self.plus(&self.infer_type(lhs), &self.infer_type(rhs)) {
            self.report("unit-dimension-mismatch", span, detail);
        }
    }
}

/// The deepest nesting read: a parenthesized, negated or folded expression.
const MAX_INFER_DEPTH: u32 = 16;

/// What a value is to a parameter of the function being read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Rel {
    /// The value of that parameter.
    Same(usize),
}

/// What the analysis can tell about an expression's value without running it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StaticType {
    /// The type an `is` test can tell: a standard type or a type tag, as the
    /// scope pass writes declared types.
    pub tag: Option<String>,
    /// The physical dimension of a `number`, a `ValueWithUnits` or a `Vector`.
    pub dim: Option<ExprDim>,
    /// The parameters of the function being read whose values this is.
    pub(super) sym: BTreeSet<Rel>,
    /// The type was computed (an arithmetic result, an element of a vector, a
    /// call's return type), not read off the syntax or a declaration.
    pub computed: bool,
}

impl StaticType {
    /// A value of a type that has no dimension (a string, a map, a tag).
    pub(super) fn tagged(tag: impl Into<String>) -> Self {
        Self { tag: Some(tag.into()), dim: None, sym: BTreeSet::new(), computed: false }
    }

    /// A value of a declared type, where one is declared.
    pub(super) fn named(tag: Option<String>) -> Self {
        tag.map_or_else(Self::default, Self::tagged)
    }

    /// No type at all, marked as computed: whatever is set on it was computed.
    fn a_computed_one() -> Self {
        Self { computed: true, ..Self::default() }
    }

    /// This type, as one the walk computed.
    pub(super) fn computed(mut self) -> Self {
        if self.tag.is_some() {
            self.computed = true;
        }
        self
    }

    /// A value whose dimension is known: a bare `number`, a `ValueWithUnits`
    /// or a `Vector`.
    pub fn of_dim(dim: ExprDim) -> Self {
        let tag = match dim {
            ExprDim::Scalar(ScalarDim::BareNumber) => "number",
            ExprDim::Scalar(_) => "ValueWithUnits",
            ExprDim::Vector(_) => "Vector",
        };
        Self { tag: Some(tag.to_string()), dim: Some(dim), sym: BTreeSet::new(), computed: false }
    }

    /// This type with what is known of its dimension: where none of its type
    /// was known, the type of the dimension stands, computed.
    pub(super) fn with_dim(self, dim: Option<ExprDim>) -> Self {
        match dim {
            Some(dim) if self.tag.is_some() => Self { dim: Some(dim), ..self },
            Some(dim) => Self { dim: Some(dim), computed: true, ..Self::of_dim(dim) },
            None => self,
        }
    }

    /// What both of two values are: what their types and their dimensions
    /// agree on, and the parameters either may be the value of.
    fn join(self, other: StaticType) -> StaticType {
        StaticType {
            tag: self.tag.filter(|tag| Some(tag) == other.tag.as_ref()),
            dim: self.dim.filter(|dim| Some(*dim) == other.dim),
            sym: self.sym.union(&other.sym).cloned().collect(),
            computed: false,
        }
    }

    /// `-x` has the dimension of `x` and is the value of the same parameters;
    /// of its type only a number's survives.
    fn negated(self) -> StaticType {
        match self.dim {
            Some(dim) => Self { sym: self.sym, ..Self::of_dim(dim) },
            None => Self { tag: self.tag.filter(|tag| base(tag) == "number"), dim: None, sym: self.sym, computed: false },
        }
    }

    /// A feature parameter as its precondition established it.
    pub(super) fn fact(fact: &ParamFact) -> Self {
        Self { tag: fact.tag.clone(), dim: fact.dim, sym: BTreeSet::new(), computed: false }
    }
}

/// What every item is, where they all are the same one.
fn agreed<T: Copy + PartialEq>(items: impl IntoIterator<Item = T>) -> Option<T> {
    let mut items = items.into_iter();
    let first = items.next()?;
    items.all(|item| item == first).then_some(first)
}

/// A dimension as a message names it: every dimension by name, also one that
/// is no base dimension (`time`, a force).
fn describe(dim: ExprDim) -> String {
    let scalar = |s: ScalarDim| match s {
        ScalarDim::Quantity(d) => format!("{} `ValueWithUnits`", d.name()),
        other => other.describe().to_string(),
    };
    match dim {
        ExprDim::Scalar(s) => scalar(s),
        ExprDim::Vector(VectorDim::Uniform(s)) => format!("a vector of {}", scalar(s)),
        ExprDim::Vector(VectorDim::Mixed) => "a mixed vector".to_string(),
    }
}

/// The rule of a sum that fails on this dimension.
fn unit_rule(dim: ExprDim) -> &'static str {
    match dim {
        ExprDim::Vector(_) => "mixed-unit-vector",
        ExprDim::Scalar(_) => "unit-dimension-mismatch",
    }
}

/// What a sum of two values fails on, where the walk can tell.
enum SumFailure {
    /// Their unit dimensions do not add up: `mixed-unit-vector` for a vector,
    /// `unit-dimension-mismatch` for a scalar.
    Units(&'static str, String),
    /// No declared operator takes a `Vector` and a scalar.
    Kinds(String),
}

/// The rule a failed sum is reported under, and its reason.
fn reported_as(failure: &SumFailure) -> (&'static str, &str) {
    match failure {
        SumFailure::Units(rule, detail) => (*rule, detail.as_str()),
        SumFailure::Kinds(detail) => ("unit-dimension-mismatch", detail.as_str()),
    }
}

/// A value as the message of a failed sum names it: its dimension, or its kind
/// where the dimension is not known (a `Vector` a parameter was declared as).
fn kind_of(t: &StaticType) -> String {
    t.dim.map_or_else(|| "a `Vector`".to_string(), describe)
}

impl Resolver<'_, '_> {
    /// Why the sum of these two fails, where the walk can tell: the unit
    /// dimensions do not add up, or no declared operator takes a `Vector` and a
    /// scalar ([`Self::plus`]).
    fn sum_failure(&self, lhs: &StaticType, rhs: &StaticType) -> Option<SumFailure> {
        if let (Some(l), Some(r)) = (lhs.dim, rhs.dim) {
            if let Err(detail) = combine_add_sub(l, r) {
                return Some(SumFailure::Units(unit_rule(l), detail));
            }
        }
        self.vector_with_scalar(lhs, rhs).map(SumFailure::Kinds)
    }

    /// The first sum in a function's body that a call with arguments `args` (of
    /// types `types`) makes fail.
    fn violated(&self, summary: &DimSummary, unit: &Unit, name: &str, args: &[&Expr], types: &[StaticType]) -> Option<Finding> {
        let parameter = |k: usize| unit.params.get(k).map_or("?", |p| p.name.name.as_str());
        for (k, dims) in summary.required.iter().enumerate() {
            let (Some(actual), Some(arg)) = (types.get(k), args.get(k)) else { continue };
            for required in dims {
                let Some(failure) = self.sum_failure(&StaticType::of_dim(*required), actual) else { continue };
                let (rule, detail) = reported_as(&failure);
                return Some(Finding::new(
                    rule,
                    arg.span,
                    format!(
                        "argument {} (`{}`) of `{name}` must be {}, because the body of `{name}` adds it to one or subtracts it from one; it is {} ({detail})",
                        k.saturating_add(1),
                        parameter(k),
                        describe(*required),
                        kind_of(actual)
                    ),
                ));
            }
        }
        for &(i, j) in &summary.together {
            let (Some(a_type), Some(b_type), Some(first), Some(second)) = (types.get(i), types.get(j), args.get(i), args.get(j)) else {
                continue;
            };
            let Some(failure) = self.sum_failure(a_type, b_type) else { continue };
            let (rule, detail) = reported_as(&failure);
            let must = match &failure {
                SumFailure::Units(..) => "must have one dimension",
                // A vector and a scalar: what kind the two must be is the caller's to pick.
                SumFailure::Kinds(_) => "must be both vectors or both scalars",
            };
            return Some(Finding::new(
                rule,
                Span::new(first.span.start, second.span.end),
                format!(
                    "arguments {} (`{}`) and {} (`{}`) of `{name}` {must}, because the body of `{name}` adds them; they are {} and {} ({detail})",
                    i.saturating_add(1),
                    parameter(i),
                    j.saturating_add(1),
                    parameter(j),
                    kind_of(a_type),
                    kind_of(b_type)
                ),
            ));
        }
        None
    }
}

pub(super) fn decl_ty_dim(ty: Option<&TypeRef>) -> Option<ExprDim> {
    ty.and_then(|t| ty_dim(&t.name))
}

/// The dimension a declared type gives: `is number` a bare number, `is ValueWithUnits` a quantity of any dimension.
pub(super) fn ty_dim(name: &str) -> Option<ExprDim> {
    match name {
        "number" => Some(ExprDim::Scalar(ScalarDim::BareNumber)),
        "ValueWithUnits" => Some(ExprDim::Scalar(ScalarDim::AnyQuantity)),
        _ => None,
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
pub(crate) fn declared(t: &str) -> String {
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
