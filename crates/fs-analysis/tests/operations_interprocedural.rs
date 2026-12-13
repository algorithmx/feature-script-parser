// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Guardian tests for interprocedural helper summaries and `AnalysisCoverage`
//! accounting in `operations.rs`.
//!
//! Covers pure-UNION helpers, helper-consumed `Id` arrays (`const` and
//! `var` + `append`), body-returning helpers, recursion/overload termination,
//! and `opaque_operation_helpers` / `unverified_kernel_ops` precision.

use fs_analysis::{analyze_with_coverage, AnalysisCoverage, Options};

const STD: &str = "FeatureScript 3132;\nimport(path : \"onshape/std/common.fs\", version : \"3132.0\");\n";

fn run(src: &str) -> (Vec<String>, AnalysisCoverage) {
    let module = fs_syntax::parse_module(src).unwrap_or_else(|e| panic!("failed to parse:\n{src}\n{e:?}"));
    let (findings, cov) = analyze_with_coverage(&module, &Options::default());
    (findings.into_iter().map(|f| f.rule.to_string()).collect(), cov)
}

const HELPERS: &str = r#"
function fuseBodies(context is Context, unionId is Id, bodyIds is array)
{
    var tools = [];
    for (var i = 0; i < size(bodyIds); i += 1)
    {
        tools = append(tools, qCreatedBy(bodyIds[i], EntityType.BODY));
    }
    opBoolean(context, unionId + "boolean", {
        "tools" : qUnion(tools),
        "operationType" : BooleanOperationType.UNION
    });
}

function cutBodies(context is Context, cutId is Id, targetId is Id, toolIds is array)
{
    var tools = [];
    for (var i = 0; i < size(toolIds); i += 1)
    {
        tools = append(tools, qCreatedBy(toolIds[i], EntityType.BODY));
    }
    opBoolean(context, cutId + "boolean", {
        "tools" : qUnion(tools),
        "targets" : qCreatedBy(targetId, EntityType.BODY),
        "operationType" : BooleanOperationType.SUBTRACTION
    });
}

function makeBlock(context is Context, blockId is Id) returns Id
{
    const solidId = blockId + "solid";
    fCuboid(context, solidId, {
        "corner1" : vector(0, 0, 0) * millimeter,
        "corner2" : vector(1, 1, 1) * millimeter
    });
    return solidId;
}
"#;

#[test]
fn pure_union_helper_is_caught_directly_and_through_const_and_var_id_arrays() {
    // 1. Direct qCreatedBy on unionId after calling pure-UNION helper.
    let direct = format!(
        r#"{STD}{HELPERS}
export function directBad(context is Context, id is Id)
{{
    const a = makeBlock(context, id + "a");
    const b = makeBlock(context, id + "b");
    const u = id + "fuse";
    fuseBodies(context, u, [a, b]);
    opTransform(context, id + "mv", {{ "bodies" : qCreatedBy(u, EntityType.BODY), "transform" : identityTransform() }});
}}
"#
    );
    let (r, cov) = run(&direct);
    assert!(r.contains(&"invalid-operation-body-query".to_string()), "{r:?}");
    assert_eq!(cov.opaque_operation_helpers, 0, "summarized helpers must not count as opaque: {cov:?}");

    // 2. Union ID smuggled inside a `const` array into a helper-consumed array parameter.
    let via_const_array = format!(
        r#"{STD}{HELPERS}
export function constArrBad(context is Context, id is Id)
{{
    const a = makeBlock(context, id + "a");
    const b = makeBlock(context, id + "b");
    const u = id + "fuse";
    fuseBodies(context, u, [a, b]);
    const tools = [b, u];
    cutBodies(context, id + "cut", a, tools);
}}
"#
    );
    let (r, _) = run(&via_const_array);
    assert!(r.contains(&"invalid-operation-body-query".to_string()), "{r:?}");

    // 3. Union ID smuggled via `var tools = []; tools = append(tools, u);`.
    let via_var_append = format!(
        r#"{STD}{HELPERS}
export function varArrBad(context is Context, id is Id)
{{
    const a = makeBlock(context, id + "a");
    const b = makeBlock(context, id + "b");
    const u = id + "fuse";
    fuseBodies(context, u, [a, b]);
    var tools = [];
    tools = append(tools, b);
    tools = append(tools, u);
    cutBodies(context, id + "cut", a, tools);
}}
"#
    );
    let (r, _) = run(&via_var_append);
    assert!(r.contains(&"invalid-operation-body-query".to_string()), "{r:?}");

    // 4. Clean control: passing valid body IDs through both `const` and `var` + `append`.
    let clean = format!(
        r#"{STD}{HELPERS}
export function cleanUse(context is Context, id is Id)
{{
    const a = makeBlock(context, id + "a");
    const b = makeBlock(context, id + "b");
    const c = makeBlock(context, id + "c");
    const pair = [a, b];
    fuseBodies(context, id + "fuse", pair);
    var cutters = [];
    cutters = append(cutters, c);
    cutBodies(context, id + "cut", a, cutters);
    opTransform(context, id + "mv", {{ "bodies" : qCreatedBy(a, EntityType.BODY), "transform" : identityTransform() }});
}}
"#
    );
    let (r, cov) = run(&clean);
    assert!(r.is_empty(), "clean helper chain must have 0 findings, got {r:?}");
    assert_eq!(cov.opaque_operation_helpers, 0, "{cov:?}");
}

