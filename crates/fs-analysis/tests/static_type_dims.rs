// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Guardian tests of the unified static type (refactor phase 2, layers 2.2 and
//! 2.3): one walk gives an expression both its type and its physical
//! dimension, so arithmetic, indexing, variables, feature parameters and the
//! functions of the module are checked where each used to be blind.

use fs_analysis::{analyze, Options};

const STD: &str = "FeatureScript 3132;\nimport(path : \"onshape/std/common.fs\", version : \"3132.0\");\n";

/// The findings of the two unit rules and the three type rules, in source order.
fn hits(src: &str) -> Vec<(&'static str, String)> {
    let module = fs_syntax::parse_module(src).unwrap_or_else(|e| panic!("failed to parse:\n{src}\n{e:?}"));
    analyze(&module, &Options::default())
        .into_iter()
        .filter(|f| {
            matches!(
                f.rule,
                "unit-dimension-mismatch" | "mixed-unit-vector" | "call-argument-type" | "return-type-mismatch" | "definition-field-type"
            )
        })
        .map(|f| (f.rule, f.message))
        .collect()
}

fn rules(src: &str) -> Vec<&'static str> {
    hits(src).into_iter().map(|(rule, _)| rule).collect()
}

#[test]
fn arithmetic_has_a_type_for_arguments_and_returns() {
    let src = format!(
        r#"{STD}
export function square(x is number) returns number {{ return x * x; }}
export function needLength(x is ValueWithUnits) returns ValueWithUnits {{ return x + 0 * millimeter; }}
export function typed() returns number
{{
    square(0 * millimeter);
    needLength(2 + 3);
    return 0 * millimeter;
}}
export function fine() returns number
{{
    square(2 + 3 * 4);
    needLength(2 * meter - 500 * millimeter);
    needLength(-(1 * inch));
    return (10 * millimeter) / (2 * millimeter);
}}
"#
    );
    assert_eq!(rules(&src), ["call-argument-type", "call-argument-type", "return-type-mismatch"], "{:?}", hits(&src));
}

#[test]
fn a_function_of_the_module_gives_its_call_its_declared_type_and_returned_dimension() {
    let src = format!(
        r#"{STD}
function len() returns number {{ return 5; }}
function sizeOf() {{ return 5 * millimeter; }}
function needNumber(x is number) {{ return x; }}
export function useIt(c is boolean)
{{
    needNumber(len() + 1);
    const a = len() + 1 * millimeter;
    const b = sizeOf() + 1;
    const c = c ? 0 * millimeter : 1 * meter;
    const d = c + 1;
    const e = c ? 0 * millimeter : 1;
    needNumber(c ? len() : 2);
    const f = e + 1;
}}
export function returnsIt(c is boolean) returns number
{{
    return c ? 0 * millimeter : 1 * meter;
}}
"#
    );
    let found = hits(&src);
    // a, b, d and the return: e joins two dimensions, so nothing is known of it.
    assert_eq!(
        rules(&src),
        ["unit-dimension-mismatch", "unit-dimension-mismatch", "unit-dimension-mismatch", "return-type-mismatch"],
        "{found:?}"
    );
}

#[test]
fn an_element_of_a_uniform_vector_keeps_its_dimension() {
    let src = format!(
        r#"{STD}
export function elements(v is Vector, i is number)
{{
    const a = WORLD_ORIGIN[0] + 1;
    const b = X_DIRECTION[1] + 1 * millimeter;
    const c = WORLD_ORIGIN[0] + WORLD_ORIGIN[1];
    const d = X_DIRECTION[i] + 1;
    const e = v[0] + 1;
    const f = (vector(1, 2) * meter)[1] - 1 * centimeter;
}}
"#
    );
    assert_eq!(rules(&src), ["unit-dimension-mismatch", "unit-dimension-mismatch"], "{:?}", hits(&src));
}

