// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Guardian tests for what a helper summary is read from and how far it
//! reaches: the call graph's order (a chain of helpers is read to its end),
//! the `Context` and `Id` parameters found by their types wherever they are,
//! a helper that returns a `Query`, a body returned through a `const`, a
//! parameter array read with `for (var x in p)`, and a helper that performs
//! no operation.

use fs_analysis::{analyze_with_coverage, AnalysisCoverage, Finding, Options};

const STD: &str = "FeatureScript 3132;\nimport(path : \"onshape/std/common.fs\", version : \"3132.0\");\n";
const CUBE: &str = r#"const CUBE = { "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(1, 1, 1) * millimeter };
"#;
const UNION_OF: &str = r#"opBoolean(context, id, {
        "tools" : qUnion([qCreatedBy(bodyIds[0], EntityType.BODY), qCreatedBy(bodyIds[1], EntityType.BODY)]),
        "operationType" : BooleanOperationType.UNION
    });"#;

/// The findings of the two rules about body producers, in source order.
fn body_rules(src: &str) -> (Vec<String>, AnalysisCoverage) {
    let src = format!("{STD}{CUBE}{src}");
    let module = fs_syntax::parse_module(&src).unwrap_or_else(|e| panic!("failed to parse:\n{src}\n{e:?}"));
    let (findings, cov) = analyze_with_coverage(&module, &Options::default());
    let kept: Vec<String> = findings
        .into_iter()
        .filter(|f| matches!(f.rule, "invalid-operation-body-query" | "boolean-union-tools"))
        .map(|f: Finding| f.message)
        .collect();
    (kept, cov)
}

const PRESERVES: &str =
    "which preserves the earliest tool body's identity instead of creating a body under the union ID; query a surviving tool creator";

fn two_bodies_then(tail: &str) -> String {
    format!("export function caller(context is Context, id is Id)\n{{\n    const a = id + \"a\";\n    fCuboid(context, a, CUBE);\n    const b = id + \"b\";\n    fCuboid(context, b, CUBE);\n{tail}\n}}\n")
}

const MOVE_UNION_U: &str = "    opTransform(context, id + \"mv\", { \"bodies\" : qCreatedBy(id + \"u\", EntityType.BODY), \"transform\" : identityTransform() });\n";

#[test]
fn a_chain_of_helpers_is_read_to_its_end() {
    // [1] is a pure UNION helper; [2] returns the ID [1] works under; [3] returns what [2] returns.
    let (found, cov) = body_rules(&format!(
        r#"
export function fuse(context is Context, id is Id, bodyIds is array)
{{
    {UNION_OF}
}}

export function fuseUnder(context is Context, id is Id, bodyIds is array) returns Id
{{
    fuse(context, id + "fuse", bodyIds);
    return id + "fuse";
}}

export function fuseTwice(context is Context, id is Id, bodyIds is array) returns Id
{{
    return fuseUnder(context, id + "inner", bodyIds);
}}

{}"#,
        two_bodies_then(
            "    const u = fuseTwice(context, id + \"x\", [a, b]);\n    \
             opTransform(context, id + \"mv\", { \"bodies\" : qCreatedBy(u, EntityType.BODY), \"transform\" : identityTransform() });\n",
        )
    ));
    assert_eq!(found, [format!("qCreatedBy targets UNION operation id + \"x\" + \"inner\" + \"fuse\", {PRESERVES}")]);
    assert_eq!(cov.opaque_operation_helpers, 0, "no helper of the chain is opaque: {cov:?}");
}

