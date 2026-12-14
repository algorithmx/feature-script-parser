//! Physical dimensions, unit constants, and conservative dimension algebra
//! for FeatureScript expressions (`ValueWithUnits`, `number`, `Vector`).

use std::borrow::Cow;
use std::fmt;

/// A physical dimension: the exponents of the base units of `units.fs`
/// (`meter`, `radian`, `kilogram`, `second`). `newton` is `mass·length·time^-2`
/// and `pascal` `mass·length^-1·time^-2`. Two values add only when their units
/// are equal (`operator+`: `precondition lhs.unit == rhs.unit`), so a
/// dimension is kept exactly: sorting units into a few coarse kinds lets
/// `kilogram + second` through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DimVec {
    pub length: i8, // meter
    pub angle: i8,  // radian
    pub mass: i8,   // kilogram
    pub time: i8,   // second
}

impl DimVec {
    pub const UNITLESS: Self = Self::exponents(0, 0, 0, 0);
    pub const LENGTH: Self = Self::exponents(1, 0, 0, 0);
    pub const ANGLE: Self = Self::exponents(0, 1, 0, 0);
    pub const AREA: Self = Self::exponents(2, 0, 0, 0);
    pub const VOLUME: Self = Self::exponents(3, 0, 0, 0);
    pub const MASS: Self = Self::exponents(0, 0, 1, 0);
    pub const TIME: Self = Self::exponents(0, 0, 0, 1);
    /// `newton`, `kilonewton`, `poundForce` (`FORCE_UNITS`).
    pub const FORCE: Self = Self::exponents(1, 0, 1, -2);
    /// `pascal`, `kilopascal`, ... (`PRESSURE_UNITS`).
    pub const PRESSURE: Self = Self::exponents(-1, 0, 1, -2);
    /// `newtonMeter` (`MOMENT_UNITS`) and `joule` (`ENERGY_UNITS`): one dimension under two names.
    pub const MOMENT: Self = Self::exponents(2, 0, 1, -2);
    /// `hertz` (`FREQUENCY_UNITS`).
    pub const FREQUENCY: Self = Self::exponents(0, 0, 0, -1);

    const fn exponents(length: i8, angle: i8, mass: i8, time: i8) -> Self {
        Self { length, angle, mass, time }
    }

    pub fn is_unitless(self) -> bool {
        self == Self::UNITLESS
    }

    /// The dimension of a product: `unitProduct` in `units.fs` adds the exponents.
    pub fn product(self, other: Self) -> Option<Self> {
        Self::combine(self, other, i8::checked_add)
    }

    /// The dimension of a quotient (`operator/(ValueWithUnits, ValueWithUnits)`
    /// is `lhs * reciprocal(rhs)`): the exponents subtract.
    pub fn quotient(self, other: Self) -> Option<Self> {
        Self::combine(self, other, i8::checked_sub)
    }

    /// The dimension of a quotient by this one (`reciprocal` in `units.fs`):
    /// the exponents negate.
    pub fn inverse(self) -> Option<Self> {
        Self::combine(Self::UNITLESS, self, i8::checked_sub)
    }

    fn combine(self, other: Self, op: fn(i8, i8) -> Option<i8>) -> Option<Self> {
        Some(Self {
            length: op(self.length, other.length)?,
            angle: op(self.angle, other.angle)?,
            mass: op(self.mass, other.mass)?,
            time: op(self.time, other.time)?,
        })
    }

    /// The dimension's name: that of its base dimension where it has one, else
    /// its base dimensions as a product (`mass·length·time^-2`, a force).
    pub fn name(self) -> Cow<'static, str> {
        match self {
            Self::UNITLESS => Cow::Borrowed("unitless"),
            Self::LENGTH => Cow::Borrowed("length"),
            Self::ANGLE => Cow::Borrowed("angle"),
            Self::AREA => Cow::Borrowed("area"),
            Self::VOLUME => Cow::Borrowed("volume"),
            Self::MASS => Cow::Borrowed("mass"),
            Self::TIME => Cow::Borrowed("time"),
            _ => Cow::Owned(self.to_string()),
        }
    }
}

impl fmt::Display for DimVec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let factors = [(self.mass, "mass"), (self.length, "length"), (self.angle, "angle"), (self.time, "time")]
            .into_iter()
            .filter(|(exponent, _)| *exponent != 0)
            .map(|(exponent, base)| if exponent == 1 { base.to_string() } else { format!("{base}^{exponent}") })
            .collect::<Vec<_>>();
        if factors.is_empty() {
            f.write_str("unitless")
        } else {
            f.write_str(&factors.join("·"))
        }
    }
}