#[test]
fn recursive_mutually_recursive_inconsistent_and_overloaded_helpers_stay_safe() {
    let src = format!(
        r#"{STD}
function recA(context is Context, id is Id, n is number) returns Id
{{
    if (n <= 0)
    {{
        fCuboid(context, id + "leaf", {{ "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(1, 1, 1) * millimeter }});
        return id + "leaf";
    }}
    return recB(context, id + "next", n - 1);
}}

function recB(context is Context, id is Id, n is number) returns Id
{{
    return recA(context, id + "back", n - 1);
}}

function branchReturn(context is Context, id is Id, flag is boolean) returns Id
{{
    fCuboid(context, id + "a", {{ "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(1, 1, 1) * millimeter }});
    fCuboid(context, id + "b", {{ "corner1" : vector(1, 0, 0) * millimeter, "corner2" : vector(2, 1, 1) * millimeter }});
    if (flag)
    {{
        return id + "a";
    }}
    return id + "b";
}}

function overloaded(context is Context, id is Id)
{{
    fCuboid(context, id + "x", {{ "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(1, 1, 1) * millimeter }});
}}

function overloaded(context is Context, id is Id, scale is number)
{{
    fCuboid(context, id + "y", {{ "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(scale, scale, scale) * millimeter }});
}}

export function caller(context is Context, id is Id, flag is boolean)
{{
    const r = recA(context, id + "r", 2);
    const b = branchReturn(context, id + "br", flag);
    overloaded(context, id + "ov");
    overloaded(context, id + "ov2", 2);
    opTransform(context, id + "mv", {{ "bodies" : qUnion([qCreatedBy(r, EntityType.BODY), qCreatedBy(b, EntityType.BODY)]), "transform" : identityTransform() }});
}}
"#
    );
    let (r, cov) = run(&src);
    assert!(r.is_empty(), "recursive/inconsistent/overloaded helpers must stay clean: {r:?}");
    // Overloaded local helpers cannot be summarized unambiguously and must surface in coverage.
    assert!(cov.opaque_operation_helpers >= 2, "expected overloaded calls to count as opaque: {cov:?}");
}

#[test]
fn operation_coverage_distinguishes_non_creating_utilities_from_kernel_ops() {
    let utilities_only = format!(
        r#"{STD}
export function utilOnly(context is Context, id is Id, definition is map)
{{
    const q = qNothing();
    debug(context, q);
    reportFeatureWarning(context, id, "note");
    setProperty(context, {{ "entities" : q, "propertyType" : PropertyType.NAME, "value" : "p" }});
    transformResultIfNecessary(context, id, getRemainderPatternTransform(context, {{ "references" : q }}));
    println(definition);
}}
"#
    );
    let (r, cov) = run(&utilities_only);
    assert!(r.is_empty(), "{r:?}");
    assert_eq!(cov.unverified_kernel_ops, 0, "utilities must not count as kernel ops: {cov:?}");
    assert_eq!(cov.opaque_operation_helpers, 0, "{cov:?}");

    let kernel_and_opaque = format!(
        r#"{STD}
function opaqueHelper(context is Context, id is Id) {{ println(context); println(id); }}

export function runOps(context is Context, id is Id)
{{
    opaqueHelper(context, id + "h");
    fCuboid(context, id + "c", {{ "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(1, 1, 1) * millimeter }});
    opExtrude(context, id + "e", {{ "entities" : qNothing(), "direction" : Z_DIRECTION, "endBound" : BoundingType.BLIND, "endDepth" : 1 * millimeter }});
    opBoolean(context, id + "b", {{ "tools" : qCreatedBy(id + "c", EntityType.BODY), "operationType" : BooleanOperationType.UNION }});
}}
"#
    );
    let (r, cov) = run(&kernel_and_opaque);
    assert!(r.is_empty(), "{r:?}");
    assert_eq!(cov.unverified_kernel_ops, 3, "expected fCuboid + opExtrude + opBoolean = 3: {cov:?}");
    assert_eq!(cov.opaque_operation_helpers, 1, "expected 1 opaqueHelper call: {cov:?}");
}