#[test]
fn a_variable_keeps_the_dimension_its_last_assignment_gave_it() {
    let straight = format!(
        r#"{STD}
export function straightLine(n is number)
{{
    var x = 0 * millimeter;
    var y = x + 1;
    var z = 5;
    z = 0 * millimeter;
    const a = z + 1;
    var w = 0 * millimeter;
    w += 1;
    w = 1 * meter;
    const b = w + 1 * centimeter;
    var u = 5;
    u = u + 1;
    const c = u + 1 * millimeter;
    return [y, a, b, c];
}}
"#
    );
    // y, a, w and c: each adds a bare number to a length, or the reverse.
    assert_eq!(rules(&straight), ["unit-dimension-mismatch"; 4], "{:?}", hits(&straight));
}

#[test]
fn what_may_change_between_the_declaration_and_the_read_is_unknown() {
    let src = format!(
        r#"{STD}
const OFFSET = vector(0, 0, 0);
export function reassigned(n is number)
{{
    var x = 0 * millimeter;
    x = 5;
    const a = x + 1;
    var y = 5;
    y = 0 * millimeter;
    const b = y + 1 * meter;
    return [a, b];
}}
export function throughBranch(c is boolean)
{{
    var x = 0 * millimeter;
    if (c) {{ x = 5; }}
    const a = x + 1;
    var y = 0 * millimeter;
    if (c) {{ y = 5; }} else {{ y = 6; }}
    const b = y + 1;
    return [a, b];
}}
export function throughLoop(n is number, c is boolean)
{{
    var x = 0 * millimeter;
    for (var i = 0; i < n; i += 1)
    {{
        if (i > 0) {{ x = 5; }}
    }}
    const a = x + 1;
    var y = 5;
    while (c) {{ y = 0 * millimeter; }}
    const b = y + 1;
    var z = 0 * millimeter;
    try {{ z = fUnknown(); }} catch (e) {{ z = 5; }}
    const d = z + 1;
    return [a, b, d];
}}
export function throughClosure()
{{
    var x = 0 * millimeter;
    const setter = function() {{ x = 5; }};
    const a = x + 1 * millimeter;
    // `setter` may run before a nested function does: what `x` is there is not known.
    const later = function() {{ return x + 1 * millimeter; }};
    var y = 5;
    const getter = function() {{ return y + 1; }};
    return [a, later, getter, setter];
}}
export function partReplaced()
{{
    var v = vector(0, 0, 0) * millimeter;
    v[0] = 5;
    const a = v + WORLD_ORIGIN;
    var w = vector(0, 0, 0) * millimeter;
    const i = 1;
    const b = w[i] + w[0];
    const arr = [1, 2];
    var q;
    for (q in arr) {{ println(q); }}
    const c = q + 1 * millimeter;
    return [a, b, c];
}}
"#
    );
    assert!(hits(&src).is_empty(), "{:?}", hits(&src));
}

#[test]
fn a_nested_function_reads_what_a_never_assigned_variable_always_holds() {
    let src = format!(
        r#"{STD}
export function readers()
{{
    var y = 5;
    var z = 0 * millimeter;
    const length = y + 1 * millimeter;
    const bare = z + 1;
    const getter = function() {{ return y + 1 * millimeter; }};
    const other = function() {{ return z + 1; }};
    return [getter, other, length, bare];
}}
"#
    );
    // `y` is always a bare number and `z` always a length, wherever they are read.
    assert_eq!(rules(&src), ["unit-dimension-mismatch"; 4], "{:?}", hits(&src));
}

const WALL_FEATURE: &str = r#"FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");
annotation { "Feature Type Name" : "Walled" }
export const walled = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        isLength(definition.wall, POSITIVE_BOUNDS);
        isAngle(definition.tilt, ANGLE_BOUNDS);
        isInteger(definition.count, WHOLE_NUMBER_BOUNDS);
        definition.label is string;
    }
    {
        const a = definition.wall + 5;
        const b = definition.wall + 1 * meter;
        const c = definition.tilt + definition.wall;
        const d = definition.count + 1;
        const e = definition.label + 1;
        const f = definition.unknown + 5;
        return [a, b, c, d, e, f];
    });
"#;

