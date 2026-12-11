//! Schema validation of quantity bound specs.
//!
//! Source: <https://cad.onshape.com/FsDoc/library.html> — `LengthBoundSpec`,
//! `AngleBoundSpec`, `IntegerBoundSpec`, `RealBoundSpec` (module
//! valueBounds) and the unit constants of module `units`; and
//! <https://cad.onshape.com/FsDoc/uispec.html> (Quantities). The documented
//! form is a map literal tagged with the spec type:
//!
//! ```text
//! { (meter) : [-500, 0.0025, 500], (centimeter) : .25, ... } as LengthBoundSpec
//! ```
//!
//! "the first unit listed ... defines the minimum value, default value, and
//! the maximum value (in terms of that unit) and the subsequent units define
//! default values for those units". Integer and real specs use `(unitless)`.
//!
//! Onshape 3132 builds a feature's dialog by a static analysis of the
//! precondition (uispec.html, "Defining a feature dialog"), and that analysis
//! reads the bounds argument of `isLength` / `isAngle` / `isInteger` /
//! `isReal` whether or not it is tagged and through top-level constants. Its
//! messages are reproduced verbatim ([`crate::analyze`]); they were recorded by
//! checks 02e, 09, 09b, 16, 16b-16f, 24b and onshape-cases 34-37:
//!
//! | situation | message | marker |
//! |---|---|---|
//! | bounds argument is not a map | `Expected bounds to be a map` | the argument, or the initializer of the constant it names |
//! | first entry is not a valid unit range | `Expected a range` | the call |
//! | key `"min"` / `"max"` | `min and max no longer allowed (see valueBounds.fs documentation)` | the key |
//! | another key that is not a unit | `Only a unit or (unitless) allowed as a bounds map key` | the key |
//! | first value is not an array | `First map entry must have a min and a max` | the value |
//! | first value has not 3 elements | `Expect bounds value to have 3 elements` | the value |
//! | a range element is not a number | `Expect bounds values to all be numbers` | the value |
//! | a later entry has a range | `Only the first map entry may have a min and a max` | the value |
//! | default above max, the min side judged first | `Min should not be greater than the default` / `Max should not be less than the default` | the value |
//! | a `(unitless)` key in a length or angle spec, the entries otherwise in order | `Nonconforming precondition: unknown units in spec:` | the key |
//!
//! Beyond Onshape's static analysis (end of [`crate::analyze`]): a key of another
//! dimension (and any unit key the walk did not reach) makes the Standard
//! Library's typecheck of the spec fail, so the call fails when the feature
//! regenerates -- `bound-spec-unit-dimension`, a warning.
//!
//! All are yellow in Onshape and hide the feature; they are prefixed with
//! `definition.<parameter>: ` when the first argument is a parameter. Each is
//! reported once per use: a constant used as bounds at three calls gets three
//! findings at its own position (check 16). A spec that is only a value is
//! accepted silently (check 16 \[D], cases 36 \[B] \[D]): reported as info.
//!
//! Every spec kind is one row of [`BOUND_KINDS`]; every unit is one row of
//! [`UNITS`]. Numbers inside a spec are evaluated with `fs-interp`
//! ([`crate::eval::Evaluator::local`]), so `-1e5`, `2 * 3` or a reference to
//! another constant of the module are handled.

use crate::eval::Evaluator;
use crate::model::ModuleModel;
use crate::Finding;
use fs_syntax::ast::*;
use fs_syntax::Severity::Info;
use fs_syntax::Span;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dim {
    Unitless,
    Length,
    Angle,
    Area,
    Volume,
    Other,
}

impl Dim {
    fn name(self) -> &'static str {
        match self {
            Dim::Unitless => "unitless",
            Dim::Length => "length",
            Dim::Angle => "angle",
            Dim::Area => "area",
            Dim::Volume => "volume",
            Dim::Other => "non-length/angle",
        }
    }
}

