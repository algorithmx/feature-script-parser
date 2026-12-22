// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Guardian tests for kernel-free pure-2D literal profile and loft
//! section-table checks (`geometry2d.rs`).
//!
//! Pins positive detections, clean negative controls (concave polygons,
//! decreasing axial order, overlapping lateral shifts, open polylines,
//! ungrounded tables), opt-in advisory behaviour, and degenerate-input safety.

use fs_analysis::rules::allowed_by_default;
use fs_analysis::{analyze, Options};

const STD: &str = "FeatureScript 3132;\nimport(path : \"onshape/std/common.fs\", version : \"3132.0\");\n";

const SKETCH_LOOP_ONLY: &str = r#"
function sketchLoop(context is Context, id is Id, pts is array)
{
    const s = newSketchOnPlane(context, id, { "sketchPlane" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) });
    const n = size(pts);
    for (var i = 0; i < n; i += 1)
    {
        const j = (i + 1 == n) ? 0 : i + 1;
        skLineSegment(s, "seg" ~ i, { "start" : pts[i] * millimeter, "end" : pts[j] * millimeter });
    }
    skSolve(s);
}
"#;

const SKETCH_AND_LOFT_HELPERS: &str = r#"
function sketchLoop(context is Context, id is Id, pts is array)
{
    const s = newSketchOnPlane(context, id, { "sketchPlane" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) });
    const n = size(pts);
    for (var i = 0; i < n; i += 1)
    {
        const j = (i + 1 == n) ? 0 : i + 1;
        skLineSegment(s, "seg" ~ i, { "start" : pts[i] * millimeter, "end" : pts[j] * millimeter });
    }
    skSolve(s);
}

function loftTable(context is Context, id is Id, secs is array)
{
    var qs = [];
    for (var i = 0; i < size(secs); i += 1)
    {
        const pid = id + ("p" ~ i);
        // The station is a length in millimeters here: the module says so where it uses the key.
        debug(context, vector(0, 0, secs[i].position) * millimeter);
        sketchLoop(context, pid, secs[i].points);
        qs = append(qs, qSketchRegion(pid, true));
    }
    opLoft(context, id + "loft", { "profileSubqueries" : qs, "bodyType" : ToolBodyType.SOLID });
}
"#;

fn rules(src: &str) -> Vec<String> {
    let module = fs_syntax::parse_module(src).unwrap_or_else(|e| panic!("failed to parse:\n{src}\n{e:?}"));
    analyze(&module, &Options::default()).into_iter().map(|f| f.rule.to_string()).collect()
}

fn active_rules(src: &str) -> Vec<String> {
    rules(src).into_iter().filter(|r| !allowed_by_default(r)).collect()
}

#[test]
fn inline_closed_sk_line_segment_chains_detect_bowtie_and_accept_concave_and_open() {
    let bowtie = format!(
        r#"{STD}
export function drawBowtie(context is Context, id is Id)
{{
    const s = newSketchOnPlane(context, id, {{ "sketchPlane" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) }});
    skLineSegment(s, "a", {{ "start" : vector(0, 0) * millimeter, "end" : vector(4, 4) * millimeter }});
    skLineSegment(s, "b", {{ "start" : vector(4, 4) * millimeter, "end" : vector(4, 0) * millimeter }});
    skLineSegment(s, "c", {{ "start" : vector(4, 0) * millimeter, "end" : vector(0, 4) * millimeter }});
    skLineSegment(s, "d", {{ "start" : vector(0, 4) * millimeter, "end" : vector(0, 0) * millimeter }});
    skSolve(s);
}}
"#
    );
    assert!(active_rules(&bowtie).contains(&"sketch-polygon-self-intersection".to_string()), "{:?}", active_rules(&bowtie));

    // Clean concave L-shape (6 vertices): adjacent edges share vertices and must never false-positive.
    let concave = format!(
        r#"{STD}
export function drawLShape(context is Context, id is Id)
{{
    const s = newSketchOnPlane(context, id, {{ "sketchPlane" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) }});
    skLineSegment(s, "a", {{ "start" : vector(0, 0) * millimeter, "end" : vector(6, 0) * millimeter }});
    skLineSegment(s, "b", {{ "start" : vector(6, 0) * millimeter, "end" : vector(6, 2) * millimeter }});
    skLineSegment(s, "c", {{ "start" : vector(6, 2) * millimeter, "end" : vector(2, 2) * millimeter }});
    skLineSegment(s, "d", {{ "start" : vector(2, 2) * millimeter, "end" : vector(2, 6) * millimeter }});
    skLineSegment(s, "e", {{ "start" : vector(2, 6) * millimeter, "end" : vector(0, 6) * millimeter }});
    skLineSegment(s, "f", {{ "start" : vector(0, 6) * millimeter, "end" : vector(0, 0) * millimeter }});
    skSolve(s);
}}
"#
    );
    assert!(active_rules(&concave).is_empty(), "concave L-shape must stay clean: {:?}", active_rules(&concave));

    // Open polyline (does not close back to start): must not fire polygon self-intersection.
    let open = format!(
        r#"{STD}
export function drawOpen(context is Context, id is Id)
{{
    const s = newSketchOnPlane(context, id, {{ "sketchPlane" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) }});
    skLineSegment(s, "a", {{ "start" : vector(0, 0) * millimeter, "end" : vector(4, 4) * millimeter }});
    skLineSegment(s, "b", {{ "start" : vector(4, 4) * millimeter, "end" : vector(4, 0) * millimeter }});
    skLineSegment(s, "c", {{ "start" : vector(4, 0) * millimeter, "end" : vector(0, 4) * millimeter }});
    skLineSegment(s, "d", {{ "start" : vector(0, 4) * millimeter, "end" : vector(1, 5) * millimeter }});
    skSolve(s);
}}
"#
    );
    assert!(active_rules(&open).is_empty(), "open chain must stay clean: {:?}", active_rules(&open));
}

