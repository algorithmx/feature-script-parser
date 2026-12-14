// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Guardian tests for physical-dimension algebra (`units.rs`: the exact
//! `DimVec` exponents) and expression unit/vector checking (`mixed-unit-vector`,
//! `unit-dimension-mismatch`).

use fs_analysis::units::{
    combine_add_sub, combine_div, combine_mul, scalar_add_compatible, scalar_const_dim, unit_dim, vector_const_dim, DimVec, ExprDim,
    ScalarDim, VectorDim,
};
use fs_analysis::{analyze, Options};

const STD: &str = "FeatureScript 3132;\nimport(path : \"onshape/std/common.fs\", version : \"3132.0\");\n";

fn rules(src: &str) -> Vec<String> {
    let module = fs_syntax::parse_module(src).unwrap_or_else(|e| panic!("failed to parse:\n{src}\n{e:?}"));
    analyze(&module, &Options::default()).into_iter().map(|f| f.rule.to_string()).collect()
}

#[test]
fn units_algebra_core_contracts() {
    let bare = ExprDim::Scalar(ScalarDim::BareNumber);
    let len = ExprDim::Scalar(ScalarDim::Quantity(DimVec::LENGTH));
    let ang = ExprDim::Scalar(ScalarDim::Quantity(DimVec::ANGLE));
    let area = ExprDim::Scalar(ScalarDim::Quantity(DimVec::AREA));
    let vol = ExprDim::Scalar(ScalarDim::Quantity(DimVec::VOLUME));
    let any_q = ExprDim::Scalar(ScalarDim::AnyQuantity);
    let bare_vec = ExprDim::Vector(VectorDim::Uniform(ScalarDim::BareNumber));
    let len_vec = ExprDim::Vector(VectorDim::Uniform(ScalarDim::Quantity(DimVec::LENGTH)));

    // Scalar constants: `unitless` and `PI` are bare numbers in std `units.fs`.
    assert_eq!(scalar_const_dim("unitless"), Some(ScalarDim::BareNumber));
    assert_eq!(scalar_const_dim("PI"), Some(ScalarDim::BareNumber));
    assert_eq!(scalar_const_dim("millimeter"), Some(ScalarDim::Quantity(DimVec::LENGTH)));
    assert_eq!(scalar_const_dim("degree"), Some(ScalarDim::Quantity(DimVec::ANGLE)));
    assert_eq!(vector_const_dim("X_DIRECTION"), Some(VectorDim::Uniform(ScalarDim::BareNumber)));
    assert_eq!(vector_const_dim("WORLD_ORIGIN"), Some(VectorDim::Uniform(ScalarDim::Quantity(DimVec::LENGTH))));

    // Multiplication / division dimension propagation.
    assert_eq!(combine_mul(bare, len), Some(len));
    assert_eq!(combine_mul(len, len), Some(area));
    assert_eq!(combine_mul(len, area), Some(vol));
    assert_eq!(combine_mul(bare_vec, len), Some(len_vec));
    assert_eq!(combine_mul(len, bare_vec), Some(len_vec));
    assert_eq!(combine_div(len, len), Some(bare));
    assert_eq!(combine_div(area, len), Some(len));
    assert_eq!(combine_div(vol, area), Some(len));
    assert_eq!(combine_div(vol, len), Some(area));
    assert_eq!(combine_div(len_vec, len), Some(bare_vec));
    assert_eq!(combine_div(len_vec, bare), Some(len_vec));

    // Addition / subtraction compatibility.
    assert_eq!(scalar_add_compatible(ScalarDim::Quantity(DimVec::LENGTH), ScalarDim::AnyQuantity), Ok(ScalarDim::Quantity(DimVec::LENGTH)));
    assert!(scalar_add_compatible(ScalarDim::BareNumber, ScalarDim::Quantity(DimVec::LENGTH)).is_err());
    assert!(scalar_add_compatible(ScalarDim::BareNumber, ScalarDim::AnyQuantity).is_err());
    assert!(scalar_add_compatible(ScalarDim::Quantity(DimVec::LENGTH), ScalarDim::Quantity(DimVec::ANGLE)).is_err());
    assert!(combine_add_sub(bare_vec, len_vec).is_err());
    assert_eq!(combine_add_sub(len_vec, len_vec), Ok(Some(len_vec)));
    assert_eq!(combine_add_sub(any_q, len), Ok(Some(len)));
    assert!(combine_add_sub(ang, len).is_err());
}

#[test]
fn mixed_unit_vector_covers_call_array_cast_and_namespaced_forms() {
    let src = r#"FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");
Std::import(path : "onshape/std/common.fs", version : "3132.0");

export function badForms(y0 is ValueWithUnits)
{
    const a = vector(0, y0);
    const b = vector([0, 5 * millimeter]);
    const c = [1 * millimeter, 2 * degree] as Vector;
    const d = Std::vector(0, 1 * inch, 0);
    return [a, b, c, d];
}
"#;
    let hits: Vec<_> = rules(src).into_iter().filter(|r| r == "mixed-unit-vector").collect();
    assert_eq!(hits.len(), 4, "expected 4 mixed-unit-vector findings, got {:?}", rules(src));
}