#[test]
fn the_id_and_context_parameters_are_found_wherever_they_are() {
    // The `Id` is the third parameter.
    let (found, _) = body_rules(&format!(
        "export function fuseAt(context is Context, bodyIds is array, id is Id)\n{{\n    {UNION_OF}\n}}\n\n{}",
        two_bodies_then(&format!("    fuseAt(context, [a, b], id + \"u\");\n{MOVE_UNION_U}"))
    ));
    assert_eq!(found, [format!("qCreatedBy targets UNION operation id + \"u\", {PRESERVES}")]);

    // The `Context` is the last parameter.
    let (found, _) = body_rules(&format!(
        "export function fuseCtxLast(id is Id, bodyIds is array, context is Context)\n{{\n    {UNION_OF}\n}}\n\n{}",
        two_bodies_then(&format!("    fuseCtxLast(id + \"u\", [a, b], context);\n{MOVE_UNION_U}"))
    ));
    assert_eq!(found, [format!("qCreatedBy targets UNION operation id + \"u\", {PRESERVES}")]);

    // The `Id` is found by its name where it has no type.
    let (found, _) = body_rules(&format!(
        "export function fuseByName(context is Context, bodyIds is array, id)\n{{\n    {UNION_OF}\n}}\n\n{}",
        two_bodies_then(&format!("    fuseByName(context, [a, b], id + \"u\");\n{MOVE_UNION_U}"))
    ));
    assert_eq!(found, [format!("qCreatedBy targets UNION operation id + \"u\", {PRESERVES}")]);
}

#[test]
fn a_helper_that_returns_a_query_of_its_own_union_is_followed() {
    let (found, _) = body_rules(&format!(
        "{}{}",
        two_bodies_then(
            "    const q = unionQuery(context, id + \"u\", [a, b]);\n    \
             opTransform(context, id + \"mv\", { \"bodies\" : q, \"transform\" : identityTransform() });\n",
        ),
        r#"
export function unionQuery(context is Context, id is Id, bodyIds is array) returns Query
{
    opBoolean(context, id, {
        "tools" : qUnion([qCreatedBy(bodyIds[0], EntityType.BODY), qCreatedBy(bodyIds[1], EntityType.BODY)]),
        "operationType" : BooleanOperationType.UNION
    });
    return qCreatedBy(id, EntityType.BODY);
}
"#
    ));
    assert_eq!(found, [format!("qCreatedBy targets UNION operation id + \"u\", {PRESERVES}")]);
}

#[test]
fn a_helper_that_returns_a_query_of_a_body_the_caller_made_is_followed() {
    const BODY_OF: &str = r#"
export function bodyOf(context is Context, id is Id, bodyId is Id) returns Query
{
    return qCreatedBy(bodyId, EntityType.BODY);
}
"#;
    const CALL: &str = "    const q = bodyOf(context, id, a);\n";
    const MOVE_Q: &str = "    opTransform(context, id + \"mv\", { \"bodies\" : q, \"transform\" : identityTransform() });\n";
    const DELETE_A: &str = "    opDeleteBodies(context, id + \"del\", { \"entities\" : qCreatedBy(a, EntityType.BODY) });\n";
    const DELETED: &str =
        "qCreatedBy targets id + \"a\", a body opDeleteBodies deleted before this query, so the query is empty at regeneration";

    // A live body: nothing to report, and the helper is not opaque.
    let (found, cov) = body_rules(&format!("{}{}", two_bodies_then(&format!("{CALL}{MOVE_Q}")), BODY_OF));
    assert!(found.is_empty(), "{found:?}");
    assert_eq!(cov.opaque_operation_helpers, 0, "the helper performs no operation: {cov:?}");

    // The body stopped existing before the helper asks for it.
    let (found, _) = body_rules(&format!("{}{}", two_bodies_then(&format!("{DELETE_A}{CALL}")), BODY_OF));
    assert_eq!(found, [DELETED]);

    // ... or after, and the query the helper returned is used again.
    let (found, _) = body_rules(&format!("{}{}", two_bodies_then(&format!("{CALL}{DELETE_A}{MOVE_Q}")), BODY_OF));
    assert_eq!(found, [DELETED]);
}