#[test]
fn literal_2d_rings_detect_bowtie_when_grounded_and_ignore_ungrounded_modules() {
    let grounded = format!(
        r#"{STD}{SKETCH_AND_LOFT_HELPERS}
const GOOD_RING = [[0, 0] as Vector, [4, 0] as Vector, [4, 4] as Vector, [0, 4] as Vector];
const BAD_RING = [vector(0, 0) * millimeter, vector(4, 4) * millimeter, vector(4, 0) * millimeter, vector(0, 4) * millimeter];

export function build(context is Context, id is Id)
{{
    sketchLoop(context, id + "g", GOOD_RING);
    sketchLoop(context, id + "b", BAD_RING);
    loftTable(context, id + "l", []);
}}
"#
    );
    let got = active_rules(&grounded);
    let hits: Vec<_> = got.iter().filter(|r| r.as_str() == "sketch-polygon-self-intersection").collect();
    assert_eq!(hits.len(), 1, "expected exactly 1 ring bowtie finding, got {got:?}");

    // Same bowtie array in a pure math module with no sketch or loft consumer must stay silent.
    let ungrounded = format!(
        r#"{STD}
export const PURE_DATA = [vector(0, 0), vector(4, 4), vector(4, 0), vector(0, 4)];
"#
    );
    assert!(active_rules(&ungrounded).is_empty(), "ungrounded vector table must stay silent: {:?}", active_rules(&ungrounded));
}