#[test]
fn unit_dimension_mismatch_covers_sub_pipes_std_helpers_and_const_propagation() {
    let src = format!(
        r#"{STD}
const BASE_LEN = -2 * millimeter;
const OFFSET_VEC = -(vector(1, 2, 3) * millimeter);

export function badOps(v is Vector, q is ValueWithUnits)
{{
    const a = BASE_LEN - 1;
    const b = WORLD_ORIGIN + X_DIRECTION;
    const c = OFFSET_VEC - zeroVector(3);
    const d = (vector(1, 2, 3) * millimeter)->norm() + 5;
    const e = v->normalize() + WORLD_ORIGIN;
    const f = angleBetween(X_DIRECTION, Y_DIRECTION) + 1 * millimeter;
    var acc is ValueWithUnits = q;
    acc -= 3;
    return [a, b, c, d, e, f, acc];
}}
"#
    );
    let hits: Vec<_> = rules(&src).into_iter().filter(|r| r == "unit-dimension-mismatch").collect();
    assert_eq!(hits.len(), 7, "expected 7 unit-dimension-mismatch findings, got {:?}", rules(&src));
}

#[test]
fn valid_unit_expressions_and_local_shadowing_stay_clean() {
    let src = format!(
        r#"{STD}
const SCALE = 2;
const ORIGIN = vector(0, -8.5) * millimeter;

export function cleanMath(len is ValueWithUnits)
{{
    const a = (SCALE * millimeter) * vector(1, 2);
    const b = ORIGIN - a;
    const c = (10 * millimeter) / (2 * inch) + 1 + unitless + PI;
    const d = (4 * millimeter * 5 * millimeter) / (2 * meter) + len;
    const e = WORLD_ORIGIN + X_DIRECTION * (5 * millimeter);
    const f = (vector(3, 4) * millimeter)->norm() + 1 * inch;
    const g = angleBetween(X_DIRECTION, Y_DIRECTION) + 15 * degree;
    const h = vector(0 * millimeter, -len, 0 * inch);
    return [b, c, d, e, f, g, h];
}}

export function shadowedNames()
{{
    const millimeter = 10;
    const x = millimeter + 1;
    const vector = function(a, b) {{ return [a, b]; }};
    const y = vector(0, 1 * meter);
    return [x, y];
}}
"#
    );
    let got = rules(&src);
    assert!(got.is_empty(), "expected clean math & shadowed names, got {got:?}");
}

#[test]
fn cyclic_global_constants_do_not_overflow_dim_inference() {
    let src = format!(
        r#"{STD}
const A = B + 1;
const B = A + 1;
export function f() {{ return A + B; }}
"#
    );
    let got = rules(&src);
    assert!(!got.iter().any(|r| r == "unit-dimension-mismatch" || r == "mixed-unit-vector"), "{got:?}");
}

fn findings(src: &str) -> Vec<fs_analysis::Finding> {
    let module = fs_syntax::parse_module(src).unwrap_or_else(|e| panic!("failed to parse:\n{src}\n{e:?}"));
    let mut found = analyze(&module, &Options::default());
    found.sort_by_key(|f| f.span.start);
    found
}

#[test]
fn dim_vec_keeps_every_dimension_exact_in_four_bytes() {
    assert_eq!(std::mem::size_of::<DimVec>(), 4);

    // The units the former `Dim::Other` could not tell apart.
    assert_eq!(unit_dim("kilogram"), Some(DimVec::MASS));
    assert_eq!(unit_dim("gram"), Some(DimVec::MASS));
    assert_eq!(unit_dim("second"), Some(DimVec::TIME));
    assert_eq!(unit_dim("newton"), Some(DimVec::FORCE));
    assert_eq!(unit_dim("poundForce"), Some(DimVec::FORCE));
    assert_eq!(unit_dim("pascal"), Some(DimVec::PRESSURE));
    assert_eq!(unit_dim("gigapascal"), Some(DimVec::PRESSURE));
    assert_eq!(unit_dim("newtonMeter"), Some(DimVec::MOMENT));
    assert_eq!(unit_dim("joule"), Some(DimVec::MOMENT));
    assert_eq!(unit_dim("hertz"), Some(DimVec::FREQUENCY));

    // A base dimension keeps its name; a derived one is its base dimensions as a product.
    assert_eq!(DimVec::LENGTH.name(), "length");
    assert_eq!(DimVec::MASS.name(), "mass");
    assert_eq!(DimVec::FORCE.to_string(), "mass·length·time^-2");
    assert_eq!(DimVec::PRESSURE.to_string(), "mass·length^-1·time^-2");
    assert_eq!(DimVec::FREQUENCY.to_string(), "time^-1");

    // Every unit carries its size in the canonical unit of its dimension (the millimeter for a
    // length): the one table the constant folder, and through it the 2D pass, reads.
    let mm = |name| fs_analysis::units::canonical_unit(name).filter(|(dim, _)| *dim == DimVec::LENGTH).map(|(_, size)| size);
    assert_eq!(mm("millimeter"), Some(1.0));
    assert_eq!(mm("inch"), Some(25.4));
    assert_eq!(mm("foot"), Some(304.8));
    assert_eq!(mm("yard"), Some(914.4));
    assert_eq!(mm("degree"), None);
    assert_eq!(fs_analysis::units::canonical_unit("degree"), Some((DimVec::ANGLE, std::f64::consts::PI / 180.0)));
    assert_eq!(fs_analysis::units::canonical_unit("radian"), Some((DimVec::ANGLE, 1.0)));
}