pub struct BoundKind {
    pub ty: &'static str,
    pub predicate: &'static str,
    pub dims: &'static [Dim],
    pub integer: bool,
    pub doc: &'static str,
}

/// <https://cad.onshape.com/FsDoc/library.html#module-valueBounds.fs>
pub const BOUND_KINDS: &[BoundKind] = &[
    BoundKind {
        ty: "LengthBoundSpec",
        predicate: "isLength",
        dims: &[Dim::Length],
        integer: false,
        doc: "https://cad.onshape.com/FsDoc/library.html#LengthBoundSpec",
    },
    BoundKind {
        ty: "AngleBoundSpec",
        predicate: "isAngle",
        dims: &[Dim::Angle],
        integer: false,
        doc: "https://cad.onshape.com/FsDoc/library.html#AngleBoundSpec",
    },
    BoundKind {
        ty: "IntegerBoundSpec",
        predicate: "isInteger",
        dims: &[Dim::Unitless],
        integer: true,
        doc: "https://cad.onshape.com/FsDoc/library.html#IntegerBoundSpec",
    },
    BoundKind {
        ty: "RealBoundSpec",
        predicate: "isReal",
        dims: &[Dim::Unitless],
        integer: false,
        doc: "https://cad.onshape.com/FsDoc/library.html#RealBoundSpec",
    },
];

/// Unit constants of <https://cad.onshape.com/FsDoc/library.html#module-units.fs>
/// ("A constant equal to 1 meter", ...). Only the dimension matters here.
pub const UNITS: &[(&str, Dim)] = &[
    ("unitless", Dim::Unitless),
    ("meter", Dim::Length),
    ("centimeter", Dim::Length),
    ("millimeter", Dim::Length),
    ("inch", Dim::Length),
    ("foot", Dim::Length),
    ("yard", Dim::Length),
    ("radian", Dim::Angle),
    ("degree", Dim::Angle),
    ("squareMeter", Dim::Area),
    ("squareCentimeter", Dim::Area),
    ("squareMillimeter", Dim::Area),
    ("squareInch", Dim::Area),
    ("squareFoot", Dim::Area),
    ("squareYard", Dim::Area),
    ("cubicMeter", Dim::Volume),
    ("cubicCentimeter", Dim::Volume),
    ("cubicMillimeter", Dim::Volume),
    ("cubicInch", Dim::Volume),
    ("cubicFoot", Dim::Volume),
    ("cubicYard", Dim::Volume),
    ("kilogram", Dim::Other),
    ("gram", Dim::Other),
    ("ounce", Dim::Other),
    ("pound", Dim::Other),
    ("second", Dim::Other),
    ("newton", Dim::Other),
    ("kilonewton", Dim::Other),
    ("poundForce", Dim::Other),
    ("pascal", Dim::Other),
    ("kilopascal", Dim::Other),
    ("megapascal", Dim::Other),
    ("gigapascal", Dim::Other),
    ("newtonMeter", Dim::Other),
    ("joule", Dim::Other),
    ("hertz", Dim::Other),
];

pub fn unit_dim(name: &str) -> Option<Dim> {
    UNITS.iter().find(|(n, _)| *n == name).map(|(_, d)| *d)
}

pub fn bound_kind(ty: &str) -> Option<&'static BoundKind> {
    BOUND_KINDS.iter().find(|k| k.ty == ty)
}

pub fn bound_kind_for_predicate(p: &str) -> Option<&'static BoundKind> {
    BOUND_KINDS.iter().find(|k| k.predicate == p)
}