#[test]
fn loft_section_tables_support_decreasing_order_and_gradual_lateral_shift() {
    let clean = format!(
        r#"{STD}{SKETCH_AND_LOFT_HELPERS}
const DESCENDING = [
    {{ "position" : 10, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] }},
    {{ "position" : 5,  "points" : [vector(2, 0), vector(6, 0), vector(6, 4), vector(2, 4)] }},
    {{ "position" : 0,  "points" : [vector(5, 0), vector(9, 0), vector(9, 4), vector(5, 4)] }}
];

// Disjoint bbox laterally (0..2 -> 3..5, centroid shift 3 mm) over a large 5 mm axial step (3 <= 2 * 5): valid skewed loft.
const SKEWED_VALID = [
    {{ "position" : 0, "points" : [vector(0, 0), vector(2, 0), vector(2, 2), vector(0, 2)] }},
    {{ "position" : 5, "points" : [vector(3, 0), vector(5, 0), vector(5, 2), vector(3, 2)] }}
];

export function build(context is Context, id is Id)
{{
    loftTable(context, id + "d", DESCENDING);
    loftTable(context, id + "s", SKEWED_VALID);
}}
"#
    );
    assert!(active_rules(&clean).is_empty(), "clean descending & skewed tables must pass: {:?}", active_rules(&clean));

    // Reversed station in an otherwise descending table (10 -> 5 -> 7 -> 0).
    let reversed = format!(
        r#"{STD}{SKETCH_AND_LOFT_HELPERS}
const REVERSED = [
    {{ "position" : 10, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] }},
    {{ "position" : 5,  "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] }},
    {{ "position" : 7,  "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] }},
    {{ "position" : 0,  "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] }}
];
export function build(context is Context, id is Id) {{ loftTable(context, id + "r", REVERSED); }}
"#
    );
    assert!(active_rules(&reversed).contains(&"loft-section-duplicate-station".to_string()), "{:?}", active_rules(&reversed));
}

#[test]
fn opt_in_loft_advisories_are_off_by_default_and_precise_when_enabled() {
    assert!(allowed_by_default("loft-section-tight-spacing"));
    assert!(allowed_by_default("loft-pairwise-span-union"));

    let tight_and_pairwise = format!(
        r#"{STD}{SKETCH_AND_LOFT_HELPERS}
const TIGHT = [
    {{ "position" : 0.0,  "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] }},
    {{ "position" : 0.05, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] }},
    {{ "position" : 5.0,  "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] }}
];

export function pairwise(context is Context, id is Id)
{{
    var spans = [];
    for (var i = 0; i < size(TIGHT) - 1; i += 1)
    {{
        const s0 = id + ("a" ~ i);
        const s1 = id + ("b" ~ i);
        sketchLoop(context, s0, TIGHT[i].points);
        sketchLoop(context, s1, TIGHT[i + 1].points);
        const lid = id + ("span" ~ i);
        opLoft(context, lid, {{ "profileSubqueries" : [qSketchRegion(s0, true), qSketchRegion(s1, true)], "bodyType" : ToolBodyType.SOLID }});
        spans = append(spans, lid);
    }}
    opBoolean(context, id + "fuse", {{ "tools" : qCreatedBy(spans[0], EntityType.BODY), "operationType" : BooleanOperationType.UNION }});
    loftTable(context, id + "ref", []);
}}
"#
    );
    assert!(active_rules(&tight_and_pairwise).is_empty(), "advisories must stay off by default: {:?}", active_rules(&tight_and_pairwise));
    let all = rules(&tight_and_pairwise);
    assert!(all.contains(&"loft-section-tight-spacing".to_string()), "{all:?}");
    assert!(all.contains(&"loft-pairwise-span-union".to_string()), "{all:?}");

    // Single multi-section opLoft must NOT trigger loft-pairwise-span-union even in raw findings.
    let single_loft = format!(
        r#"{STD}{SKETCH_AND_LOFT_HELPERS}
const CLEAN = [
    {{ "position" : 0, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] }},
    {{ "position" : 5, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] }}
];
export function single(context is Context, id is Id) {{ loftTable(context, id + "ok", CLEAN); }}
"#
    );
    let all_single = rules(&single_loft);
    assert!(!all_single.contains(&"loft-pairwise-span-union".to_string()), "{all_single:?}");
    assert!(!all_single.contains(&"loft-section-tight-spacing".to_string()), "{all_single:?}");
}

#[test]
fn the_station_is_the_key_whose_value_is_the_axial_position() {
    const SQUARE: &str = r#"[vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)]"#;
    let table = |third: &str| {
        format!(
            r#"{STD}{SKETCH_AND_LOFT_HELPERS}
const SCALED = [
    {{ "scale" : 1, "z" : 0,  "points" : {SQUARE} }},
    {{ "scale" : 1, "z" : 10, "points" : {SQUARE} }},
    {{ "scale" : 1, "z" : {third}, "points" : {SQUARE} }}
];
export function build(context is Context, id is Id) {{ loftTable(context, id + "s", SCALED); }}
"#
        )
    };
    // A number that comes first and never changes is not the station.
    let found = active_rules(&table("20"));
    assert!(found.is_empty(), "a constant `scale` is not the station: {found:?}");
    // ... and the station it hid is read.
    let found = active_rules(&table("5"));
    assert!(found.contains(&"loft-section-duplicate-station".to_string()), "10 -> 5 after 0 -> 10 is out of order: {found:?}");

    // Two numbers that both change: which one is the station is not read.
    let two_changing = format!(
        r#"{STD}{SKETCH_AND_LOFT_HELPERS}
const BOTH = [
    {{ "width" : 4, "z" : 0, "points" : {SQUARE} }},
    {{ "width" : 6, "z" : 5, "points" : {SQUARE} }}
];
export function build(context is Context, id is Id) {{ loftTable(context, id + "b", BOTH); }}
"#
    );
    let found = active_rules(&two_changing);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_station_may_carry_a_unit_and_tight_spacing_needs_it() {
    const SQUARE: &str = r#"[vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)]"#;
    const LOFT_ONLY: &str = r#"
function loftOnly(context is Context, id is Id, secs is array)
{
    var qs = [];
    for (var i = 0; i < size(secs); i += 1)
    {
        const pid = id + ("p" ~ i);
        sketchLoop(context, pid, secs[i].points);
        qs = append(qs, qSketchRegion(pid, true));
    }
    opLoft(context, id + "loft", { "profileSubqueries" : qs, "bodyType" : ToolBodyType.SOLID });
}
"#;
    // Stations written with a unit: out of axial order, and closer than 0.1 mm.
    let lengths = format!(
        r#"{STD}{SKETCH_AND_LOFT_HELPERS}
const ALONG = [
    {{ "position" : 0 * millimeter,  "points" : {SQUARE} }},
    {{ "position" : 5 * millimeter,  "points" : {SQUARE} }},
    {{ "position" : 4 * millimeter,  "points" : {SQUARE} }},
    {{ "position" : 4.05 * millimeter, "points" : {SQUARE} }}
];
export function build(context is Context, id is Id) {{ loftTable(context, id + "l", ALONG); }}
"#
    );
    let found = rules(&lengths);
    assert!(found.contains(&"loft-section-duplicate-station".to_string()), "5 mm then 4 mm: {found:?}");
    assert!(found.contains(&"loft-section-tight-spacing".to_string()), "4 mm and 4.05 mm: {found:?}");

    // In meters, 5 mm apart: not tight.
    let meters = format!(
        r#"{STD}{SKETCH_AND_LOFT_HELPERS}
const IN_METERS = [
    {{ "position" : 0.005, "points" : {SQUARE} }},
    {{ "position" : 0.010, "points" : {SQUARE} }},
    {{ "position" : 0.015, "points" : {SQUARE} }}
];
export function build(context is Context, id is Id)
{{
    for (var i = 0; i < size(IN_METERS); i += 1)
    {{
        debug(context, IN_METERS[i].position * meter);
    }}
    loftTable(context, id + "m", IN_METERS);
}}
"#
    );
    let found = rules(&meters);
    assert!(!found.contains(&"loft-section-tight-spacing".to_string()), "a table in meters is not tight: {found:?}");

    // Bare numbers where the module never gives the key a unit: their unit is not known.
    let bare = format!(
        r#"{STD}{SKETCH_LOOP_ONLY}{LOFT_ONLY}
const BARE = [
    {{ "position" : 0, "points" : {SQUARE} }},
    {{ "position" : 0.05, "points" : {SQUARE} }},
    {{ "position" : 5, "points" : {SQUARE} }}
];
export function build(context is Context, id is Id) {{ loftOnly(context, id + "b", BARE); }}
"#
    );
    let found = rules(&bare);
    assert!(!found.contains(&"loft-section-tight-spacing".to_string()), "not read as millimeters: {found:?}");
}

#[test]
fn geometry2d_handles_oversized_rings_and_div_by_zero_without_panicking() {
    let mut pts = String::new();
    for i in 0..600 {
        if i > 0 {
            pts.push_str(", ");
        }
        pts.push_str(&format!("vector({i}, 0)"));
    }
    let src = format!(
        r#"{STD}{SKETCH_AND_LOFT_HELPERS}
const HUGE = [{pts}];
const DIV_ZERO = [vector(1 / 0, 0), vector(4, 4), vector(4, 0), vector(0, 4)];
export function build(context is Context, id is Id)
{{
    sketchLoop(context, id + "h", HUGE);
    sketchLoop(context, id + "z", DIV_ZERO);
    loftTable(context, id + "l", []);
}}
"#
    );
    let got = active_rules(&src);
    assert!(got.is_empty(), "oversized / non-finite literals must bail safely without findings: {got:?}");
}

// ---------------------------------------------------------------------------
// Value grounding: an array is a profile only where its values reach a sketch
// loop, and a helper is a union only by what it does.
// ---------------------------------------------------------------------------

const SPACING_FILTER: &str = r#"
// Hands its table on, keeping only the sections far enough apart.
function spacedLoft(context is Context, id is Id, secs is array, minStep is ValueWithUnits)
{
    var kept = [];
    for (var i = 0; i < size(secs); i += 1)
    {
        if (i == 0 || secs[i].position - kept[size(kept) - 1].position >= minStep)
        {
            kept = append(kept, secs[i]);
        }
    }
    loftTable(context, id, kept);
}
"#;

/// What reaches a sketch loop is a profile wherever it comes from; what a
/// feature merely uses beside one is not.
#[test]
fn only_arrays_whose_values_reach_a_sketch_loop_are_profiles() {
    // Hole centers and a spline's waypoints next to a loft: not closed profiles.
    let beside_loft = format!(
        r#"{STD}{SKETCH_AND_LOFT_HELPERS}
const HOLE_CENTERS = [vector(0, 0) * millimeter, vector(4, 4) * millimeter, vector(4, 0) * millimeter, vector(0, 4) * millimeter];

export function build(context is Context, id is Id)
{{
    const SECTIONS = [
        {{ "position" : 0, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] }},
        {{ "position" : 5, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] }}
    ];
    const WAYPOINTS = [vector(0, 0), vector(4, 4), vector(4, 0), vector(0, 4)];
    loftTable(context, id + "l", SECTIONS);
    const s = newSketchOnPlane(context, id + "holes", {{ "sketchPlane" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) }});
    skFitSpline(s, "guide", {{ "points" : WAYPOINTS }});
    for (var i = 0; i < size(HOLE_CENTERS); i += 1)
    {{
        skCircle(s, "hole" ~ i, {{ "center" : HOLE_CENTERS[i], "radius" : 1 * millimeter }});
    }}
    skSolve(s);
}}
"#
    );
    let got = active_rules(&beside_loft);
    assert!(got.is_empty(), "an array that reaches no sketch loop is not a profile: {got:?}");

    // The same feature with one self-intersecting section: that table is a profile.
    let bad_section = beside_loft.replace(
        r#"{ "position" : 5, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] }"#,
        r#"{ "position" : 5, "points" : [vector(0, 0), vector(4, 4), vector(4, 0), vector(0, 4)] }"#,
    );
    assert_ne!(bad_section, beside_loft, "the section must have been replaced");
    let got = rules(&bad_section);
    let hits: Vec<_> = got.iter().filter(|r| r.as_str() == "sketch-polygon-self-intersection").collect();
    assert_eq!(hits.len(), 1, "the lofted section is still checked, once: {got:?}");

    // Through a helper that hands the table on: still a profile.
    let through_helper = format!(
        r#"{STD}{SKETCH_AND_LOFT_HELPERS}{SPACING_FILTER}
const SECTIONS = [
    {{ "position" : 0, "points" : [vector(0, 0), vector(4, 4), vector(4, 0), vector(0, 4)] }},
    {{ "position" : 5, "points" : [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)] }}
];
export function build(context is Context, id is Id)
{{
    spacedLoft(context, id + "l", SECTIONS, 0.1 * millimeter);
}}
"#
    );
    let got = rules(&through_helper);
    let hits: Vec<_> = got.iter().filter(|r| r.as_str() == "sketch-polygon-self-intersection").collect();
    assert_eq!(hits.len(), 1, "a table handed on by a helper is still checked, once: {got:?}");
}

const UNION_HELPERS: &str = r#"
// Not named like a union: a tools-only UNION under the ID it is given.
function fuseSpans(context is Context, unionId is Id, bodyIds is array)
{
    var tools = [];
    for (var i = 0; i < size(bodyIds); i += 1)
    {
        tools = append(tools, qCreatedBy(bodyIds[i], EntityType.BODY));
    }
    opBoolean(context, unionId + "fuse", { "tools" : qUnion(tools), "operationType" : BooleanOperationType.UNION });
}

// Named the way the others are, but what it does is a SUBTRACTION.
function trimAnd_unionBodies(context is Context, cutId is Id, targetId is Id, toolIds is array)
{
    opBoolean(context, cutId + "cut", {
        "targets" : qCreatedBy(targetId, EntityType.BODY),
        "tools" : qCreatedBy(toolIds[0], EntityType.BODY),
        "operationType" : BooleanOperationType.SUBTRACTION
    });
}
"#;

fn pairwise_lofts(loft: &str, closing: &str) -> String {
    format!(
        r#"{STD}{SKETCH_AND_LOFT_HELPERS}{UNION_HELPERS}
const RING = [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)];

export function pairwise(context is Context, id is Id)
{{
    var spans = [];
    for (var i = 0; i < 2; i += 1)
    {{
        const s0 = id + ("a" ~ i);
        const s1 = id + ("b" ~ i);
        sketchLoop(context, s0, RING);
        sketchLoop(context, s1, RING);
        const lid = id + ("span" ~ i);
        {loft}
        spans = append(spans, lid);
    }}
    {closing}
}}
"#,
        loft = loft,
        closing = closing,
    )
}

fn self_intersections(src: &str) -> usize {
    rules(src).into_iter().filter(|r| r.as_str() == "sketch-polygon-self-intersection").count()
}

fn span_unions(src: &str) -> usize {
    rules(src).into_iter().filter(|r| r.as_str() == "loft-pairwise-span-union").count()
}

/// The pairwise-loft advisory follows the UNION a helper makes, which is read
/// from the helper's body -- never from its name.
#[test]
fn union_helpers_are_recognized_by_what_they_do_not_by_name() {
    const LOFT: &str = "opLoft(context, lid, { \"profileSubqueries\" : [qSketchRegion(s0, true), qSketchRegion(s1, true)], \"bodyType\" : ToolBodyType.SOLID });";
    let fused = pairwise_lofts(LOFT, "fuseSpans(context, id + \"fuse\", spans);");
    assert_eq!(span_unions(&fused), 1, "a helper that only unions, under a name that says nothing about it");

    let cut = pairwise_lofts(LOFT, "trimAnd_unionBodies(context, id + \"cut\", spans[0], [spans[1]]);");
    assert_eq!(span_unions(&cut), 0, "a SUBTRACTION is not a union, whatever its helper is named");

    // A name that is two functions has no summary, whichever of the two a call reaches: the
    // union overload's call is not read as a union here. Both orders of declaration.
    const NOT_A_UNION: &str = "function fuseSpans(context is Context, id is Id) { }\n";
    for helpers in [format!("{UNION_HELPERS}{NOT_A_UNION}"), format!("{NOT_A_UNION}{UNION_HELPERS}")] {
        for (closing, said) in [
            ("fuseSpans(context, id + \"fuse\", spans);", "the union overload"),
            ("fuseSpans(context, id + \"none\");", "the other overload"),
        ] {
            let src = format!(
                r#"{STD}{SKETCH_AND_LOFT_HELPERS}{helpers}
const RING = [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)];

export function pairwise(context is Context, id is Id)
{{
    var spans = [];
    for (var i = 0; i < 2; i += 1)
    {{
        const s0 = id + ("a" ~ i);
        const s1 = id + ("b" ~ i);
        sketchLoop(context, s0, RING);
        sketchLoop(context, s1, RING);
        const lid = id + ("span" ~ i);
        {LOFT}
        spans = append(spans, lid);
    }}
    {closing}
}}
"#
            );
            assert_eq!(span_unions(&src), 0, "{said}");
        }
    }
}