#[test]
fn products_and_quotients_add_and_subtract_the_exponents() {
    let q = |d| ExprDim::Scalar(ScalarDim::Quantity(d));
    let bare = ExprDim::Scalar(ScalarDim::BareNumber);
    let velocity = DimVec { length: 1, angle: 0, mass: 0, time: -1 };

    assert_eq!(combine_div(q(DimVec::LENGTH), q(DimVec::TIME)), Some(q(velocity)));
    assert_eq!(combine_mul(q(velocity), q(DimVec::TIME)), Some(q(DimVec::LENGTH)));
    assert_eq!(combine_mul(q(DimVec::FORCE), q(DimVec::LENGTH)), Some(q(DimVec::MOMENT)));
    assert_eq!(combine_div(q(DimVec::MOMENT), q(DimVec::LENGTH)), Some(q(DimVec::FORCE)));
    assert_eq!(combine_div(q(DimVec::MASS), q(DimVec::VOLUME)), Some(q(DimVec { length: -3, angle: 0, mass: 1, time: 0 })));
    // The same rules, element-wise.
    let vec = |s| ExprDim::Vector(VectorDim::Uniform(s));
    assert_eq!(combine_div(vec(ScalarDim::Quantity(DimVec::LENGTH)), q(DimVec::TIME)), Some(vec(ScalarDim::Quantity(velocity))));
    assert_eq!(combine_div(vec(ScalarDim::Quantity(DimVec::TIME)), q(DimVec::TIME)), Some(vec(ScalarDim::BareNumber)));

    // Units that cancel leave a plain `number`, as `unitProduct` does in `units.fs`.
    assert_eq!(combine_mul(q(DimVec::TIME), q(DimVec::FREQUENCY)), Some(bare));
    assert_eq!(combine_div(q(DimVec::MASS), q(DimVec::MASS)), Some(bare));

    // An unknown dimension is not guessed: its units may cancel the other's.
    let any = ExprDim::Scalar(ScalarDim::AnyQuantity);
    assert_eq!(combine_mul(any, q(DimVec::LENGTH)), None);
    assert_eq!(combine_div(q(DimVec::LENGTH), any), None);
    assert_eq!(combine_div(bare, q(DimVec::LENGTH)), None);

    // An exponent that would not fit is not wrapped.
    assert_eq!(DimVec { length: 127, angle: 0, mass: 0, time: 0 }.product(DimVec::LENGTH), None);
    assert_eq!(DimVec { length: -128, angle: 0, mass: 0, time: 0 }.quotient(DimVec::LENGTH), None);
}

#[test]
fn unit_dimension_mismatch_separates_mass_time_force_and_pressure() {
    // `units.fs`: `operator+` has `precondition lhs.unit == rhs.unit`, so each
    // of a, b and f throws when the feature regenerates; c, d, e and g add.
    let src = format!(
        r#"{STD}
export function mixedUnits(load is ValueWithUnits)
{{
    const a = 1 * kilogram + 1 * second;
    const b = 1 * newton + 1 * pascal;
    const c = 1 * kilogram + 500 * gram;
    const d = 3 * newtonMeter + 2 * joule;
    const e = (2 * meter) / (1 * second) + 1 * meter / second;
    const f = 9.81 * meter / second / second + 5;
    const g = 1 * kilogram / (1 * meter) + load;
    return [a, b, c, d, e, f, g];
}}
"#
    );
    let hits: Vec<_> = findings(&src).into_iter().filter(|f| f.rule == "unit-dimension-mismatch").collect();
    let messages: Vec<&str> = hits.iter().map(|f| f.message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "cannot add or subtract incompatible unit dimensions `mass` and `time`",
            "cannot add or subtract incompatible unit dimensions `mass·length·time^-2` and `mass·length^-1·time^-2`",
            "cannot mix unitless `number` with `ValueWithUnits` (no `(number, ValueWithUnits)` operator exists; multiply the unitless number by a unit such as `millimeter`)",
        ],
        "{messages:?}"
    );
}