#[test]
fn a_feature_parameter_is_what_its_precondition_established() {
    assert_eq!(rules(WALL_FEATURE), ["unit-dimension-mismatch", "unit-dimension-mismatch"], "{:?}", hits(WALL_FEATURE));
    // A parameter specified only under a condition is not established for the body:
    // `extra` is a length only when `count > 1`, so the sum with it may well run.
    let conditional = WALL_FEATURE
        .replace("definition.label is string;", "if (definition.count > 1) { isLength(definition.extra, POSITIVE_BOUNDS); }")
        .replace("const f = definition.unknown + 5;", "const f = definition.extra + 5 * millimeter;");
    assert_eq!(rules(&conditional), ["unit-dimension-mismatch", "unit-dimension-mismatch"], "{:?}", hits(&conditional));
}

#[test]
fn a_parameter_specified_under_a_condition_establishes_nothing() {
    let src = WALL_FEATURE.replace(
        "definition.label is string;",
        "if (definition.count > 1) { isLength(definition.extra, POSITIVE_BOUNDS); } const e = definition.extra + 5 * millimeter;",
    );
    assert_eq!(rules(&src), ["unit-dimension-mismatch", "unit-dimension-mismatch"], "{:?}", hits(&src));
}

const EXTRUDE_HELPERS: &str = r#"FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// Its body adds the vectors it is given as `offset` and `origin`.
function INDEX_extrude(context is Context, solidId is Id, offset is Vector, origin is Vector, points is array, depth is ValueWithUnits)
{
    const profileId = solidId + "profile";
    INDEX_sketch(context, profileId, plane(origin + offset, Z_DIRECTION, X_DIRECTION), points);
    opExtrude(context, solidId, {
            "entities" : qSketchRegion(profileId, true),
            "direction" : Z_DIRECTION,
            "endBound" : BoundingType.BLIND,
            "endDepth" : depth
    });
}
function INDEX_extrudeXZ(context is Context, solidId is Id, offset is Vector, y0 is ValueWithUnits, points is array)
{
    INDEX_extrude(context, solidId, offset, vector(0 * millimeter, y0, 0 * millimeter), points, y0);
}
// Its body adds a length to its first argument: whatever is passed there must be one.
function INDEX_pad(amount, times is number)
{
    return amount + times * millimeter;
}
const OFFSET = vector(0, 0, 0) * millimeter;
"#;

#[test]
fn a_call_whose_arguments_make_a_helpers_sums_fail_is_reported_at_the_call() {
    let src = format!(
        "{EXTRUDE_HELPERS}
export function user(context is Context, id is Id, unitless is Vector)
{{
    INDEX_extrude(context, id, vector(0, 0, 0), WORLD_ORIGIN, [], 5 * millimeter);
    INDEX_extrude(context, id, X_DIRECTION, vector(0, 0, 0) * meter, [], 5 * millimeter);
    INDEX_extrudeXZ(context, id, vector(0, 0, 0), 0.75 * millimeter, []);
    INDEX_pad(5, 1);
    INDEX_extrude(context, id, vector(0, 0, 0) * millimeter, WORLD_ORIGIN, [], 5 * millimeter);
    INDEX_extrude(context, id, OFFSET, WORLD_ORIGIN, [], 5 * millimeter);
    INDEX_extrude(context, id, unitless, WORLD_ORIGIN, [], 5 * millimeter);
    INDEX_extrudeXZ(context, id, OFFSET, 0.75 * millimeter, []);
    INDEX_pad(OFFSET[0], 1);
}}
"
    );
    let found = hits(&src);
    assert_eq!(rules(&src), ["mixed-unit-vector", "mixed-unit-vector", "mixed-unit-vector", "unit-dimension-mismatch"], "{found:?}");
    for found in &found[..2] {
        assert!(found.1.contains("`INDEX_extrude`") && found.1.contains("arguments 3 (`offset`) and 4 (`origin`)"), "{}", found.1);
    }
    assert!(found[2].1.contains("`INDEX_extrudeXZ`") && found[2].1.contains("argument 3 (`offset`)"), "{}", found[2].1);
    assert!(found[3].1.contains("`INDEX_pad`") && found[3].1.contains("argument 1 (`amount`)"), "{}", found[3].1);
}