/// The Standard Library is met the way the module names it: through the
/// namespace it was imported into, and as the call of a pipe.
#[test]
fn standard_library_calls_are_recognized_in_every_form() {
    const NAMESPACED: &str = "Std::import(path : \"onshape/std/common.fs\", version : \"3132.0\");\n";
    let qualified = format!(
        r#"{STD}{NAMESPACED}{SKETCH_AND_LOFT_HELPERS}
const RING = [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)];

export function pairwise(context is Context, id is Id)
{{
    var spans = [];
    for (var i = 0; i < 2; i += 1)
    {{
        const s0 = id + ("a" ~ i);
        const s1 = id + ("b" ~ i);
        sketchLoop(context, s0, RING);
        sketchLoop(context, s1, RING);
        const lid = id + ("span" ~ i);
        Std::opLoft(context, lid, {{ "profileSubqueries" : [qSketchRegion(s0, true), qSketchRegion(s1, true)], "bodyType" : ToolBodyType.SOLID }});
        spans = append(spans, lid);
    }}
    opBoolean(context, id + "fuse", {{ "tools" : qCreatedBy(spans[0], EntityType.BODY), "operationType" : BooleanOperationType.UNION }});
}}

export function drawn(context is Context, id is Id)
{{
    const s = newSketchOnPlane(context, id, {{ "sketchPlane" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) }});
    Std::skLineSegment(s, "a", {{ "start" : vector(0, 0) * millimeter, "end" : vector(4, 4) * millimeter }});
    Std::skLineSegment(s, "b", {{ "start" : vector(4, 4) * millimeter, "end" : vector(4, 0) * millimeter }});
    Std::skLineSegment(s, "c", {{ "start" : vector(4, 0) * millimeter, "end" : vector(0, 4) * millimeter }});
    Std::skLineSegment(s, "d", {{ "start" : vector(0, 4) * millimeter, "end" : vector(0, 0) * millimeter }});
    skSolve(s);
}}
"#
    );
    let got = rules(&qualified);
    assert!(got.iter().any(|r| r.as_str() == "loft-pairwise-span-union"), "`Std::opLoft` is an `opLoft`: {got:?}");
    assert_eq!(self_intersections(&qualified), 1, "`Std::skLineSegment` draws a chain: {got:?}");

    // A call takes what is piped into it for its first argument.
    let piped = format!(
        r#"{STD}
export function drawn(context is Context, id is Id)
{{
    const s = newSketchOnPlane(context, id, {{ "sketchPlane" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) }});
    s->skLineSegment("a", {{ "start" : vector(0, 0) * millimeter, "end" : vector(4, 4) * millimeter }});
    s->skLineSegment("b", {{ "start" : vector(4, 4) * millimeter, "end" : vector(4, 0) * millimeter }});
    (s->skLineSegment("c", {{ "start" : vector(4, 0) * millimeter, "end" : vector(0, 4) * millimeter }}));
    s->skLineSegment("d", {{ "start" : vector(0, 4) * millimeter, "end" : vector(0, 0) * millimeter }});
    skSolve(s);
}}
"#
    );
    let got = rules(&piped);
    assert_eq!(self_intersections(&piped), 1, "a piped `skLineSegment` draws a chain: {got:?}");
}