use crate::ast_util::{as_sites, strip_paren, AsScope};
pub fn check(module: &Module, model: &ModuleModel, out: &mut Vec<Finding>) {
    let mut reported: HashSet<(u32, u32)> = HashSet::new();
    // Direct arguments retain the original whole-site value-only suppression.
    let mut value_only_reported: HashSet<(u32, u32)> = HashSet::new();
    // Lazy: `Evaluator::local` deep-clones the module AST (to strip its
    // imports) before loading it, so it is built only when a number in a
    // spec actually has to be evaluated — files without one never pay for
    // the clone (M11).
    let mut ev: Option<Evaluator> = None;
    // 1. Bounds uses: Onshape's precondition analysis, once per call.
    for (item, _, sig, _) in crate::ast_util::features(module) {
        // Only a dialog feature's precondition is analysed by Onshape 3132, also
        // through std's `defineSheetMetalFeature` (check 16g).
        if !crate::ast_util::has_feature_type_name(item.annotation.as_ref()) {
            continue;
        }
        let Some(pre) = &sig.precondition else { continue };
        for call in QuantityCalls::find(pre) {
            let (Some(pred), Some(arg)) = (call.args.first(), call.args.get(1)) else { continue };
            // Only `Q(definition.x, ...)`: the messages are prefixed with the parameter.
            let Some(param) = parameter_ref(pred) else { continue };
            let Some(kind) = bound_kind_for_predicate(&call.name) else { continue };
            let prefix = format!("{param}: ");
            match resolve(model, arg, kind, |n| model.effective_global(n).and_then(|g| g.init)) {
                BoundsArg::Map { entries, spec_site } => {
                    if ev.is_none() {
                        ev = Evaluator::local(module);
                    }
                    let mut sink = Sink { out, prefix, value_only: false, used_as_bounds: false };
                    analyze(kind, entries, Some(call.span), ev.as_mut(), &mut sink);
                    // Reported here, at the resolved spec: not again as a value below.
                    reported.insert((spec_site.start, spec_site.end));
                    value_only_reported.insert((arg.span.start, arg.span.end));
                }
                // Not judged by this pass: see `BoundsArg::Leave` and `OtherKind`.
                BoundsArg::Leave | BoundsArg::OtherKind => {}
                // Onshape 3132 (checks 16b [A], 16e, 24b [C]).
                BoundsArg::NotMap(at) => {
                    out.push(Finding::new("bound-spec-bounds-not-map", at, format!("{prefix}Expected bounds to be a map")));
                    out.push(Finding::new("bound-spec-shape", call.span, format!("{prefix}Expected a range")));
                }
            }
        }
    }
    // 2. Tagged spec literals that are only a value.
    let sites: Vec<_> = as_sites(module, AsScope::All)
        .into_iter()
        .filter(|(_, ty, _)| model.global(&ty.name).is_none() && bound_kind(&ty.name).is_some())
        .collect();
    for (site, ty, inner) in sites {
        let Some(kind) = bound_kind(&ty.name) else { continue };
        let e = strip_paren(inner);
        let ExprKind::Map(entries) = &e.kind else { continue };
        let key = (site.span.start, site.span.end);
        if value_only_reported.contains(&key) {
            continue;
        }
        let used_as_bounds = reported.contains(&key);
        if ev.is_none() {
            ev = Evaluator::local(module);
        }
        let mut sink = Sink { out, prefix: String::new(), value_only: true, used_as_bounds };
        analyze(kind, entries, None, ev.as_mut(), &mut sink);
    }
}

/// Is `arg` the bounds argument of a quantity predicate of kind `kind` that
/// Onshape's precondition analysis does not refuse as "not a map" (see
/// `resolve`)? Not refused either: a spec tagged with another spec kind or a
/// std constant of another kind, which Onshape 3132 fails only at runtime
/// (onshape-cases 37 \[A] \[B]) and the call check reports.
pub fn is_spec_map(model: &ModuleModel, arg: &Expr, kind: &BoundKind) -> bool {
    !matches!(resolve(model, arg, kind, |n| model.effective_global(n).and_then(|g| g.init)), BoundsArg::NotMap(_) | BoundsArg::OtherKind)
}

