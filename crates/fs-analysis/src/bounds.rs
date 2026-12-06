//! Schema validation of quantity bound specs.
//!
//! Source: https://cad.onshape.com/FsDoc/library.html — `LengthBoundSpec`,
//! `AngleBoundSpec`, `IntegerBoundSpec`, `RealBoundSpec` (module
//! valueBounds) and the unit constants of module `units`; and
//! https://cad.onshape.com/FsDoc/uispec.html (Quantities). The documented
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
//! Every spec kind is one row of [`BOUND_KINDS`]; every unit is one row of
//! [`UNITS`]. Numbers inside a spec are evaluated with `fs-interp`
//! ([`crate::eval::Evaluator::local`]), so `-1e5`, `2 * 3` or a reference to
//! another constant of the module are handled.

use crate::eval::Evaluator;
use crate::model::ModuleModel;
use crate::Finding;
use fs_syntax::ast::*;
use std::collections::HashMap;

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

/// https://cad.onshape.com/FsDoc/library.html#module-valueBounds.fs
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

/// Unit constants of https://cad.onshape.com/FsDoc/library.html#module-units.fs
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
    let sites: Vec<_> = as_sites(module, AsScope::All)
        .into_iter()
        .filter(|(_, ty, _)| model.global(&ty.name).is_none() && bound_kind(&ty.name).is_some())
        .collect();
    if sites.is_empty() {
        return;
    }
    let uses = bound_uses(module);
    // Top-level constants by the span of their (unparenthesized) initializer.
    let const_inits: HashMap<(u32, u32), &str> = module
        .items
        .iter()
        .filter_map(|i| match &i.kind {
            ItemKind::Const(v) => v.init.as_ref().map(|e| {
                let e = strip_paren(e);
                ((e.span.start, e.span.end), v.name.name.as_str())
            }),
            _ => None,
        })
        .collect();
    let mut ev = Evaluator::local(module);
    for (site, ty, inner) in sites {
        let kind = bound_kind(&ty.name).unwrap();
        let key = (site.span.start, site.span.end);
        let param = uses.inline.get(&key).or_else(|| const_inits.get(&key).and_then(|c| uses.by_const.get(*c)));
        let role = match param {
            Some(p) => SpecRole::Bounds(p.clone()),
            None => SpecRole::ValueOnly,
        };
        validate_spec(kind, strip_paren(inner), ev.as_mut(), &mut SpecSink { out, role });
    }
}

/// Where a bound spec is used.
#[derive(Clone, PartialEq)]
enum SpecRole {
    /// As the bounds argument of a quantity predicate, inline or through a
    /// top-level constant (Onshape follows the constant: check 09 reported
    /// "definition.count: ..." at the constant), for the parameter named here
    /// (`definition.count`, or "" when the first argument is not a parameter).
    Bounds(String),
    /// Anywhere else (e.g. a top-level constant): only a value. Onshape 3132
    /// accepted `{ (millimeter) : [10, 5, 0] } as LengthBoundSpec` and
    /// `{ (meter) : [0, 1] } as LengthBoundSpec` constants and printed them at
    /// runtime (onshape-cases 36 [B] [D]), so errors are warnings there.
    ValueOnly,
}

/// Receives the findings for one spec and applies its [`SpecRole`] as each
/// finding is emitted.
struct SpecSink<'a> {
    out: &'a mut Vec<Finding>,
    role: SpecRole,
}

impl SpecSink<'_> {
    fn push(&mut self, mut f: Finding) {
        if self.role == SpecRole::ValueOnly && f.severity == fs_syntax::Severity::Error {
            f.severity = fs_syntax::Severity::Warning;
            f.message.push_str(" [value only: Onshape accepts it; it fails when used as bounds]");
        }
        self.out.push(f);
    }
}

/// Bounds arguments of quantity predicate calls (`isLength(definition.x, <here>)`).
struct BoundUses {
    /// Inline spec expression span -> parameter (`definition.x`).
    inline: HashMap<(u32, u32), String>,
    /// Constant used by name as the bounds -> parameter of its first use.
    by_const: HashMap<String, String>,
}