/// A bowtie drawn with literal points, as the statements of a body that holds `s`.
const BOWTIE: &str = r#"    skLineSegment(s, "a", { "start" : vector(0, 0) * millimeter, "end" : vector(4, 4) * millimeter });
    skLineSegment(s, "b", { "start" : vector(4, 4) * millimeter, "end" : vector(4, 0) * millimeter });
    skLineSegment(s, "c", { "start" : vector(4, 0) * millimeter, "end" : vector(0, 4) * millimeter });
    skLineSegment(s, "d", { "start" : vector(0, 4) * millimeter, "end" : vector(0, 0) * millimeter });
"#;

/// A function a constant holds is read like a declared one: the chains it
/// draws and its pairwise-loft loops.
#[test]
fn a_function_a_constant_holds_is_read_for_drawn_chains_and_loft_loops() {
    const LOFT: &str = "        opLoft(context, lid, { \"profileSubqueries\" : [qSketchRegion(s0, true), qSketchRegion(s1, true)], \"bodyType\" : ToolBodyType.SOLID });";
    let chain = |hold: &str| {
        format!(
            "{STD}{hold}export function draw(context is Context, id is Id)\n{{\n    \
             const s = newSketchOnPlane(context, id, {{ \"sketchPlane\" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) }});\n    \
             bowtie(s);\n    skSolve(s);\n}}\n"
        )
    };
    let lofts = |hold: &str| {
        format!(
            "{STD}{SKETCH_LOOP_ONLY}const RING = [vector(0, 0), vector(4, 0), vector(4, 4), vector(0, 4)];\n{hold}\
             export function draw(context is Context, id is Id)\n{{\n    pairLoops(context, id);\n}}\n"
        )
    };
    let loops = format!(
        "    var spans = [];\n    for (var i = 0; i < 2; i += 1)\n    {{\n        \
         const s0 = id + (\"a\" ~ i);\n        const s1 = id + (\"b\" ~ i);\n        sketchLoop(context, s0, RING);\n        \
         sketchLoop(context, s1, RING);\n        const lid = id + (\"span\" ~ i);\n{LOFT}\n        spans = append(spans, lid);\n    }}\n    \
         opBoolean(context, id + \"fuse\", {{ \"tools\" : spans, \"operationType\" : BooleanOperationType.UNION }});\n"
    );
    type Reader = fn(&str) -> String;
    let cases: [(&str, String, String, Reader); 2] = [
        ("a drawn chain", format!("function bowtie(s)\n{{\n{BOWTIE}}}\n"), format!("const bowtie = function(s)\n{{\n{BOWTIE}}};\n"), chain),
        (
            "a pairwise-loft loop",
            format!("function pairLoops(context is Context, id is Id)\n{{\n{loops}}}\n"),
            format!("const pairLoops = function(context is Context, id is Id)\n{{\n{loops}}};\n"),
            lofts,
        ),
    ];
    let mut unread = Vec::new();
    for (what, declared, held, read) in cases {
        for (written, body) in [("in a declared function", &declared), ("in a function a constant holds", &held)] {
            if self_intersections(&read(body)) + span_unions(&read(body)) != 1 {
                unread.push(format!("{what}, {written}"));
            }
        }
    }
    assert!(unread.is_empty(), "not read: {unread:?}");
}