/// What the bounds argument of a quantity predicate is to Onshape 3132's
/// precondition analysis, which evaluates nothing (check 16e): only a map
/// literal is a spec, the argument itself or the initializer of a top-level
/// constant it names (`init`), tagged with `kind`'s spec type or not at all.
enum BoundsArg<'e> {
    /// A map literal (its entries) and the tagged spec site: analysed.
    Map { entries: &'e [MapEntry], spec_site: Span },
    /// Anything else: a number, a string, an array, `undefined`, arithmetic,
    /// a call, a member or an index expression, an unknown name, or a constant
    /// whose initializer is one of these. Onshape 3132 marks "Expected bounds
    /// to be a map" at the argument, or at the initializer of the constant
    /// (check 16e), and "Expected a range" at the call.
    NotMap(Span),
    /// Not judged: a std constant of this kind (its value is not seen here;
    /// check 16b \[E]), or a name that a source which is not available may
    /// declare (an unresolved import, the std library without its source).
    Leave,
    /// A spec tagged with another spec kind, or a std constant of another
    /// kind: Onshape 3132 fails only at runtime (onshape-cases 37 \[A] \[B]);
    /// the call check reports it, the bounds pass does not.
    OtherKind,
}

fn resolve<'e>(model: &ModuleModel<'e>, arg: &'e Expr, kind: &BoundKind, init: impl Fn(&str) -> Option<&'e Expr>) -> BoundsArg<'e> {
    // Where "Expected bounds to be a map" stands: the argument, else the
    // initializer of the last constant named.
    let mut at = arg.span;
    let mut spec = Some(strip_paren(arg));
    let mut spec_site = None;
    while let Some(e) = spec {
        match &e.kind {
            ExprKind::As { expr, ty } => match bound_kind(&ty.name) {
                Some(k) if k.ty == kind.ty => {
                    spec_site = Some(e.span);
                    spec = Some(strip_paren(expr));
                }
                Some(_) => return BoundsArg::OtherKind,
                None => break,
            },
            ExprKind::Map(entries) => {
                return BoundsArg::Map { entries, spec_site: spec_site.unwrap_or(e.span) };
            }
            ExprKind::Ident(n) => match init(n) {
                Some(i) => {
                    at = i.span;
                    spec = Some(strip_paren(i));
                }
                None if model.std_const_type(n).is_some_and(|t| t != kind.ty) => return BoundsArg::OtherKind,
                None if model.std_has(n) || model.unseen_source() || model.std_name_missed_by_copy(n) => return BoundsArg::Leave,
                None => break,
            },
            _ => break,
        }
    }
    BoundsArg::NotMap(at)
}

/// The quantity-predicate calls of a block: `isLength(x, bounds)` and the pipe form `x->isLength(bounds)`.
struct QuantityCalls {
    found: Vec<Call>,
}

struct Call {
    name: String,
    span: Span,
    args: Vec<Expr>,
}

impl QuantityCalls {
    fn find(b: &Block) -> Vec<Call> {
        let mut v = QuantityCalls { found: Vec::new() };
        fs_syntax::visit::Visitor::visit_block(&mut v, b);
        v.found
    }
}

impl fs_syntax::visit::Visitor<'_> for QuantityCalls {
    fn visit_expr(&mut self, e: &Expr) {
        if let ExprKind::Call { callee, args } = &e.kind {
            if let ExprKind::Ident(f) = &callee.kind {
                if bound_kind_for_predicate(f).is_some() {
                    self.found.push(Call { name: f.clone(), span: e.span, args: args.clone() });
                }
            }
        }
        fs_syntax::visit::walk_expr(self, e)
    }
}

/// `root.name` of a parameter reference, as Onshape prefixes messages with it.
fn parameter_ref(e: &Expr) -> Option<String> {
    match &strip_paren(e).kind {
        ExprKind::Member { object, name, .. } => match &object.kind {
            ExprKind::Ident(root) => Some(format!("{root}.{}", name.name)),
            _ => None,
        },
        _ => None,
    }
}