#[test]
fn a_requirement_that_may_not_run_is_not_one() {
    let src = format!(
        r#"{EXTRUDE_HELPERS}
function guarded(context is Context, id is Id, offset is Vector, origin is Vector, c is boolean)
{{
    if (c)
    {{
        INDEX_sketch(context, id, plane(origin + offset, Z_DIRECTION, X_DIRECTION), []);
    }}
    const safe = try(origin + offset);
    const lazy = c && size(plane(origin + offset, Z_DIRECTION, X_DIRECTION).origin) > 0;
    const picked = c ? origin + offset : origin;
    return [safe, lazy, picked];
}}
function early(context is Context, id is Id, offset is Vector, origin is Vector, c is boolean)
{{
    if (c) {{ return; }}
    INDEX_sketch(context, id, plane(origin + offset, Z_DIRECTION, X_DIRECTION), []);
}}
function afterTheBranch(context is Context, id is Id, offset is Vector, origin is Vector, c is boolean)
{{
    if (c) {{ println("x"); }}
    INDEX_sketch(context, id, plane(origin + offset, Z_DIRECTION, X_DIRECTION), []);
}}
function inALoop(context is Context, id is Id, offset is Vector, origin is Vector)
{{
    for (var i = 0; i < 3; i += 1)
    {{
        INDEX_sketch(context, id, plane(origin + offset, Z_DIRECTION, X_DIRECTION), []);
    }}
}}
export function user(context is Context, id is Id)
{{
    guarded(context, id, vector(0, 0, 0), WORLD_ORIGIN, true);
    early(context, id, vector(0, 0, 0), WORLD_ORIGIN, true);
    inALoop(context, id, vector(0, 0, 0), WORLD_ORIGIN);
    afterTheBranch(context, id, vector(0, 0, 0), WORLD_ORIGIN, true);
}}
"#
    );
    // Only the last: its sum runs whatever the branch does. A loop may not run at all,
    // a branch may not be taken, and the other three follow a branch that may return.
    assert_eq!(rules(&src), ["mixed-unit-vector"], "{:?}", hits(&src));
}

#[test]
fn a_helper_the_analysis_cannot_settle_requirements_nothing() {
    let src = format!(
        r#"{EXTRUDE_HELPERS}
function down(context is Context, id is Id, offset is Vector, origin is Vector, n is number)
{{
    if (n > 0) {{ return down(context, id, origin, offset, n - 1); }}
    return INDEX_sketch(context, id, plane(origin + offset, Z_DIRECTION, X_DIRECTION), []);
}}
function either(offset is Vector, origin is Vector, c is boolean)
{{
    return c ? origin + offset : origin;
}}
function width(w) {{ return w + 1 * millimeter; }}
function width(w is string) {{ return w ~ "mm"; }}
function opaque(offset is Vector, origin is Vector, other) {{ return origin + other; }}
function scaled(v is Vector, k) {{ return v * k + WORLD_ORIGIN; }}
export function user(context is Context, id is Id, c is boolean)
{{
    down(context, id, vector(0, 0, 0), WORLD_ORIGIN, 2);
    either(vector(0, 0, 0), WORLD_ORIGIN, c);
    width(vector(0, 0, 0));
    opaque(vector(0, 0, 0), WORLD_ORIGIN, id);
    scaled(vector(0, 0, 0), 2);
}}
"#
    );
    // Recursion through a branch, a conditional sum, an overload that takes the call,
    // a sum with a value of unknown dimension, and a product (which never fails).
    assert!(hits(&src).is_empty(), "{:?}", hits(&src));
}

