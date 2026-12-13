// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Guardian tests for physical-dimension algebra (`units.rs`) and expression
//! unit/vector checking (`mixed-unit-vector`, `unit-dimension-mismatch`).
//!
//! Pins stable behavioral contracts ahead of the `DimVec` and unified
//! `StaticType` refactors without over-constraining private implementation
//! details.

use fs_analysis::units::{
    combine_add_sub, combine_div, combine_mul, scalar_add_compatible, scalar_const_dim, vector_const_dim, Dim, ExprDim, ScalarDim,
    VectorDim,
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
    let len = ExprDim::Scalar(ScalarDim::Quantity(Dim::Length));
    let ang = ExprDim::Scalar(ScalarDim::Quantity(Dim::Angle));
    let area = ExprDim::Scalar(ScalarDim::Quantity(Dim::Area));
    let vol = ExprDim::Scalar(ScalarDim::Quantity(Dim::Volume));
    let any_q = ExprDim::Scalar(ScalarDim::AnyQuantity);
    let bare_vec = ExprDim::Vector(VectorDim::Uniform(ScalarDim::BareNumber));
    let len_vec = ExprDim::Vector(VectorDim::Uniform(ScalarDim::Quantity(Dim::Length)));

    // Scalar constants: `unitless` and `PI` are bare numbers in std `units.fs`.
    assert_eq!(scalar_const_dim("unitless"), Some(ScalarDim::BareNumber));
    assert_eq!(scalar_const_dim("PI"), Some(ScalarDim::BareNumber));
    assert_eq!(scalar_const_dim("millimeter"), Some(ScalarDim::Quantity(Dim::Length)));
    assert_eq!(scalar_const_dim("degree"), Some(ScalarDim::Quantity(Dim::Angle)));
    assert_eq!(vector_const_dim("X_DIRECTION"), Some(VectorDim::Uniform(ScalarDim::BareNumber)));
    assert_eq!(vector_const_dim("WORLD_ORIGIN"), Some(VectorDim::Uniform(ScalarDim::Quantity(Dim::Length))));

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
    assert_eq!(scalar_add_compatible(ScalarDim::Quantity(Dim::Length), ScalarDim::AnyQuantity), Ok(ScalarDim::Quantity(Dim::Length)));
    assert!(scalar_add_compatible(ScalarDim::BareNumber, ScalarDim::Quantity(Dim::Length)).is_err());
    assert!(scalar_add_compatible(ScalarDim::BareNumber, ScalarDim::AnyQuantity).is_err());
    assert!(scalar_add_compatible(ScalarDim::Quantity(Dim::Length), ScalarDim::Quantity(Dim::Angle)).is_err());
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