fn bound_uses(module: &Module) -> BoundUses {
    struct V(BoundUses);
    impl fs_syntax::visit::Visitor<'_> for V {
        fn visit_expr(&mut self, e: &Expr) {
            if let ExprKind::Call { callee, args } = &e.kind {
                if matches!(&callee.kind, ExprKind::Ident(f) if bound_kind_for_predicate(f).is_some()) {
                    if let Some(a) = args.get(1) {
                        let param = match args.first().map(|p| &strip_paren(p).kind) {
                            Some(ExprKind::Member { object, name, .. }) => match &object.kind {
                                ExprKind::Ident(root) => format!("{root}.{}", name.name),
                                _ => String::new(),
                            },
                            _ => String::new(),
                        };
                        let a = strip_paren(a);
                        match &a.kind {
                            ExprKind::Ident(c) => {
                                self.0.by_const.entry(c.clone()).or_insert(param);
                            }
                            _ => {
                                self.0.inline.insert((a.span.start, a.span.end), param);
                            }
                        }
                    }
                }
            }
            fs_syntax::visit::walk_expr(self, e)
        }
    }
    let mut v = V(BoundUses { inline: HashMap::new(), by_const: HashMap::new() });
    fs_syntax::visit::Visitor::visit_module(&mut v, module);
    v.0
}