#[test]
fn the_first_of_the_bodies_is_returned_through_a_const() {
    let (found, _) = body_rules(&format!(
        r#"{}
export function makePair(context is Context, pairId is Id) returns Id
{{
    var ids = [];
    const p0 = pairId + "p0";
    fCuboid(context, p0, CUBE);
    ids = append(ids, p0);
    const p1 = pairId + "p1";
    fCuboid(context, p1, CUBE);
    ids = append(ids, p1);
    const first = ids[0];
    return first;
}}
"#,
        two_bodies_then(
            "    const a = makePair(context, id + \"a\");\n    \
             opBoolean(context, id + \"u\", { \"targets\" : qCreatedBy(a, EntityType.BODY), \"tools\" : qCreatedBy(b, EntityType.BODY), \"operationType\" : BooleanOperationType.UNION });\n",
        )
    ));
    assert_eq!(
        found,
        ["UNION target body creator(s) [\"id + \\\"a\\\" (returned)\"] are absent from the tools; every target must also be a tool, or use a tools-only union"]
    );
}

#[test]
fn a_parameter_array_is_read_with_a_for_in_loop() {
    let (found, _) = body_rules(&format!(
        r#"{}
export function moveAll(context is Context, id is Id, bodyIds is array)
{{
    for (var tid in bodyIds)
    {{
        opTransform(context, tid, {{ "bodies" : qCreatedBy(tid, EntityType.BODY), "transform" : identityTransform() }});
    }}
}}
"#,
        two_bodies_then(
            "    opDeleteBodies(context, id + \"del\", { \"entities\" : qCreatedBy(a, EntityType.BODY) });\n    \
             moveAll(context, id, [a, b]);\n",
        )
    ));
    assert_eq!(
        found,
        ["qCreatedBy targets id + \"a\", a body opDeleteBodies deleted before this query, so the query is empty at regeneration"]
    );
}