/// Receives the findings for one spec.
struct Sink<'a> {
    out: &'a mut Vec<Finding>,
    /// `definition.<parameter>: ` for a bounds use, empty for a value.
    prefix: String,
    /// The spec is only a value: Onshape 3132 accepts it silently (check 16
    /// \[D]; onshape-cases 36 \[B] \[D]), so everything is info.
    value_only: bool,
    /// A bounds use already reported this site's non-legacy findings.
    used_as_bounds: bool,
}

impl Sink<'_> {
    fn push(&mut self, rule: &'static str, span: Span, msg: String, version_sensitive: bool) {
        if self.value_only && self.used_as_bounds && rule != "bound-spec-legacy-minmax" {
            return;
        }
        let (prefix, msg, severity) = if self.value_only {
            (String::new(), format!("{msg} [value only: Onshape 3132 accepts a spec it does not use as bounds]"), Some(Info))
        } else {
            (self.prefix.clone(), msg, None)
        };
        let f = Finding::new(rule, span, format!("{prefix}{msg}"));
        let f = if version_sensitive { f.version_sensitive() } else { f };
        self.out.push(match severity {
            Some(s) => f.with_severity(s),
            None => f,
        });
    }
}

/// Onshape 3132's analysis of one spec map (the table in the module doc).
/// `call` is the quantity-predicate call for a bounds use: `Expected a range`
/// stands there.
fn analyze(kind: &BoundKind, entries: &[MapEntry], call: Option<Span>, mut ev: Option<&mut Evaluator>, out: &mut Sink) {
    let range = |x: &Expr, ev: &mut Option<&mut Evaluator>| -> Result<[f64; 3], RangeShape> {
        // Only a literal of another type is certainly not a range: a computed
        // value (a constant, a call) is not known to be wrong.
        let certainly_not = |e: &Expr| {
            matches!(
                &strip_paren(e).kind,
                ExprKind::Number(_) | ExprKind::Str(_) | ExprKind::Bool(_) | ExprKind::Map(_) | ExprKind::Undefined
            )
        };
        let ExprKind::Array(items) = &strip_paren(x).kind else {
            return Err(if certainly_not(x) { RangeShape::NotArray } else { RangeShape::Unknown });
        };
        if items.len() != 3 {
            return Err(RangeShape::Count(items.len()));
        }
        let mut vals = [0.0; 3];
        for (i, it) in items.iter().enumerate() {
            match ev.as_deref_mut().and_then(|ev| ev.number(it)) {
                Some(v) => {
                    if let Some(slot) = vals.get_mut(i) {
                        *slot = v;
                    }
                }
                None => {
                    return Err(match &strip_paren(it).kind {
                        ExprKind::Str(_) | ExprKind::Bool(_) | ExprKind::Array(_) | ExprKind::Map(_) | ExprKind::Undefined => {
                            RangeShape::NotNumber
                        }
                        // A number expression the interpreter cannot evaluate (a constant of
                        // another module: `MAX_DEGREE` in editCurve.fs): not known to be wrong.
                        _ => RangeShape::Unknown,
                    });
                }
            }
        }
        Ok(vals)
    };
    let number = |x: &Expr, ev: &mut Option<&mut Evaluator>| ev.as_deref_mut().and_then(|ev| ev.number(x));

    let mut seen_range = false;
    let mut stopped_at_legacy = false;
    // The walk over the entries failed: Onshape 3132 then shows no units
    // message (check 16c [I] against check 16f [A]).
    let mut walk_failed = false;
    for (i, en) in entries.iter().enumerate() {
        let unit = match &en.key.kind {
            ExprKind::Paren(inner) => match &strip_paren(inner).kind {
                ExprKind::Ident(u) => unit_dim(u),
                _ => None,
            },
            _ => None,
        };
        let legacy = matches!(&en.key.kind, ExprKind::Str(s) if s == "min" || s == "max");
        if legacy || unit.is_none() {
            // Onshape 3132 stops at the first key that is not a unit: nothing
            // after it is analysed (checks 16, 16b [G], 16c [G]).
            if legacy {
                out.push(
                    "bound-spec-legacy-minmax",
                    en.key.span,
                    "min and max no longer allowed (see valueBounds.fs documentation)".into(),
                    true,
                );
                stopped_at_legacy = true;
                walk_failed = true;
            } else {
                walk_failed = true;
                let key = crate::scope::literal_key(&en.key).unwrap_or_default();
                out.push(
                    "bound-spec-shape",
                    en.key.span,
                    format!(
                        "Only a unit or (unitless) allowed as a bounds map key (`{key}` is the string \"{key}\"; write `({key})`) ({})",
                        kind.doc
                    ),
                    false,
                );
            }
            break;
        }
        if i == 0 {
            match range(&en.value, &mut ev) {
                Ok([lo, def, hi]) => {
                    // Onshape 3132 judges the min side first and marks one
                    // message per range, with "Expected a range" at the call:
                    // "Min should not be greater than the default" for
                    // [20, 10, 0], [10, 5, 20] and [10, 5, 0], "Max should not be
                    // less than the default" for [0, 20, 10] (check 16d [A]-[E];
                    // onshape-cases 36 [A]); constants and computed elements are
                    // evaluated (check 16d [E], [G]).
                    if lo <= def && def <= hi {
                        seen_range = true;
                    } else {
                        walk_failed = true;
                        let what =
                            if lo > def { "Min should not be greater than the default" } else { "Max should not be less than the default" };
                        out.push(
                            "bound-spec-range",
                            en.value.span,
                            format!("{what} (bounds must satisfy min <= default <= max, got [{lo}, {def}, {hi}]) ({})", kind.doc),
                            false,
                        );
                    }
                    if kind.integer && [lo, def, hi].iter().any(|v| v.fract() != 0.0) {
                        for (x, v) in match &strip_paren(&en.value).kind {
                            ExprKind::Array(items) => items.iter().zip([lo, def, hi]).collect::<Vec<_>>(),
                            _ => Vec::new(),
                        } {
                            if v.fract() != 0.0 && v.is_finite() {
                                out.push(
                                    "bound-spec-integer",
                                    x.span,
                                    format!("`{}` values must be integers, got {v} [beyond Onshape static: Onshape 3132 reports this only at runtime, \"Precondition failed (...)\"] ({})", kind.ty, kind.doc),
                                    false,
                                );
                            }
                        }
                    }
                }
                Err(RangeShape::NotArray) => {
                    out.push("bound-spec-shape", en.value.span, format!("First map entry must have a min and a max ({})", kind.doc), false);
                    walk_failed = true;
                    break;
                }
                Err(RangeShape::Count(n)) => {
                    out.push(
                        "bound-spec-shape",
                        en.value.span,
                        format!("Expect bounds value to have 3 elements (got {n}) ({})", kind.doc),
                        false,
                    );
                    walk_failed = true;
                    break;
                }
                Err(RangeShape::NotNumber) => {
                    out.push("bound-spec-shape", en.value.span, format!("Expect bounds values to all be numbers ({})", kind.doc), false);
                    walk_failed = true;
                    break;
                }
                Err(RangeShape::Unknown) => seen_range = true,
            }
        } else {
            match &strip_paren(&en.value).kind {
                // Onshape 3132 (check 16c [I]).
                ExprKind::Array(_) => {
                    out.push(
                        "bound-spec-shape",
                        en.value.span,
                        format!("Only the first map entry may have a min and a max ({})", kind.doc),
                        false,
                    );
                    walk_failed = true;
                }
                _ => {
                    if kind.integer {
                        if let Some(v) = number(&en.value, &mut ev) {
                            if v.fract() != 0.0 {
                                out.push(
                                    "bound-spec-integer",
                                    en.value.span,
                                    format!("`{}` values must be integers, got {v} ({})", kind.ty, kind.doc),
                                    false,
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    // The spec needs a unit range before its first bad entry (and at least one).
    if call.is_some() && !seen_range {
        // After a legacy key the companion belongs to the legacy rule, so the
        // version policy lowers both together (check 09b: nothing at header 347).
        let rule = if stopped_at_legacy { "bound-spec-legacy-minmax" } else { "bound-spec-shape" };
        if let Some(at) = call {
            out.push(rule, at, "Expected a range".into(), stopped_at_legacy);
            walk_failed = true;
        }
    }
    // Units. Onshape 3132 (onshape-case 34; check 16f [A]-[C]): a `(unitless)`
    // key in a length or angle spec fails the analysis with
    // "Nonconforming precondition: unknown units in spec:" at the key, beside
    // a unit of the right dimension too, and hides the feature (without the
    // "precondition analysis failed" summary). Where the walk over the entries
    // failed first, nothing is said about the units (a range in a later entry,
    // check 16c [I]; a legacy key, check 16f [F]-[H]).
    let mut units: Vec<(&str, Span)> = Vec::new();
    for en in entries.iter() {
        if let ExprKind::Paren(inner) = &en.key.kind {
            if let ExprKind::Ident(u) = &strip_paren(inner).kind {
                if unit_dim(u).is_some() {
                    units.push((u.as_str(), en.key.span));
                }
            }
        }
    }
    let expected = kind.dims.iter().map(|d| d.name()).collect::<Vec<_>>().join("/");
    if !walk_failed && kind.dims != [Dim::Unitless] {
        for (u, at) in units.iter().filter(|(u, _)| *u == "unitless") {
            // Shown without the "definition.<p>: " prefix (case 34; check 16f).
            let prefix = std::mem::take(&mut out.prefix);
            out.push(
                "bound-spec-unit",
                *at,
                format!(
                    "Nonconforming precondition: unknown units in spec: `({u})` in a `{}` (needs {expected} units) ({})",
                    kind.ty, kind.doc
                ),
                false,
            );
            out.prefix = prefix;
        }
    }
    // A key of another dimension is not marked statically: `(degree)` in a
    // length spec, a length for isInteger (check 16c [J] [K]; 16f [D] [E];
    // onshape-case 35), the unit keys after a legacy one (check 16f [F]-[H]),
    // and `(unitless)` where the walk failed first (check 16c [I]). The call
    // fails when the feature regenerates, as onshape-case 35 saw: the Standard
    // Library's typecheck requires every key to have the kind's dimension
    // (`canBeLengthBoundSpec`: `isLength(entry.key)`; up to version 432 the
    // same for every key but "min" and "max"). A warning beyond Onshape
    // static, at its own rule so that its severity is its own.
    for (u, at) in units.iter().filter(|(u, _)| kind.dims.iter().all(|d| unit_dim(u) != Some(*d))) {
        if *u == "unitless" && !walk_failed {
            continue;
        }
        let dim = unit_dim(u).map(|d| d.name()).unwrap_or("");
        out.push(
            "bound-spec-unit-dimension",
            *at,
            format!(
                "`({u})` has dimension {dim} but `{}` needs {expected} units [beyond Onshape static: Onshape 3132 shows no marker; the Standard Library's typecheck of `{}` rejects a key of another dimension, so the call fails when the feature regenerates, \"Precondition failed (...)\"] ({})",
                kind.ty,
                kind.ty,
                kind.doc
            ),
            false,
        );
    }
}

enum RangeShape {
    NotArray,
    Count(usize),
    NotNumber,
    /// A number expression the interpreter cannot evaluate here.
    Unknown,
}