/// One unit constant of <https://cad.onshape.com/FsDoc/library.html#module-units.fs>
/// ("A constant equal to 1 meter", ...): its dimension and its size in the base
/// unit of that dimension (`to_si`: a length in meters, an angle in radians, a
/// mass in kilograms, a force in newtons, ...).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    pub name: &'static str,
    pub dim: DimVec,
    pub to_si: f64,
}

pub const UNITS: &[Unit] = &[
    Unit { name: "unitless", dim: DimVec::UNITLESS, to_si: 1.0 },
    Unit { name: "meter", dim: DimVec::LENGTH, to_si: 1.0 },
    Unit { name: "centimeter", dim: DimVec::LENGTH, to_si: 0.01 },
    Unit { name: "millimeter", dim: DimVec::LENGTH, to_si: 0.001 },
    Unit { name: "inch", dim: DimVec::LENGTH, to_si: 0.0254 },
    Unit { name: "foot", dim: DimVec::LENGTH, to_si: 0.3048 },
    Unit { name: "yard", dim: DimVec::LENGTH, to_si: 0.9144 },
    Unit { name: "radian", dim: DimVec::ANGLE, to_si: 1.0 },
    Unit { name: "degree", dim: DimVec::ANGLE, to_si: 0.017453292519943295 },
    Unit { name: "squareMeter", dim: DimVec::AREA, to_si: 1.0 },
    Unit { name: "squareCentimeter", dim: DimVec::AREA, to_si: 0.0001 },
    Unit { name: "squareMillimeter", dim: DimVec::AREA, to_si: 0.000001 },
    Unit { name: "squareInch", dim: DimVec::AREA, to_si: 0.00064516 },
    Unit { name: "squareFoot", dim: DimVec::AREA, to_si: 0.09290304 },
    Unit { name: "squareYard", dim: DimVec::AREA, to_si: 0.83612736 },
    Unit { name: "cubicMeter", dim: DimVec::VOLUME, to_si: 1.0 },
    Unit { name: "cubicCentimeter", dim: DimVec::VOLUME, to_si: 0.000001 },
    Unit { name: "cubicMillimeter", dim: DimVec::VOLUME, to_si: 0.000000001 },
    Unit { name: "cubicInch", dim: DimVec::VOLUME, to_si: 0.000016387064 },
    Unit { name: "cubicFoot", dim: DimVec::VOLUME, to_si: 0.028316846592 },
    Unit { name: "cubicYard", dim: DimVec::VOLUME, to_si: 0.764554857984 },
    Unit { name: "kilogram", dim: DimVec::MASS, to_si: 1.0 },
    Unit { name: "gram", dim: DimVec::MASS, to_si: 0.001 },
    Unit { name: "ounce", dim: DimVec::MASS, to_si: 0.028349523 },
    Unit { name: "pound", dim: DimVec::MASS, to_si: 0.453592368 },
    Unit { name: "second", dim: DimVec::TIME, to_si: 1.0 },
    Unit { name: "newton", dim: DimVec::FORCE, to_si: 1.0 },
    Unit { name: "kilonewton", dim: DimVec::FORCE, to_si: 1000.0 },
    Unit { name: "poundForce", dim: DimVec::FORCE, to_si: 4.4482216152605 },
    Unit { name: "pascal", dim: DimVec::PRESSURE, to_si: 1.0 },
    Unit { name: "kilopascal", dim: DimVec::PRESSURE, to_si: 1000.0 },
    Unit { name: "megapascal", dim: DimVec::PRESSURE, to_si: 1_000_000.0 },
    Unit { name: "gigapascal", dim: DimVec::PRESSURE, to_si: 1_000_000_000.0 },
    Unit { name: "newtonMeter", dim: DimVec::MOMENT, to_si: 1.0 },
    Unit { name: "joule", dim: DimVec::MOMENT, to_si: 1.0 },
    Unit { name: "hertz", dim: DimVec::FREQUENCY, to_si: 1.0 },
];

fn unit(name: &str) -> Option<&'static Unit> {
    UNITS.iter().find(|u| u.name == name)
}

pub fn unit_dim(name: &str) -> Option<DimVec> {
    unit(name).map(|u| u.dim)
}