/// A nested function is read inside the body that holds it: a name of that
/// body is what it is there, not what the Standard Library calls the same.
#[test]
fn a_nested_function_is_read_in_the_scope_of_the_body_that_holds_it() {
    let src = format!(
        "{STD}export function draw(context is Context, id is Id)\n{{\n    \
         const vector = 1;\n    const inner = function(s)\n    {{\n{BOWTIE}    }};\n    \
         const s = newSketchOnPlane(context, id, {{ \"sketchPlane\" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) }});\n    \
         inner(s);\n    skSolve(s);\n}}\n"
    );
    assert_eq!(self_intersections(&src), 0, "`vector` is the enclosing body's number inside `inner`");
}

/// A predicate's body and a lambda a constant holds are not read on their own;
/// a lambda inside a body that is read is read with it.
#[test]
fn a_predicate_and_a_lambda_a_constant_holds_are_not_read_on_their_own() {
    let draw = |body: &str| {
        format!(
            "{STD}{body}export function draw(context is Context, id is Id)\n{{\n    \
             const s = newSketchOnPlane(context, id, {{ \"sketchPlane\" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) }});\n    \
             bowtie(s);\n    skSolve(s);\n}}\n"
        )
    };
    let predicate = draw(&format!("predicate bowtie(s)\n{{\n{BOWTIE}    return true;\n}}\n"));
    assert_eq!(self_intersections(&predicate), 0, "a predicate's body is not read on its own");
    let held = draw(&format!("const bowtie = (s) => {{\n{BOWTIE}}};\n"));
    assert_eq!(self_intersections(&held), 0, "a lambda a constant holds is not read on its own");
    let nested = format!(
        "{STD}export function draw(context is Context, id is Id)\n{{\n    const bowtie = (s) => {{\n{BOWTIE}    }};\n    \
         const s = newSketchOnPlane(context, id, {{ \"sketchPlane\" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) }});\n    \
         bowtie(s);\n    skSolve(s);\n}}\n"
    );
    assert_eq!(self_intersections(&nested), 1, "a lambda inside a body that is read is read with it");
    let inner = format!("    const inner = function(t)\n    {{\n{BOWTIE}    }};\n    inner(s);\n");
    for (holder, close, held) in
        [("const bowtie = (s) => {\n", "};\n", "a lambda a constant holds"), ("predicate bowtie(s)\n{\n", "}\n", "a predicate")]
    {
        let src = draw(&format!("{holder}{inner}{close}"));
        assert_eq!(self_intersections(&src), 0, "a function nested in {held} is not read on its own");
    }
}

