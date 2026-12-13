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