fn validate_spec(kind: &BoundKind, e: &Expr, mut ev: Option<&mut Evaluator>, out: &mut SpecSink) {
    let ExprKind::Map(entries) = &e.kind else {
        // Not a literal (e.g. a computed map): nothing static to check.
        return;
    };
    if entries.is_empty() {
        out.push(Finding::new(
            "bound-spec-shape",
            e.span,
            format!("empty `{}`: the first entry must be `(unit) : [min, default, max]` ({})", kind.ty, kind.doc),
        ));
        return;
    }
    let expected = kind.dims.iter().map(|d| d.name()).collect::<Vec<_>>().join("/");
    // Legacy form `{ "min" : a, "max" : b, (unit) : [min, default, max] }` (old
    // models, corpus REPORT §9.4.2): one finding for the spec, and the remaining
    // unit entries are checked as usual. Its severity is the registry's
    // (`bound-spec-legacy-minmax`: info for older headers, Onshape check 09b;
    // the current version is PENDING check 09). Version-sensitive.
    let is_legacy_key = |k: &Expr| matches!(&k.kind, ExprKind::Str(s) if s == "min" || s == "max");
    let legacy: Vec<&str> = entries
        .iter()
        .filter_map(|en| match &en.key.kind {
            ExprKind::Str(s) if s == "min" || s == "max" => Some(s.as_str()),
            _ => None,
        })
        .collect();
    let entries: Vec<_> = entries.iter().filter(|en| !is_legacy_key(&en.key)).collect();
    if !legacy.is_empty() {
        // Onshape 3132 wording (check 09 [A]), with the parameter prefix where the
        // spec is used as bounds; silent where it is only a value (09 [B]).
        let f = Finding::new("bound-spec-legacy-minmax", e.span, "").version_sensitive();
        out.push(match &out.role {
            SpecRole::Bounds(param) => {
                let prefix = if param.is_empty() { String::new() } else { format!("{param}: ") };
                Finding { message: format!("{prefix}min and max no longer allowed (see valueBounds.fs documentation)"), ..f }
            }
            SpecRole::ValueOnly => Finding {
                message: "min and max no longer allowed (see valueBounds.fs documentation) [value only: Onshape 3132 reports it only where the spec is used as bounds]".into(),
                ..f
            }
            .with_severity(fs_syntax::Severity::Info),
        });
        if entries.is_empty() {
            return;
        }
    }
    for (i, en) in entries.iter().enumerate() {
        // Key: `(unit)`.
        match &en.key.kind {
            ExprKind::Paren(inner) => {
                if let ExprKind::Ident(u) = &strip_paren(inner).kind {
                    if let Some(d) = unit_dim(u) {
                        if !kind.dims.contains(&d) {
                            // Onshape 3132: `(unitless)` in a LengthBoundSpec is caught statically,
                            // "Nonconforming precondition: unknown units in spec:" (onshape-cases 34);
                            // a wrong dimension (degree in a LengthBoundSpec) only at runtime,
                            // "Precondition failed (isLength(...))" (onshape-cases 35).
                            let msg = if u == "unitless" {
                                format!(
                                    "Nonconforming precondition: unknown units in spec: `({u})` in a `{}` (needs {expected} units) ({})",
                                    kind.ty, kind.doc
                                )
                            } else {
                                format!("`({u})` has dimension {} but `{}` needs {expected} units [beyond Onshape static: Onshape 3132 reports this only at runtime, \"Precondition failed (...)\"] ({})", d.name(), kind.ty, kind.doc)
                            };
                            out.push(Finding::new("bound-spec-unit", en.key.span, msg));
                        }
                    }
                }
            }
            ExprKind::Ident(u) | ExprKind::Str(u) => out.push(Finding::new(
                "bound-spec-shape",
                en.key.span,
                // Onshape 3132 wording (onshape-cases 36 [C]).
                format!(
                    "Only a unit or (unitless) allowed as a bounds map key (`{u}` is the string \"{u}\"; write `({u})`) ({})",
                    kind.doc
                ),
            )),
            _ => {}
        }
        // Value.
        let mut num = |x: &Expr| -> Option<f64> { ev.as_deref_mut().and_then(|ev| ev.number(x)) };
        if i == 0 {
            match &strip_paren(&en.value).kind {
                ExprKind::Array(items) if items.len() == 3 => {
                    let vals: Vec<Option<f64>> = items.iter().map(&mut num).collect();
                    if let [Some(lo), Some(def), Some(hi)] = vals[..] {
                        if !(lo <= def && def <= hi) {
                            // Onshape 3132 (onshape-cases 36 [A]): "Max should not be less than the
                            // default"; the min-side wording is not verified.
                            let what = if def > hi {
                                "Max should not be less than the default"
                            } else {
                                "Min should not be greater than the default"
                            };
                            out.push(Finding::new(
                                "bound-spec-range",
                                en.value.span,
                                format!("{what} (bounds must satisfy min <= default <= max, got [{lo}, {def}, {hi}]) ({})", kind.doc),
                            ));
                        }
                    }
                    if kind.integer {
                        for (x, v) in items.iter().zip(&vals) {
                            if let Some(v) = v {
                                if v.fract() != 0.0 && v.is_finite() {
                                    out.push(Finding::new("bound-spec-integer", x.span, format!("`{}` values must be integers, got {v} [beyond Onshape static: Onshape 3132 reports this only at runtime, \"Precondition failed (...)\"] ({})", kind.ty, kind.doc)));
                                }
                            }
                        }
                    }
                }
                // Onshape 3132: "Expected a range" (onshape-cases 36).
                ExprKind::Array(items) => out.push(Finding::new(
                    "bound-spec-shape",
                    en.value.span,
                    format!("Expected a range (first entry must be [min, default, max], got {} element(s)) ({})", items.len(), kind.doc),
                )),
                ExprKind::Number(_) | ExprKind::Str(_) | ExprKind::Map(_) | ExprKind::Bool(_) => out.push(Finding::new(
                    "bound-spec-shape",
                    en.value.span,
                    format!("first entry must be [min, default, max] ({})", kind.doc),
                )),
                _ => {}
            }
        } else {
            match &strip_paren(&en.value).kind {
                ExprKind::Array(_) | ExprKind::Str(_) | ExprKind::Map(_) | ExprKind::Bool(_) => out.push(Finding::new(
                    "bound-spec-shape",
                    en.value.span,
                    format!("entries after the first give only a default number for that unit ({})", kind.doc),
                )),
                _ => {
                    if kind.integer {
                        if let Some(v) = num(&en.value) {
                            if v.fract() != 0.0 {
                                out.push(Finding::new(
                                    "bound-spec-integer",
                                    en.value.span,
                                    format!("`{}` values must be integers, got {v} ({})", kind.ty, kind.doc),
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
}