/// The dimension of the unit constant `name` and its size in the canonical
/// unit of that dimension: the millimeter for a length (`inch` -> 25.4), the
/// SI unit otherwise (`degree` -> 0.01745..). `None` for any other name.
pub fn canonical_unit(name: &str) -> Option<(DimVec, f64)> {
    unit(name).map(|u| (u.dim, if u.dim == DimVec::LENGTH { u.to_si * 1000.0 } else { u.to_si }))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ScalarDim {
    /// Bare FeatureScript `number` (numeric literal, `is number`, `unitless = 1`),
    /// NOT a `ValueWithUnits`.
    BareNumber,
    /// A `ValueWithUnits` with a known physical dimension.
    Quantity(DimVec),
    /// A `ValueWithUnits` whose specific dimension is unknown (e.g. `is ValueWithUnits`).
    AnyQuantity,
}

impl ScalarDim {
    pub fn describe(self) -> &'static str {
        match self {
            ScalarDim::BareNumber => "unitless `number`",
            ScalarDim::Quantity(DimVec::LENGTH) => "length `ValueWithUnits`",
            ScalarDim::Quantity(DimVec::ANGLE) => "angle `ValueWithUnits`",
            ScalarDim::Quantity(DimVec::AREA) => "area `ValueWithUnits`",
            ScalarDim::Quantity(DimVec::VOLUME) => "volume `ValueWithUnits`",
            ScalarDim::Quantity(DimVec::UNITLESS) => "unitless `ValueWithUnits`",
            ScalarDim::Quantity(_) => "`ValueWithUnits`",
            ScalarDim::AnyQuantity => "`ValueWithUnits`",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum VectorDim {
    Uniform(ScalarDim),
    Mixed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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
        "WORLD_ORIGIN" => Some(VectorDim::Uniform(ScalarDim::Quantity(DimVec::LENGTH))),
        _ => None,
    }
}

/// How the dimension of a Standard Library function's result follows from its
/// arguments. Each entry is the function's own definition (`vector.fs`,
/// `units.fs`); a function the Standard Library does not check is not here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultDim {
    /// A vector of the arguments, which must all add up to one dimension
    /// (`vector(x, y)`, `vector(x, y, z)`, `vector([x, y])`).
    VectorOfArguments,
    /// A vector of bare numbers, whatever the arguments: `zeroVector` fills
    /// with `0`, and `normalize` and `perpendicularVector` return "the
    /// (unitless) result".
    UnitlessVector,
    /// What the elements of the first argument are: `norm(v)` is
    /// `sqrt(dot(v, v))`, and `sqrt` halves every exponent.
    ElementOfFirst,
    /// The element dimensions of the first two arguments, multiplied: `dot`
    /// sums their products, `cross` subtracts them and returns a vector of them.
    ProductOfElements { vector: bool },
    /// The element dimension of the first argument, squared (`squaredNorm(v)`
    /// is `dot(v, v)`).
    SquareOfElements,
    /// This dimension, whatever the arguments (`angleBetween`).
    Fixed(ExprDim),
}

/// What a Standard Library function returns, where its definition says.
pub fn std_result_dim(name: &str) -> Option<ResultDim> {
    match name {
        "vector" => Some(ResultDim::VectorOfArguments),
        "zeroVector" | "normalize" | "perpendicularVector" => Some(ResultDim::UnitlessVector),
        "norm" => Some(ResultDim::ElementOfFirst),
        "squaredNorm" => Some(ResultDim::SquareOfElements),
        "dot" => Some(ResultDim::ProductOfElements { vector: false }),
        "cross" => Some(ResultDim::ProductOfElements { vector: true }),
        "angleBetween" => Some(ResultDim::Fixed(ExprDim::Scalar(ScalarDim::Quantity(DimVec::ANGLE)))),
        _ => None,
    }
}

/// Whether a rule reads the element dimension of the first argument, and of the second.
pub fn reads(rule: ResultDim) -> (bool, bool) {
    match rule {
        ResultDim::VectorOfArguments | ResultDim::UnitlessVector | ResultDim::Fixed(_) => (false, false),
        ResultDim::ElementOfFirst | ResultDim::SquareOfElements => (true, false),
        ResultDim::ProductOfElements { .. } => (true, true),
    }
}

/// The dimension a rule gives, from the element dimensions of the arguments
/// it reads ([`reads`]).
pub fn result_dim(rule: ResultDim, first: Option<ScalarDim>, second: Option<ScalarDim>) -> Option<ExprDim> {
    match rule {
        ResultDim::UnitlessVector => Some(ExprDim::Vector(VectorDim::Uniform(ScalarDim::BareNumber))),
        ResultDim::Fixed(dim) => Some(dim),
        ResultDim::ElementOfFirst => first.map(ExprDim::Scalar),
        ResultDim::SquareOfElements => first.and_then(|s| scalar_mul(s, s)).map(ExprDim::Scalar),
        ResultDim::VectorOfArguments => None,
        ResultDim::ProductOfElements { vector } => first.zip(second).and_then(|(a, b)| scalar_mul(a, b)).map(|s| {
            if vector {
                ExprDim::Vector(VectorDim::Uniform(s))
            } else {
                ExprDim::Scalar(s)
            }
        }),
    }
}

/// The dimension of a vector whose elements have these dimensions: uniform
/// when they all add up to one, mixed when two of them do not, unknown when
/// one is not a scalar or when there is none.
pub fn vector_of(items: impl IntoIterator<Item = Option<ExprDim>>) -> Option<VectorDim> {
    let mut combined: Option<ScalarDim> = None;
    let mut all_known = true;
    let mut count = 0usize;
    for item in items {
        count = count.saturating_add(1);
        match item {
            Some(ExprDim::Scalar(s)) => match combined {
                None => combined = Some(s),
                Some(prev) => match scalar_add_compatible(prev, s) {
                    Ok(next) => combined = Some(next),
                    Err(_) => return Some(VectorDim::Mixed),
                },
            },
            _ => all_known = false,
        }
    }
    if count == 0 || !all_known {
        None
    } else {
        combined.map(VectorDim::Uniform)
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
        (ExprDim::Scalar(a), ExprDim::Scalar(b)) => scalar_mul(a, b).map(ExprDim::Scalar),
        (ExprDim::Vector(VectorDim::Uniform(a)), ExprDim::Scalar(b)) | (ExprDim::Scalar(a), ExprDim::Vector(VectorDim::Uniform(b))) => {
            // `vector.fs`: `operator*(vector is Vector, scalar)` scales every element.
            scalar_mul(a, b).map(|s| ExprDim::Vector(VectorDim::Uniform(s)))
        }
        _ => None,
    }
}

pub fn combine_div(lhs: ExprDim, rhs: ExprDim) -> Option<ExprDim> {
    match (lhs, rhs) {
        (ExprDim::Scalar(a), ExprDim::Scalar(b)) => scalar_div(a, b).map(ExprDim::Scalar),
        (ExprDim::Vector(VectorDim::Uniform(a)), ExprDim::Scalar(b)) => {
            // `vector.fs`: `operator/(vector is Vector, scalar)` divides every element.
            scalar_div(a, b).map(|s| ExprDim::Vector(VectorDim::Uniform(s)))
        }
        _ => None,
    }
}

/// The dimension of a product. Two known dimensions multiply their units
/// (`operator*(ValueWithUnits, ValueWithUnits)`, "As a special case, if the
/// product is unitless the result is a scalar `number`"). An unknown one is
/// not resolved: its units may cancel the other's, leaving a plain `number`.
fn scalar_mul(a: ScalarDim, b: ScalarDim) -> Option<ScalarDim> {
    match (a, b) {
        (ScalarDim::BareNumber, other) | (other, ScalarDim::BareNumber) => Some(other),
        (ScalarDim::Quantity(d1), ScalarDim::Quantity(d2)) => Some(product(d1.product(d2)?)),
        _ => None,
    }
}

/// The dimension of a quotient (`operator/(ValueWithUnits, ValueWithUnits)`
/// is `lhs * reciprocal(rhs)`; the other divides the units of the dividend).
/// An unknown dimension stays unknown, as in [`scalar_mul`].
fn scalar_div(a: ScalarDim, b: ScalarDim) -> Option<ScalarDim> {
    match (a, b) {
        (ScalarDim::BareNumber, ScalarDim::BareNumber) => Some(ScalarDim::BareNumber),
        (quantity @ (ScalarDim::Quantity(_) | ScalarDim::AnyQuantity), ScalarDim::BareNumber) => Some(quantity),
        (ScalarDim::Quantity(d1), ScalarDim::Quantity(d2)) => Some(product(d1.quotient(d2)?)),
        _ => None,
    }
}

fn product(dim: DimVec) -> ScalarDim {
    if dim.is_unitless() {
        ScalarDim::BareNumber
    } else {
        ScalarDim::Quantity(dim)
    }
}