#[test]
fn what_is_not_known_stays_opaque() {
    // The helper returns the one query or the other: which, is not known.
    let (found, cov) = body_rules(&format!(
        r#"{}
export function eitherBody(context is Context, id is Id, first is boolean) returns Query
{{
    if (first)
    {{
        return qCreatedBy(id + "a", EntityType.BODY);
    }}
    return qCreatedBy(id + "b", EntityType.BODY);
}}
"#,
        two_bodies_then(
            "    const q = eitherBody(context, id + \"u\", true);\n    \
             opTransform(context, id + \"mv\", { \"bodies\" : q, \"transform\" : identityTransform() });\n",
        )
    ));
    assert!(found.is_empty(), "{found:?}");
    // Which query it returns is not read, so the call's value is unknown; it performs no operation, so it is not opaque either.
    assert_eq!(cov.opaque_operation_helpers, 0, "{cov:?}");

    // A name with two overloads.
    let (found, _) = body_rules(&format!(
        r#"
export function fuseEither(context is Context, id is Id, bodyIds is array)
{{
    {UNION_OF}
}}
export function fuseEither(context is Context, id is Id, bodyId is Id)
{{
    opBoolean(context, id, {{ "tools" : qCreatedBy(bodyId, EntityType.BODY), "operationType" : BooleanOperationType.UNION }});
}}
{}"#,
        two_bodies_then(&format!("    fuseEither(context, id + \"u\", [a, b]);\n{MOVE_UNION_U}"))
    ));
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_function_a_constant_holds_is_read_like_a_declared_one() {
    // Called by the constant's name and read from its own body: a pure UNION
    // helper, so a query of the union ID is reported, as for a declared one.
    let union_helpers = [
        format!("export function fuseUnder(context is Context, id is Id, bodyIds is array)\n{{\n    {UNION_OF}\n}}\n"),
        format!("const fuseUnder = function(context is Context, id is Id, bodyIds is array)\n{{\n    {UNION_OF}\n}};\n"),
    ];
    for helpers in &union_helpers {
        let caller = two_bodies_then(&format!("    fuseUnder(context, id + \"u\", [a, b]);\n{MOVE_UNION_U}"));
        let (found, cov) = body_rules(&format!("{helpers}{caller}"));
        assert_eq!(found, [format!("qCreatedBy targets UNION operation id + \"u\", {PRESERVES}")], "{helpers}");
        assert_eq!(cov.opaque_operation_helpers, 0, "{helpers}: {cov:?}");
    }
}

#[test]
fn what_a_function_a_constant_holds_returns_is_read_at_its_call() {
    const HELPERS: &str = r#"
const makeUnder = function(context is Context, id is Id) returns Id
{
    fCuboid(context, id + "b", CUBE);
    return id + "b";
};
"#;
    let (found, cov) = body_rules(&format!(
        "{HELPERS}{}",
        two_bodies_then(
            "    const p = makeUnder(context, id + \"x\");\n    \
             opDeleteBodies(context, id + \"del\", { \"entities\" : qCreatedBy(p, EntityType.BODY) });\n    \
             opTransform(context, id + \"mv\", { \"bodies\" : qCreatedBy(p, EntityType.BODY), \"transform\" : identityTransform() });\n",
        )
    ));
    assert_eq!(cov.opaque_operation_helpers, 0, "the call is not opaque: {cov:?}");
    assert_eq!(
        found,
        ["qCreatedBy targets id + \"x\" + \"b\", a body opDeleteBodies deleted before this query, so the query is empty at regeneration"]
    );
}

#[test]
fn a_lambda_or_a_call_cycle_a_constant_holds_stays_opaque() {
    // A lambda has no signature to read: a call of it is opaque, as before.
    let (found, cov) = body_rules(&format!(
        r#"
const makeUnder = (context is Context, id is Id) => {{ fCuboid(context, id + "l", CUBE); }};
{}"#,
        two_bodies_then("    const p = makeUnder(context, id + \"x\");\n    opDeleteBodies(context, id + \"del\", { \"entities\" : qCreatedBy(p, EntityType.BODY) });\n")
    ));
    assert_eq!(cov.opaque_operation_helpers, 1, "{cov:?}");
    assert!(found.is_empty(), "{found:?}");

    // A function that calls itself, directly or through another, has no summary: as a declared one.
    // Every body of the module is read on its own, so the opaque calls inside the helpers count too:
    // the caller's and `again`'s own; the caller's, `one`'s and `two`'s.
    for (helpers, entry, opaque) in [
        (
            r#"
const again = function(context is Context, id is Id)
{
    again(context, id + "again");
    fCuboid(context, id + "b", CUBE);
};
"#,
            "again",
            2,
        ),
        (
            r#"
const one = function(context is Context, id is Id)
{
    two(context, id + "two");
    fCuboid(context, id + "b", CUBE);
};
const two = function(context is Context, id is Id)
{
    one(context, id + "one");
};
"#,
            "one",
            3,
        ),
    ] {
        let (found, cov) = body_rules(&format!(
            "{helpers}{}",
            two_bodies_then(&format!(
                "    const p = {entry}(context, id + \"x\");\n    opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(p, EntityType.BODY) }});\n"
            ))
        ));
        assert_eq!(cov.opaque_operation_helpers, opaque, "{entry}: {cov:?}");
        assert!(found.is_empty(), "{entry}: {found:?}");
    }

    // The rule matters: read, this helper would say it queries the body it is
    // given, and a deleted body would be reported at the call. In a cycle it
    // has no summary, so nothing is read at the call.
    let (found, cov) = body_rules(&format!(
        r#"
const ping = function(context is Context, id is Id, bodyId is Id)
{{
    opTransform(context, id + "mv", {{ "bodies" : qCreatedBy(bodyId, EntityType.BODY), "transform" : identityTransform() }});
    if (size(qCreatedBy(bodyId, EntityType.BODY)) > 1)
    {{
        ping(context, id + "again", bodyId);
    }}
}};
{}"#,
        two_bodies_then(
            "    opDeleteBodies(context, id + \"del\", { \"entities\" : qCreatedBy(a, EntityType.BODY) });\n    \
             ping(context, id + \"p\", a);\n",
        )
    ));
    assert!(found.is_empty(), "{found:?}");
    assert_eq!(cov.opaque_operation_helpers, 2, "the caller's call and the one inside `ping`: {cov:?}");
}