#[test]
fn the_dimensions_of_the_vector_functions_follow_their_definitions() {
    let src = format!(
        r#"{STD}
export function vectorMath()
{{
    const m = vector(1, 2, 3) * meter;
    const a = dot(m, m) + 1 * millimeter;
    const b = cross(X_DIRECTION, Y_DIRECTION) + WORLD_ORIGIN;
    const c = perpendicularVector(m * 1) + WORLD_ORIGIN;
    const d = m->norm() + 1;
    const e = dot(m, X_DIRECTION) + 1 * meter;
    const f = m->squaredNorm() + 1 * squareMeter;
    const g = zeroVector(3) + perpendicularVector(m);
    const h = squaredNorm(X_DIRECTION) + 1;
    const i = dot(m, m) + 1 * squareMeter;
    const j = cross(m, X_DIRECTION) + WORLD_ORIGIN;
    const k = cross(X_DIRECTION, Y_DIRECTION) + perpendicularVector(m);
}}
"#
    );
    // a (an area added to a length), b and c (unitless vectors added to a length one), d (a length added to a bare number).
    assert_eq!(rules(&src), ["unit-dimension-mismatch"; 4], "{:?}", hits(&src));
}

#[test]
fn a_branch_does_not_see_what_its_sibling_assigned() {
    let src = format!(
        r#"{STD}
export function siblings(c is boolean)
{{
    var x = 0 * millimeter;
    if (c) {{ x = 5; }} else {{ x += 1; }}
    var y = 0 * millimeter;
    if (c) {{ y = 5; }}
    if (!c) {{ y += 1; }}
    var z = 0 * millimeter;
    try {{ fUnknown(); z = 5; }} catch (e) {{ const a = z + 1 * millimeter; }}
    return x + y + z;
}}
"#
    );
    // In the `else` branch `x` is still a length. After a branch, `y` may be either. In the
    // `catch`, `z` is still a length when `fUnknown` threw before the assignment.
    assert_eq!(rules(&src), ["unit-dimension-mismatch"], "{:?}", hits(&src));
}

#[test]
fn a_definition_field_is_checked_against_its_documented_type_for_a_literal_value() {
    let src = format!(
        r#"{STD}
export function fields(context is Context, id is Id)
{{
    opExtrude(context, id + "literal", {{
            "entities" : qCreatedBy(id + "body", EntityType.BODY),
            "direction" : Z_DIRECTION,
            "endBound" : BoundingType.BLIND,
            "endDepth" : 10
    }});
    opExtrude(context, id + "computed", {{
            "entities" : qCreatedBy(id + "body", EntityType.BODY),
            "direction" : Z_DIRECTION,
            "endBound" : BoundingType.BLIND,
            "endDepth" : 10 / 4
    }});
    opRevolve(context, id + "fullTurn", {{
            "entities" : qCreatedBy(id + "body", EntityType.BODY),
            "axis" : line(vector(0, 0, 0) * millimeter, vector(0, 0, 1)),
            "angleForward" : 2 * PI
    }});
}}
"#
    );
    // The rule reads literal values, as its registry entry says. A number the code computes is
    // left alone: the kernel takes `opRevolve`'s `angleForward` as the bare `2 * PI` (the
    // Standard Library passes it so) where the field is documented `ValueWithUnits`.
    assert_eq!(rules(&src), ["definition-field-type"], "{:?}", hits(&src));
}

const OVERLOADED: &str = r#"FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// Two overloads of one name, as many parameters each; the first that matches runs, so a
// quantity never reaches the second, the only one whose body requires something of it.
function need(x is map) { return x; }
function need(x) { return x + 1 * second; }
// The first overload adds its two arguments; the second only returns the first.
function both(x is Vector, y is Vector) { return x + y; }
function both(x is ValueWithUnits, y is ValueWithUnits) { return x; }
// Every overload adds a length vector to its first argument.
function each(x is Vector, n is number) { return x + vector(0 * millimeter, 0 * millimeter, 0 * millimeter); }
function each(x is Vector, n is string) { return x - vector(0 * millimeter, 0 * millimeter, 0 * millimeter); }
// What a wrapper requires is what every overload of the name requires.
function wrapNeed(p) { return need(p); }
function wrapBoth(p, q) { return both(p, q); }
function wrapEach(p) { return each(p, 1); }
"#;

