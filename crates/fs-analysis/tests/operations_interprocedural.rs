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

/// The findings of the two rules about body producers, in source order.
fn body_rules(src: &str) -> (Vec<fs_analysis::Finding>, AnalysisCoverage) {
    let module = fs_syntax::parse_module(src).unwrap_or_else(|e| panic!("failed to parse:\n{src}\n{e:?}"));
    let (findings, cov) = analyze_with_coverage(&module, &Options::default());
    let kept: Vec<_> = findings.into_iter().filter(|f| matches!(f.rule, "invalid-operation-body-query" | "boolean-union-tools")).collect();
    (kept, cov)
}

/// Helpers that are summarized but are not pure-UNION helpers: each also
/// performs an operation of another kind, so a call records an opaque prefix
/// under the call's ID beside what the helper returns.
const SUMMARIZED_HELPERS: &str = r#"
const CUBE = { "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(1, 1, 1) * millimeter };

// Returns the ID of the tools-only UNION it performs.
export function fuseUnderId(context is Context, unionId is Id, bodyIds is array) returns Id
{
    fCuboid(context, unionId + "base", CUBE);
    var tools = [];
    for (var i = 0; i < size(bodyIds); i += 1)
    {
        tools = append(tools, qCreatedBy(bodyIds[i], EntityType.BODY));
    }
    opBoolean(context, unionId + "fuse", {
        "tools" : qUnion(tools),
        "operationType" : BooleanOperationType.UNION
    });
    return unionId + "fuse";
}

// Returns the first of the two bodies it makes (`arr[0]`).
export function makePair(context is Context, pairId is Id) returns Id
{
    var ids = [];
    const p0 = pairId + "p0";
    fCuboid(context, p0, CUBE);
    ids = append(ids, p0);
    const p1 = pairId + "p1";
    fCuboid(context, p1, CUBE);
    ids = append(ids, p1);
    return ids[0];
}

// Returns the ID of the body it makes.
export function makeSolid(context is Context, partId is Id) returns Id
{
    fCuboid(context, partId + "solid", CUBE);
    opTransform(context, partId + "move", { "bodies" : qCreatedBy(partId + "solid", EntityType.BODY), "transform" : identityTransform() });
    return partId + "solid";
}
"#;

#[test]
fn helper_returned_ids_are_not_masked_by_their_own_call() {
    // The opaque prefix of `fuseUnderId(context, id + "x", ...)` covers the
    // unknown descendants of `id + "x"`, not the UNION the helper returns.
    let query_union = format!(
        r#"{STD}{SUMMARIZED_HELPERS}
export function caller(context is Context, id is Id)
{{
    const a = id + "a";
    fCuboid(context, a, CUBE);
    const b = id + "b";
    fCuboid(context, b, CUBE);
    const u = fuseUnderId(context, id + "x", [a, b]);
    opTransform(context, id + "mv", {{ "bodies" : qCreatedBy(u, EntityType.BODY), "transform" : identityTransform() }});
}}
"#
    );
    let (found, cov) = body_rules(&query_union);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule, "invalid-operation-body-query");
    assert!(found[0].message.contains("qCreatedBy targets UNION operation id + \"x\" + \"fuse\""), "{found:?}");
    assert_eq!(cov.opaque_operation_helpers, 0, "summarized helpers are not opaque: {cov:?}");

    // ... and not the body `makePair` returns, which is a union target here.
    let target_missing = format!(
        r#"{STD}{SUMMARIZED_HELPERS}
export function caller(context is Context, id is Id)
{{
    const a = makePair(context, id + "a");
    const b = makePair(context, id + "b");
    opBoolean(context, id + "u", {{
        "targets" : qCreatedBy(a, EntityType.BODY),
        "tools" : qCreatedBy(b, EntityType.BODY),
        "operationType" : BooleanOperationType.UNION
    }});
}}
"#
    );
    let (found, _) = body_rules(&target_missing);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule, "boolean-union-tools");
    assert_eq!(
        found[0].message,
        "UNION target body creator(s) [\"id + \\\"a\\\" (returned)\"] are absent from the tools; every target must also be a tool, or use a tools-only union"
    );
}