/// Points of a ring written with a ternary, a comparison and boolean logic are
/// literal points once the folder reads them.
#[test]
fn ring_points_a_ternary_selects_are_read() {
    const DRAW: &str = "export function draw(context is Context, id is Id)\n{{\n    \
         const RING = [vector(0, 0), vector(4, WIDE ? 4 : 0), vector(FLIP || NARROW ? 4 : 0, WIDE ? 0 : 4), vector(0, 4)];\n    \
         sketchLoop(context, id, RING);\n}}\n";
    let decls = "const FLIP = 1 < 2;\nconst NARROW = 1 > 2;\n";
    let bowtie = format!("{STD}const WIDE = true;\n{decls}{SKETCH_LOOP_ONLY}{DRAW}");
    assert_eq!(self_intersections(&bowtie), 1, "a bowtie whose points a ternary selects");
    let square = format!("{STD}const WIDE = false;\n{decls}{SKETCH_LOOP_ONLY}{DRAW}");
    assert_eq!(self_intersections(&square), 0, "a square whose points the same ternaries select");
}

/// A loop drawn from the points of a ring, as the statements of a helper that
/// takes the sketch and the ring.
const RING_LOOP: &str = r#"    for (var i = 0; i < 4; i += 1)
    {
        const j = (i + 1 == 4) ? 0 : i + 1;
        skLineSegment(s, "seg" ~ i, { "start" : pts[i] * millimeter, "end" : pts[j] * millimeter });
    }
"#;

/// The sketch-loop flow follows a function, a function a constant holds and a
/// lambda a constant holds; it follows neither a predicate nor a name that has
/// two overloads.
#[test]
fn the_sketch_loop_flow_follows_functions_and_lambdas_but_not_predicates() {
    let src = |helper: &str| {
        format!(
            "{STD}{helper}export function draw(context is Context, id is Id)\n{{\n    \
             const RING = [vector(0, 0), vector(4, 4), vector(4, 0), vector(0, 4)];\n    \
             const s = newSketchOnPlane(context, id, {{ \"sketchPlane\" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) }});\n    \
             drawLoop(s, RING);\n    skSolve(s);\n}}\n"
        )
    };
    let predicate = format!("predicate drawLoop(s, pts)\n{{\n{RING_LOOP}    return true;\n}}\n");
    assert_eq!(self_intersections(&src(&predicate)), 0, "a predicate is not followed");
    for (helper, followed) in [
        (format!("function drawLoop(s, pts)\n{{\n{RING_LOOP}}}\n"), "a function"),
        (format!("const drawLoop = function(s, pts)\n{{\n{RING_LOOP}}};\n"), "a function a constant holds"),
        (format!("const drawLoop = (s, pts) =>\n{{\n{RING_LOOP}}};\n"), "a lambda a constant holds"),
    ] {
        assert_eq!(self_intersections(&src(&helper)), 1, "{followed} is followed");
    }
    let overloads = format!("function drawLoop(s, pts)\n{{\n{RING_LOOP}}}\nfunction drawLoop(s, pts, more)\n{{\n{RING_LOOP}}}\n");
    assert_eq!(self_intersections(&src(&overloads)), 0, "a name with two overloads is not followed");
}

