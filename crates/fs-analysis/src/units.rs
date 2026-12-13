//! Physical dimensions, unit constants, and conservative dimension algebra
//! for FeatureScript expressions (`ValueWithUnits`, `number`, `Vector`).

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
    pub fn name(self) -> &'static str {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScalarDim {
    /// Bare FeatureScript `number` (numeric literal, `is number`, `unitless = 1`),
    /// NOT a `ValueWithUnits`.
    BareNumber,
    /// A `ValueWithUnits` with a known physical dimension.
    Quantity(Dim),
    /// A `ValueWithUnits` whose specific dimension is unknown (e.g. `is ValueWithUnits`).
    AnyQuantity,
}

impl ScalarDim {
    pub fn describe(self) -> &'static str {
        match self {
            ScalarDim::BareNumber => "unitless `number`",
            ScalarDim::Quantity(Dim::Length) => "length `ValueWithUnits`",
            ScalarDim::Quantity(Dim::Angle) => "angle `ValueWithUnits`",
            ScalarDim::Quantity(Dim::Area) => "area `ValueWithUnits`",
            ScalarDim::Quantity(Dim::Volume) => "volume `ValueWithUnits`",
            ScalarDim::Quantity(Dim::Unitless) => "unitless `ValueWithUnits`",
            ScalarDim::Quantity(Dim::Other) => "`ValueWithUnits`",
            ScalarDim::AnyQuantity => "`ValueWithUnits`",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VectorDim {
    Uniform(ScalarDim),
    Mixed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExprDim {
    Scalar(ScalarDim),
    Vector(VectorDim),
}

/// Dimension of a known std scalar constant.
/// Note: in `units.fs`, `export const unitless = 1;` is a bare `number`,
/// whereas `meter`, `millimeter`, `degree`, etc. are `ValueWithUnits`.
pub fn scalar_const_dim(name: &str) -> Option<ScalarDim> {
    if name == "unitless" || name == "PI" {
        return Some(ScalarDim::BareNumber);
    }
    unit_dim(name).map(ScalarDim::Quantity)
}

/// Dimension of a known std vector constant.
pub fn vector_const_dim(name: &str) -> Option<VectorDim> {
    match name {
        "X_DIRECTION" | "Y_DIRECTION" | "Z_DIRECTION" => Some(VectorDim::Uniform(ScalarDim::BareNumber)),
        "WORLD_ORIGIN" => Some(VectorDim::Uniform(ScalarDim::Quantity(Dim::Length))),
        _ => None,
    }
}

/// Check whether two scalar dimensions can be added or subtracted (`+`, `-`, `+=`, `-=`).
/// `units.fs` defines `operator+(ValueWithUnits, ValueWithUnits)` (requiring matching
/// units) and built-in `number + number`, with NO `(number, ValueWithUnits)` overload.
pub fn scalar_add_compatible(a: ScalarDim, b: ScalarDim) -> Result<ScalarDim, String> {
    match (a, b) {
        (ScalarDim::BareNumber, ScalarDim::BareNumber) => Ok(ScalarDim::BareNumber),
        (ScalarDim::Quantity(d1), ScalarDim::Quantity(d2)) if d1 == d2 => Ok(ScalarDim::Quantity(d1)),
        (ScalarDim::Quantity(d), ScalarDim::AnyQuantity) | (ScalarDim::AnyQuantity, ScalarDim::Quantity(d)) => {
            Ok(ScalarDim::Quantity(d))
        }
        (ScalarDim::AnyQuantity, ScalarDim::AnyQuantity) => Ok(ScalarDim::AnyQuantity),
        (ScalarDim::BareNumber, q) | (q, ScalarDim::BareNumber) => Err(format!(
            "cannot mix {} with {} (no `(number, ValueWithUnits)` operator exists; multiply the unitless number by a unit such as `millimeter`)",
            ScalarDim::BareNumber.describe(),
            q.describe(),
        )),
        (ScalarDim::Quantity(d1), ScalarDim::Quantity(d2)) => Err(format!(
            "cannot add or subtract incompatible unit dimensions `{}` and `{}`",
            d1.name(),
            d2.name(),
        )),
    }
}

pub fn combine_add_sub(lhs: ExprDim, rhs: ExprDim) -> Result<Option<ExprDim>, String> {
    match (lhs, rhs) {
        (ExprDim::Scalar(a), ExprDim::Scalar(b)) => scalar_add_compatible(a, b).map(|s| Some(ExprDim::Scalar(s))),
        (ExprDim::Vector(VectorDim::Uniform(a)), ExprDim::Vector(VectorDim::Uniform(b))) => {
            scalar_add_compatible(a, b).map(|s| Some(ExprDim::Vector(VectorDim::Uniform(s))))
        }
        _ => Ok(None),
    }
}

pub fn combine_mul(lhs: ExprDim, rhs: ExprDim) -> Option<ExprDim> {
    match (lhs, rhs) {
        (ExprDim::Scalar(ScalarDim::BareNumber), ExprDim::Scalar(ScalarDim::BareNumber)) => Some(ExprDim::Scalar(ScalarDim::BareNumber)),
        (ExprDim::Scalar(ScalarDim::BareNumber), ExprDim::Scalar(q @ (ScalarDim::Quantity(_) | ScalarDim::AnyQuantity)))
        | (ExprDim::Scalar(q @ (ScalarDim::Quantity(_) | ScalarDim::AnyQuantity)), ExprDim::Scalar(ScalarDim::BareNumber)) => {
            Some(ExprDim::Scalar(q))
        }
        (ExprDim::Scalar(ScalarDim::Quantity(Dim::Length)), ExprDim::Scalar(ScalarDim::Quantity(Dim::Length))) => {
            Some(ExprDim::Scalar(ScalarDim::Quantity(Dim::Area)))
        }
        (ExprDim::Scalar(ScalarDim::Quantity(Dim::Length)), ExprDim::Scalar(ScalarDim::Quantity(Dim::Area)))
        | (ExprDim::Scalar(ScalarDim::Quantity(Dim::Area)), ExprDim::Scalar(ScalarDim::Quantity(Dim::Length))) => {
            Some(ExprDim::Scalar(ScalarDim::Quantity(Dim::Volume)))
        }
        (ExprDim::Vector(VectorDim::Uniform(ScalarDim::BareNumber)), ExprDim::Scalar(s))
        | (ExprDim::Scalar(s), ExprDim::Vector(VectorDim::Uniform(ScalarDim::BareNumber))) => Some(ExprDim::Vector(VectorDim::Uniform(s))),
        (ExprDim::Vector(VectorDim::Uniform(s)), ExprDim::Scalar(ScalarDim::BareNumber))
        | (ExprDim::Scalar(ScalarDim::BareNumber), ExprDim::Vector(VectorDim::Uniform(s))) => Some(ExprDim::Vector(VectorDim::Uniform(s))),
        (ExprDim::Vector(VectorDim::Uniform(ScalarDim::Quantity(Dim::Length))), ExprDim::Scalar(ScalarDim::Quantity(Dim::Length)))
        | (ExprDim::Scalar(ScalarDim::Quantity(Dim::Length)), ExprDim::Vector(VectorDim::Uniform(ScalarDim::Quantity(Dim::Length)))) => {
            Some(ExprDim::Vector(VectorDim::Uniform(ScalarDim::Quantity(Dim::Area))))
        }
        _ => None,
    }
}

pub fn combine_div(lhs: ExprDim, rhs: ExprDim) -> Option<ExprDim> {
    match (lhs, rhs) {
        (ExprDim::Scalar(ScalarDim::BareNumber), ExprDim::Scalar(ScalarDim::BareNumber)) => Some(ExprDim::Scalar(ScalarDim::BareNumber)),
        (ExprDim::Scalar(q @ (ScalarDim::Quantity(_) | ScalarDim::AnyQuantity)), ExprDim::Scalar(ScalarDim::BareNumber)) => {
            Some(ExprDim::Scalar(q))
        }
        (ExprDim::Scalar(ScalarDim::Quantity(d1)), ExprDim::Scalar(ScalarDim::Quantity(d2)))
            if d1 == d2 && matches!(d1, Dim::Length | Dim::Angle | Dim::Area | Dim::Volume) =>
        {
            Some(ExprDim::Scalar(ScalarDim::BareNumber))
        }
        (ExprDim::Scalar(ScalarDim::Quantity(Dim::Area)), ExprDim::Scalar(ScalarDim::Quantity(Dim::Length))) => {
            Some(ExprDim::Scalar(ScalarDim::Quantity(Dim::Length)))
        }
        (ExprDim::Scalar(ScalarDim::Quantity(Dim::Volume)), ExprDim::Scalar(ScalarDim::Quantity(Dim::Length))) => {
            Some(ExprDim::Scalar(ScalarDim::Quantity(Dim::Area)))
        }
        (ExprDim::Scalar(ScalarDim::Quantity(Dim::Volume)), ExprDim::Scalar(ScalarDim::Quantity(Dim::Area))) => {
            Some(ExprDim::Scalar(ScalarDim::Quantity(Dim::Length)))
        }
        (ExprDim::Vector(VectorDim::Uniform(s)), ExprDim::Scalar(ScalarDim::BareNumber)) => Some(ExprDim::Vector(VectorDim::Uniform(s))),
        (ExprDim::Vector(VectorDim::Uniform(ScalarDim::Quantity(d1))), ExprDim::Scalar(ScalarDim::Quantity(d2)))
            if d1 == d2 && matches!(d1, Dim::Length | Dim::Angle | Dim::Area | Dim::Volume) =>
        {
            Some(ExprDim::Vector(VectorDim::Uniform(ScalarDim::BareNumber)))
        }
        _ => None,
    }
}