#[test]
fn returned_bodies_used_correctly_stay_clean_and_unknown_descendants_stay_masked() {
    let clean = format!(
        r#"{STD}{SUMMARIZED_HELPERS}
export function caller(context is Context, id is Id)
{{
    const a = makePair(context, id + "a");
    const b = makePair(context, id + "b");
    opBoolean(context, id + "u", {{
        "targets" : qCreatedBy(a, EntityType.BODY),
        "tools" : qUnion([qCreatedBy(a, EntityType.BODY), qCreatedBy(b, EntityType.BODY)]),
        "operationType" : BooleanOperationType.UNION
    }});
    const s = makeSolid(context, id + "s");
    opTransform(context, id + "mv", {{ "bodies" : qCreatedBy(s, EntityType.BODY), "transform" : identityTransform() }});
}}
"#
    );
    let (r, cov) = run(&clean);
    assert!(r.is_empty(), "{r:?}");
    assert_eq!(cov.opaque_operation_helpers, 0, "{cov:?}");

    // The call's opaque prefix still covers what the helper may have created
    // under its ID and did not return: `id + "s" + "move"` is opaque there, so
    // the near miss `id + "s" + "solidd"` is not suggested.
    let masked = format!(
        r#"{STD}{SUMMARIZED_HELPERS}
export function caller(context is Context, id is Id)
{{
    const s = makeSolid(context, id + "s");
    opTransform(context, id + "mv", {{ "bodies" : qCreatedBy(s, EntityType.BODY), "transform" : identityTransform() }});
    opTransform(context, id + "mv2", {{ "bodies" : qCreatedBy(id + "s" + "solidd", EntityType.BODY), "transform" : identityTransform() }});
}}
"#
    );
    let (r, _) = run(&masked);
    assert!(r.is_empty(), "an unknown descendant of the call's ID stays masked: {r:?}");

    // Only the call's own prefix spares what the call is known to produce. An
    // opaque helper given a shorter ID (`makeThings(context, id)`) may have
    // made a body exactly at `id + "x" + "fuse"`, so that UNION is not concluded.
    // Opaque is a helper that cannot be read to its end: `makeThings` calls itself.
    let shorter_opaque = format!(
        r#"{STD}{SUMMARIZED_HELPERS}
function makeThings(ctx is Context, i is Id)
{{
    if (i == "")
    {{
        makeThings(ctx, i + "x");
    }}
}}

export function caller(context is Context, id is Id)
{{
    const a = id + "a";
    fCuboid(context, a, CUBE);
    const b = id + "b";
    fCuboid(context, b, CUBE);
    const u = fuseUnderId(context, id + "x", [a, b]);
    makeThings(context, id);
    opTransform(context, id + "mv", {{ "bodies" : qCreatedBy(u, EntityType.BODY), "transform" : identityTransform() }});
}}
"#
    );
    let (r, cov) = run(&shorter_opaque);
    assert!(r.is_empty(), "a shorter opaque prefix still masks a helper-returned ID: {r:?}");
    // Opaque in the body that calls it, and inside its own body.
    assert_eq!(cov.opaque_operation_helpers, 2, "makeThings is opaque: {cov:?}");

    // A helper read to do nothing made no body anywhere: nothing of it masks the UNION another helper returned.
    let does_nothing = format!(
        r#"{STD}{SUMMARIZED_HELPERS}
function makeNothing(ctx is Context, i is Id) {{}}

export function caller(context is Context, id is Id)
{{
    const a = id + "a";
    fCuboid(context, a, CUBE);
    const b = id + "b";
    fCuboid(context, b, CUBE);
    const u = fuseUnderId(context, id + "x", [a, b]);
    makeNothing(context, id);
    opTransform(context, id + "mv", {{ "bodies" : qCreatedBy(u, EntityType.BODY), "transform" : identityTransform() }});
}}
"#
    );
    let (r, cov) = run(&does_nothing);
    assert_eq!(r, ["invalid-operation-body-query"], "{r:?}");
    assert_eq!(cov.opaque_operation_helpers, 0, "a helper that does nothing is not opaque: {cov:?}");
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

/// A call that no one helper of the module answers is read as a callee the
/// module does not declare: its `Context` and `Id` are the first two
/// arguments, and it is opaque. Two functions under one name, with the
/// `Context` first in one of them and second in the other, in both orders of
/// declaration; and a function of the body under a function of the module's
/// name, the `Context` second in the module's.
#[test]
fn a_call_no_one_helper_answers_is_read_by_convention() {
    const CUBE: &str = "const CUBE = { \"corner1\" : vector(0, 0, 0) * millimeter, \"corner2\" : vector(1, 1, 1) * millimeter };\n";
    const CONTEXT_FIRST: &str = "function twice(context is Context, id is Id) { fCuboid(context, id + \"x\", CUBE); }\n";
    const CONTEXT_SECOND: &str = "function twice(id is Id, context is Context) { fCuboid(context, id + \"y\", CUBE); }\n";
    for decls in [format!("{CONTEXT_FIRST}{CONTEXT_SECOND}"), format!("{CONTEXT_SECOND}{CONTEXT_FIRST}")] {
        for (call, said) in
            [("twice(context, id + \"a\");", "the `Context` first"), ("twice(id + \"a\", context);", "the `Context` second")]
        {
            let src = format!("{STD}{CUBE}{decls}export function caller(context is Context, id is Id)\n{{\n    {call}\n}}\n");
            let (found, cov) = run(&src);
            assert!(found.is_empty(), "{said}: {found:?}");
            // Only the call whose `Context` is the first argument is read.
            let expected = usize::from(said.ends_with("first"));
            assert_eq!(cov.opaque_operation_helpers, expected, "{said}: {cov:?}");
        }
    }

    let local = format!(
        "{STD}{CUBE}{CONTEXT_SECOND}export function caller(context is Context, id is Id)\n{{\n    \
         const twice = function(context is Context, id is Id) {{ fCuboid(context, id + \"z\", CUBE); }};\n    twice(context, id + \"a\");\n}}\n"
    );
    let (found, cov) = run(&local);
    // The module's `twice` is unused here, and nothing else is said.
    assert!(found.iter().all(|r| r == "unused-declaration"), "{found:?}");
    assert_eq!(cov.opaque_operation_helpers, 1, "the call of the body's own function under a helper's name: {cov:?}");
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

const CONSUMED: &str = "qCreatedBy targets id + \"b\", a tool body the SUBTRACTION consumed before this query (keepTools is off), so the query is empty at regeneration; keep the tools, or query a body that survives";

/// A SUBTRACTION of one cuboid from another, with `keepTools` as given; a transform reads the tool afterwards.
fn cut(decls: &str, operation: &str, keep: &str) -> String {
    format!(
        "{STD}{decls}export function f(context is Context, id is Id)\n{{\n    \
         const OFF = false;\n    const ON = true;\n    const UNSET = undefined;\n    \
         const a = id + \"a\";\n    \
         fCuboid(context, a, {{ \"corner1\" : vector(0, 0, 0) * millimeter, \"corner2\" : vector(1, 1, 1) * millimeter }});\n    \
         const b = id + \"b\";\n    \
         fCuboid(context, b, {{ \"corner1\" : vector(0, 0, 0) * millimeter, \"corner2\" : vector(1, 1, 1) * millimeter }});\n    \
         opBoolean(context, id + \"cut\", {{ \"targets\" : qCreatedBy(a, EntityType.BODY), \"tools\" : qCreatedBy(b, EntityType.BODY), \"operationType\" : {operation}, \"keepTools\" : {keep} }});\n    \
         opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(b, EntityType.BODY), \"transform\" : identityTransform() }});\n}}\n"
    )
}

fn messages(src: &str) -> Vec<String> {
    body_rules(src).0.into_iter().map(|f| f.message).collect()
}

#[test]
fn literals_through_constants_keep_their_reading() {
    // The operation through a constant of the module; `keepTools` off through a
    // constant or `undefined`: the tool is consumed.
    for (decls, operation) in [
        ("", "BooleanOperationType.SUBTRACTION"),
        ("const OP = BooleanOperationType.SUBTRACTION;\n", "OP"),
        ("const OP = BooleanOperationType.SUBTRACTION;\nconst SAME = OP;\n", "SAME"),
    ] {
        for (keep_decls, keep) in [("", "false"), ("", "OFF"), ("", "UNSET"), ("", "undefined"), ("const KEEP = false;\n", "KEEP")] {
            assert_eq!(messages(&cut(&format!("{decls}{keep_decls}"), operation, keep)), [CONSUMED], "{operation} with keepTools {keep}");
        }
    }
    // Kept: the tools survive, and nothing is reported.
    for keep in ["true", "ON"] {
        assert!(messages(&cut("", "BooleanOperationType.SUBTRACTION", keep)).is_empty(), "keepTools {keep}");
    }
    // An enum of the module is not the operation, whatever its member is called.
    assert!(messages(&cut("enum Kind { SUBTRACTION }\nconst OP = Kind.SUBTRACTION;\n", "OP", "false")).is_empty());
    // A value that is not known leaves the tools' fate unknown.
    for (decls, keep) in [("var v = false;\n", "v"), ("var v = 1;\nconst ONE = 1;\n", "ONE == v")] {
        assert!(messages(&cut(decls, "BooleanOperationType.SUBTRACTION", keep)).is_empty(), "keepTools {keep}");
    }
}

/// A `keepTools` and an operation type that a comparison, a boolean operation
/// or a ternary selects are read: the tools are consumed or kept accordingly.
#[test]
fn a_value_a_comparison_or_a_ternary_selects_is_read() {
    const DECLS: &str = "const ONE = 1;\nconst OFF = false;\n";
    const SUBTRACTION: &str = "BooleanOperationType.SUBTRACTION";
    // `keepTools` false through a comparison, boolean logic or a ternary: the tool is consumed.
    for keep in ["ONE == 2", "!(ONE == 1)", "ONE > 1 && true", "ONE > 1 || false", "OFF ? true : false", "undefined ?? false"] {
        assert_eq!(messages(&cut(DECLS, SUBTRACTION, keep)), [CONSUMED], "keepTools {keep}");
    }
    // The operation through a ternary.
    assert_eq!(messages(&cut(DECLS, "ONE == 1 ? BooleanOperationType.SUBTRACTION : BooleanOperationType.UNION", "OFF")), [CONSUMED]);
    // Kept: the tools survive, and nothing is reported.
    for keep in ["ONE == 1", "ONE > 1 || true", "undefined ?? true", "true ? true : false"] {
        assert!(messages(&cut(DECLS, SUBTRACTION, keep)).is_empty(), "keepTools {keep}");
    }
    // The other branch of the ternary is the operation: a union keeps its tools, so the tool is not consumed.
    let union = messages(&cut(DECLS, "ONE == 2 ? BooleanOperationType.SUBTRACTION : BooleanOperationType.UNION", "OFF"));
    assert!(union.iter().all(|m| m != CONSUMED), "{union:?}");
}

#[test]
fn a_helper_may_return_an_id_built_from_a_number() {
    const HELPERS: &str = r#"
export function makeUnder(context is Context, id is Id) returns Id
{
    const N = 1;
    fCuboid(context, id + N, CUBE);
    return id + N;
}
export function f(context is Context, id is Id)
{
    const p = makeUnder(context, id + "x");
    opDeleteBodies(context, id + "del", { "entities" : qCreatedBy(p, EntityType.BODY) });
    opTransform(context, id + "mv", { "bodies" : qCreatedBy(p, EntityType.BODY), "transform" : identityTransform() });
}
"#;
    let (found, cov) = body_rules(&format!(
        "{STD}const CUBE = {{ \"corner1\" : vector(0, 0, 0) * millimeter, \"corner2\" : vector(1, 1, 1) * millimeter }};\n{HELPERS}"
    ));
    assert_eq!(cov.opaque_operation_helpers, 0, "what the helper returns is read: {cov:?}");
    let messages: Vec<String> = found.into_iter().map(|f| f.message).collect();
    assert_eq!(
        messages,
        ["qCreatedBy targets id + \"x\" + \"1\", a body opDeleteBodies deleted before this query, so the query is empty at regeneration"]
    );
}