/// A nested function's parameters and locals are in scope in that function
/// alone (Onshape 3149, check 57: with `function(skLineSegment, vector)`
/// declared in a body, the calls of that body show nothing): in the body that
/// holds it, a name is what the module makes it. Inside the function, its
/// parameter is what it names.
#[test]
fn a_nested_function_s_parameters_are_in_scope_in_that_function_alone() {
    let draw = |decls: &str| {
        format!(
            "{STD}export function draw(context is Context, id is Id)\n{{\n{decls}    \
             const s = newSketchOnPlane(context, id, {{ \"sketchPlane\" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) }});\n{BOWTIE}    skSolve(s);\n}}\n"
        )
    };
    for (decls, what) in [
        ("    const unused = function(skLineSegment, vector) { return skLineSegment; };\n", "a function a constant holds"),
        ("    var unused = function(skLineSegment, vector) { return skLineSegment; };\n", "a function a variable holds"),
        ("    const unused = (skLineSegment, vector) => skLineSegment;\n", "a lambda a constant holds"),
        (
            "    const unused = function(vector) { const skLineSegment = 1; return skLineSegment; };\n",
            "the locals of a function the body holds",
        ),
        (
            "    const unused = function(t) { const inner = function(skLineSegment, vector) { return skLineSegment; }; return inner; };\n",
            "a function nested two deep",
        ),
    ] {
        assert_eq!(self_intersections(&draw(decls)), 1, "the declarations of {what} do not shadow in the body that holds it");
    }
    // Control: a local of the body read itself shadows, as before.
    assert_eq!(self_intersections(&draw("    const skLineSegment = 1;\n")), 0, "a local of the body read shadows");
    // Inside its own function the parameter is what it names: the chain written there is no chain.
    let shadowing = format!("    const inner = function(skLineSegment, s)\n    {{\n{BOWTIE}    }};\n    inner(s);\n");
    assert_eq!(self_intersections(&draw(&shadowing)), 1, "the chain of the holder alone");
    let plain = format!("    const inner = function(t, s)\n    {{\n{BOWTIE}    }};\n    inner(0, s);\n");
    assert_eq!(self_intersections(&draw(&plain)), 2, "control: the chain of the holder and the chain of the function it holds");
}

/// A function of the module that carries a Standard Library function's name is
/// what a body calls: it draws nothing the chain checks read.
#[test]
fn a_function_of_the_module_with_a_library_name_is_what_the_body_calls() {
    let src = format!(
        "{STD}function skLineSegment(s, id, def)\n{{\n}}\nexport function draw(context is Context, id is Id)\n{{\n    \
         const s = newSketchOnPlane(context, id, {{ \"sketchPlane\" : plane(WORLD_ORIGIN, Z_DIRECTION, X_DIRECTION) }});\n{BOWTIE}    skSolve(s);\n}}\n"
    );
    assert_eq!(self_intersections(&src), 0, "`skLineSegment` is the module's function");
}

/// An enum's name, like a function's, is shadowed by a declaration of a
/// function nested in the body inside that function alone: the UNION the body
/// writes is read, and the pairwise lofts it fuses are reported.
#[test]
fn an_enum_s_name_is_shadowed_by_a_nested_declaration_inside_that_function_alone() {
    const LOFT: &str = "        opLoft(context, lid, { \"profileSubqueries\" : [qSketchRegion(s0, true), qSketchRegion(s1, true)], \"bodyType\" : ToolBodyType.SOLID });";
    const UNION: &str = "opBoolean(context, id + \"fuse\", { \"tools\" : qCreatedBy(spans[0], EntityType.BODY), \"operationType\" : BooleanOperationType.UNION });";
    let nested = pairwise_lofts(
        &format!("        const unused = function(BooleanOperationType) {{ return BooleanOperationType; }};\n{LOFT}"),
        UNION,
    );
    assert_eq!(span_unions(&nested), 1, "the enum is the library's in the body that holds the function");
    let own = pairwise_lofts(&format!("        const BooleanOperationType = 1;\n{LOFT}"), UNION);
    assert_eq!(span_unions(&own), 0, "control: a local of the body itself shadows the enum");
    // A function of the module that carries the enum's name hides it too.
    let body = &pairwise_lofts(LOFT, UNION)[STD.len()..];
    let function = format!("{STD}function BooleanOperationType()\n{{\n}}\n{body}");
    assert_eq!(span_unions(&function), 0, "a function of the module named as the enum");
}