#[test]
fn a_wrapper_requires_what_every_overload_of_the_name_requires() {
    // A quantity is a map, so the first overload of `need` runs and the body of the second never sees it.
    let different = format!("{OVERLOADED}\nexport function user() {{ return wrapNeed(5 * meter); }}\n");
    assert!(hits(&different).is_empty(), "{:?}", hits(&different));
    // Only the overload that is not called adds the two arguments.
    let pair = format!("{OVERLOADED}\nexport function user() {{ return wrapBoth(1 * meter, 1 * second); }}\n");
    assert!(hits(&pair).is_empty(), "{:?}", hits(&pair));
    // Where every overload adds the length, so does the wrapper.
    let same = format!("{OVERLOADED}\nexport function user() {{ return wrapEach(vector(1, 2, 3)); }}\n");
    let found = hits(&same);
    assert_eq!(rules(&same), ["mixed-unit-vector"], "{found:?}");
    assert!(found[0].1.contains("`wrapEach`") && found[0].1.contains("argument 1 (`p`)"), "{}", found[0].1);
}

#[test]
fn a_vector_is_not_added_to_or_subtracted_from_a_scalar() {
    let src = format!(
        r#"{STD}
// Its body adds its two arguments: what it is given must be two vectors or two scalars.
function join(p, q) {{ return p + q; }}
export function sums(v is Vector, q is ValueWithUnits, n is number)
{{
    const a = vector(1, 2, 3) * meter + 10 * millimeter;
    const b = 10 * millimeter + vector(1, 2, 3) * meter;
    const c = vector(1, 2, 3) - 10 * millimeter;
    const d = WORLD_ORIGIN + 1;
    const e = v - q;
    const f = n + v;
    var g = vector(1, 2, 3) * meter;
    g += 5 * millimeter;
    var h = vector(1, 2, 3);
    h -= 1;
    const i = join(v, 5 * millimeter);
    // Two vectors, a vector and its scale. A `var` holds a dimension and no type, so a `var`
    // set from a vector only a declaration typed is not read.
    const ok1 = vector(1, 2, 3) * meter + vector(0, 0, 1) * meter;
    const ok2 = vector(1, 2, 3) * meter * 2;
    const ok3 = v + v;
    const ok4 = q + n * meter;
    return [a, b, c, d, e, f, g, h, i, ok1, ok2, ok3, ok4];
}}
"#
    );
    let found = hits(&src);
    let lines: Vec<&str> = found.iter().map(|(rule, _)| *rule).collect();
    assert_eq!(lines, ["unit-dimension-mismatch"; 9], "{found:#?}");
    assert!(
        found[0].1.contains("a `Vector` and length `ValueWithUnits`")
            && found[0].1.contains("no `(Vector, ValueWithUnits)` operator exists"),
        "{}",
        found[0].1
    );
    assert!(
        found[1].1.contains("length `ValueWithUnits` and a `Vector`")
            && found[1].1.contains("no `(ValueWithUnits, Vector)` operator exists"),
        "{}",
        found[1].1
    );
    assert!(
        found[3].1.contains("a `Vector` and unitless `number`") && found[3].1.contains("no `(Vector, number)` operator exists"),
        "{}",
        found[3].1
    );
    assert!(
        found[8].1.contains("arguments 1 (`p`) and 2 (`q`) of `join`") && found[8].1.contains("a `Vector` and length `ValueWithUnits`"),
        "{}",
        found[8].1
    );
}

#[test]
fn an_operator_of_the_module_may_take_a_vector_and_a_scalar() {
    let src = format!(
        r#"{STD}
export operator+(v is Vector, q is ValueWithUnits) returns Vector {{ return v; }}
export operator-(v is Vector, n is number) returns Vector {{ return v; }}
export function own(v is Vector)
{{
    const a = v + 1 * millimeter;
    const b = v - 1;
    return [a, b];
}}
"#
    );
    assert!(hits(&src).is_empty(), "{:?}", hits(&src));
}
