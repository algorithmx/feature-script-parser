// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Guardian tests for the body-lifecycle model of `operations.rs`: a body that
//! stopped existing (deleted, or consumed as a tool of a boolean whose
//! `keepTools` is off) is not found by a later `qCreatedBy` of its creator.
//!
//! What is reported is what holds whatever the geometry is. A `UNION` merges
//! the tools that intersect or abut and each merged group keeps the identity of
//! its earliest tool (`geomOperations.fs`), so whether a later tool survives
//! is not known here: it is never reported.

use fs_analysis::{analyze_with_coverage, Finding, Options};

const STD: &str = "FeatureScript 3132;\nimport(path : \"onshape/std/common.fs\", version : \"3132.0\");\n";
const CUBE: &str = r#"const CUBE = { "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(1, 1, 1) * millimeter };
"#;

/// The messages of `invalid-operation-body-query` for a feature whose body is
/// `body`, in source order.
fn reported(body: &str) -> Vec<String> {
    reported_with("", body)
}

/// `reported`, for a module that declares `decls` beside the feature.
fn reported_with(decls: &str, body: &str) -> Vec<String> {
    let src = format!(
        "{STD}{CUBE}{decls}annotation {{ \"Feature Type Name\" : \"F\" }}\nexport const f = defineFeature(function(context is Context, id is Id)\n{{\n{body}\n}});\n"
    );
    let module = fs_syntax::parse_module(&src).unwrap_or_else(|e| panic!("failed to parse:\n{src}\n{e:?}"));
    let (findings, _) = analyze_with_coverage(&module, &Options::default());
    findings.into_iter().filter(|f| f.rule == "invalid-operation-body-query").map(|f: Finding| f.message).collect()
}

fn make(a: &str, b: &str) -> String {
    format!(
        "const {a} = id + \"{a}\";\n    fCuboid(context, {a}, CUBE);\n    const {b} = id + \"{b}\";\n    fCuboid(context, {b}, CUBE);\n"
    )
}

#[test]
fn a_deleted_body_is_not_found_by_a_later_query() {
    let found = reported(&format!(
        "{}    opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});\n    \
         opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(a, EntityType.BODY), \"transform\" : identityTransform() }});",
        make("a", "b")
    ));
    assert_eq!(
        found,
        ["qCreatedBy targets id + \"a\", a body opDeleteBodies deleted before this query, so the query is empty at regeneration"]
    );

    // Through a `const` alias, and as one of a union of queries: only the body that stopped existing is reported.
    let found = reported(&format!(
        "{}    const body = qCreatedBy(a, EntityType.BODY);\n    \
         opDeleteBodies(context, id + \"del\", {{ \"entities\" : body }});\n    \
         opTransform(context, id + \"mv\", {{ \"bodies\" : qUnion([body, qCreatedBy(b, EntityType.BODY)]), \"transform\" : identityTransform() }});",
        make("a", "b")
    ));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("qCreatedBy targets id + \"a\", a body opDeleteBodies deleted"), "{found:?}");

    // Deleted as one of several, queried afterwards on its own.
    let found = reported(&format!(
        "{}    opDeleteBodies(context, id + \"del\", {{ \"entities\" : qUnion([qCreatedBy(a, EntityType.BODY), qCreatedBy(b, EntityType.BODY)]) }});\n    \
         opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(b, EntityType.BODY), \"transform\" : identityTransform() }});",
        make("a", "b")
    ));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("qCreatedBy targets id + \"b\", a body opDeleteBodies deleted"), "{found:?}");
}

#[test]
fn a_tool_of_a_subtraction_is_consumed() {
    for operation in ["SUBTRACTION", "SUBTRACT_COMPLEMENT"] {
        // `keepTools` is off by default.
        let found = reported(&format!(
            "{}    opBoolean(context, id + \"cut\", {{ \"targets\" : qCreatedBy(a, EntityType.BODY), \"tools\" : qCreatedBy(b, EntityType.BODY), \"operationType\" : BooleanOperationType.{operation} }});\n    \
             opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(b, EntityType.BODY), \"transform\" : identityTransform() }});",
            make("a", "b")
        ));
        assert_eq!(
            found,
            [format!(
                "qCreatedBy targets id + \"b\", a tool body the {operation} consumed before this query (keepTools is off), so the query is empty at regeneration; keep the tools, or query a body that survives"
            )]
        );

        // Stated, and through a `const` alias of the query.
        let found = reported(&format!(
            "{}    const tool = qCreatedBy(b, EntityType.BODY);\n    \
             opBoolean(context, id + \"cut\", {{ \"targets\" : qCreatedBy(a, EntityType.BODY), \"tools\" : tool, \"operationType\" : BooleanOperationType.{operation}, \"keepTools\" : false }});\n    \
             opTransform(context, id + \"mv\", {{ \"bodies\" : tool, \"transform\" : identityTransform() }});",
            make("a", "b")
        ));
        assert_eq!(found.len(), 1, "{operation}: {found:?}");
        assert!(found[0].contains(&format!("a tool body the {operation} consumed before this query")), "{found:?}");
    }
}

#[test]
fn what_the_operation_deletes_is_read_through_the_module() {
    // The operation read through a `const` is known.
    let found = reported(&format!(
        "{}    const kind = BooleanOperationType.SUBTRACTION;\n    \
         opBoolean(context, id + \"cut\", {{ \"targets\" : qCreatedBy(a, EntityType.BODY), \"tools\" : qCreatedBy(b, EntityType.BODY), \"operationType\" : kind }});\n    \
         opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(b, EntityType.BODY), \"transform\" : identityTransform() }});",
        make("a", "b")
    ));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("a tool body the SUBTRACTION consumed before this query"), "{found:?}");

    // Faces of the body are passed: the operation deletes their owning body.
    let found = reported(&format!(
        "{}    opDeleteBodies(context, id + \"del\", {{ \"entities\" : qEntityFilter(qCreatedBy(a, EntityType.BODY), EntityType.FACE) }});\n    \
         opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(a, EntityType.BODY), \"transform\" : identityTransform() }});",
        make("a", "b")
    ));
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn what_may_still_be_a_body_is_not_reported() {
    // The tools are kept.
    let clean = [
        // `keepTools` is on.
        format!(
            "{}    opBoolean(context, id + \"cut\", {{ \"targets\" : qCreatedBy(a, EntityType.BODY), \"tools\" : qCreatedBy(b, EntityType.BODY), \"operationType\" : BooleanOperationType.SUBTRACTION, \"keepTools\" : true }});\n    \
             opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(b, EntityType.BODY), \"transform\" : identityTransform() }});",
            make("a", "b")
        ),
        // `keepTools` is computed: not known to be off.
        format!(
            "{}    opBoolean(context, id + \"cut\", {{ \"targets\" : qCreatedBy(a, EntityType.BODY), \"tools\" : qCreatedBy(b, EntityType.BODY), \"operationType\" : BooleanOperationType.SUBTRACTION, \"keepTools\" : size([1]) == 2 }});\n    \
             opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(b, EntityType.BODY), \"transform\" : identityTransform() }});",
            make("a", "b")
        ),
        // The operation is not known: it may be a UNION.
        format!(
            "{}    var kind = BooleanOperationType.SUBTRACTION;\n    \
             opBoolean(context, id + \"cut\", {{ \"targets\" : qCreatedBy(a, EntityType.BODY), \"tools\" : qCreatedBy(b, EntityType.BODY), \"operationType\" : kind }});\n    \
             opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(b, EntityType.BODY), \"transform\" : identityTransform() }});",
            make("a", "b")
        ),
        // A UNION: a tool that touches no earlier one keeps its identity.
        format!(
            "{}    opBoolean(context, id + \"u\", {{ \"tools\" : qUnion([qCreatedBy(a, EntityType.BODY), qCreatedBy(b, EntityType.BODY)]), \"operationType\" : BooleanOperationType.UNION }});\n    \
             opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(b, EntityType.BODY), \"transform\" : identityTransform() }});",
            make("a", "b")
        ),
        // The target of a subtraction survives it.
        format!(
            "{}    opBoolean(context, id + \"cut\", {{ \"targets\" : qCreatedBy(a, EntityType.BODY), \"tools\" : qCreatedBy(b, EntityType.BODY), \"operationType\" : BooleanOperationType.SUBTRACTION }});\n    \
             opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(a, EntityType.BODY), \"transform\" : identityTransform() }});",
            make("a", "b")
        ),
        // Queried before it stops existing.
        format!(
            "{}    opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(a, EntityType.BODY), \"transform\" : identityTransform() }});\n    \
             opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});",
            make("a", "b")
        ),
        // Another body is queried.
        format!(
            "{}    opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});\n    \
             opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(b, EntityType.BODY), \"transform\" : identityTransform() }});",
            make("a", "b")
        ),
        // The deletion is in a branch: it may not run.
        format!(
            "{}    if (size([1]) == 2) {{\n        opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});\n    }}\n    \
             opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(a, EntityType.BODY), \"transform\" : identityTransform() }});",
            make("a", "b")
        ),
        // The deletion is in a loop that may not run.
        format!(
            "{}    for (var i = 0; i < 0; i += 1) {{\n        opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});\n    }}\n    \
             opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(a, EntityType.BODY), \"transform\" : identityTransform() }});",
            make("a", "b")
        ),
        // The deletion may fail: it is in a `try`.
        format!(
            "{}    try {{\n        opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});\n    }}\n    \
             opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(a, EntityType.BODY), \"transform\" : identityTransform() }});",
            make("a", "b")
        ),
        // The query is in a sibling branch.
        format!(
            "{}    if (size([1]) == 2) {{\n        opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});\n    }}\n    \
             if (size([1]) == 3) {{\n        opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(a, EntityType.BODY), \"transform\" : identityTransform() }});\n    }}",
            make("a", "b")
        ),
        // Deleted inside the loop, queried in an earlier statement of each iteration.
        format!(
            "{}    for (var i = 0; i < 3; i += 1) {{\n        opTransform(context, id + \"mv\" + i, {{ \"bodies\" : qCreatedBy(a, EntityType.BODY), \"transform\" : identityTransform() }});\n        \
             opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});\n    }}",
            make("a", "b")
        ),
        // The entities are not known to be of the body.
        format!(
            "{}    opDeleteBodies(context, id + \"del\", {{ \"entities\" : qOwnedByBody(qCreatedBy(a, EntityType.BODY)) }});\n    \
             opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(a, EntityType.BODY), \"transform\" : identityTransform() }});",
            make("a", "b")
        ),
    ];
    for (i, src) in clean.iter().enumerate() {
        let found = reported(src);
        assert!(found.is_empty(), "control {i}: {found:?}\n{src}");
    }
}

#[test]
fn a_body_stops_existing_inside_the_branch_that_deletes_it() {
    // Inside the branch the deletion surely precedes the query.
    let found = reported(&format!(
        "{}    if (size([1]) == 2) {{\n        opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});\n        \
         opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(a, EntityType.BODY), \"transform\" : identityTransform() }});\n    }}",
        make("a", "b")
    ));
    assert_eq!(found.len(), 1, "{found:?}");

    // And in each iteration after the deletion.
    let found = reported(&format!(
        "{}    for (var i = 0; i < 3; i += 1) {{\n        opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});\n        \
         opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(a, EntityType.BODY), \"transform\" : identityTransform() }});\n    }}",
        make("a", "b")
    ));
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn a_union_id_keeps_its_own_finding() {
    let found = reported(&format!(
        "{}    opBoolean(context, id + \"u\", {{ \"tools\" : qUnion([qCreatedBy(a, EntityType.BODY), qCreatedBy(b, EntityType.BODY)]), \"operationType\" : BooleanOperationType.UNION }});\n    \
         opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(id + \"u\", EntityType.BODY), \"transform\" : identityTransform() }});",
        make("a", "b")
    ));
    assert_eq!(
        found,
        ["qCreatedBy targets UNION operation id + \"u\", which preserves the earliest tool body's identity instead of creating a body under the union ID; query a surviving tool creator"]
    );
}

/// Four cuboids, made under `id + "a"` to `id + "d"`.
const MADE4: &str = "const a = id + \"a\";\n    fCuboid(context, a, CUBE);\n    const b = id + \"b\";\n    fCuboid(context, b, CUBE);\n    const c = id + \"c\";\n    \
     fCuboid(context, c, CUBE);\n    const d = id + \"d\";\n    fCuboid(context, d, CUBE);\n";

const MOVE: &str = "opTransform(context, id + \"mv\", { \"bodies\" : %BODY%, \"transform\" : identityTransform() });";

#[test]
fn a_query_carried_by_a_var_given_its_value_once_is_followed() {
    // A body the feature deleted, read afterwards through a `var`.
    let found = reported(&format!(
        "{}    var body = qCreatedBy(a, EntityType.BODY);\n    \
         opDeleteBodies(context, id + \"del\", {{ \"entities\" : body }});\n    {}",
        make("a", "b"),
        MOVE.replace("%BODY%", "body")
    ));
    assert_eq!(
        found,
        ["`body` holds the query of id + \"a\", a body opDeleteBodies deleted before this use, so the query is empty at regeneration"]
    );

    // One of a union the `var` holds, and through a second `var`.
    let found = reported(&format!(
        "{}    var both = qUnion([qCreatedBy(a, EntityType.BODY), qCreatedBy(b, EntityType.BODY)]);\n    \
         var again = both;\n    \
         opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});\n    {}",
        make("a", "b"),
        MOVE.replace("%BODY%", "again")
    ));
    assert_eq!(
        found,
        ["`both` holds the query of id + \"a\", a body opDeleteBodies deleted before this use, so the query is empty at regeneration"]
    );

    // The UNION operation's ID.
    let found = reported(&format!(
        "{}    \
         opBoolean(context, id + \"u\", {{ \"targets\" : qCreatedBy(a, EntityType.BODY), \"tools\" : qCreatedBy(b, EntityType.BODY), \
         \"operationType\" : BooleanOperationType.UNION }});\n    \
         var merged = qCreatedBy(id + \"u\", EntityType.BODY);\n    {}",
        make("a", "b"),
        MOVE.replace("%BODY%", "merged")
    ));
    assert_eq!(
        found,
        ["`merged` holds the query of UNION operation id + \"u\", which preserves the earliest tool body's identity instead of creating a body under the union ID; query a surviving tool creator"]
    );

    // The same `var` as two of the queries of one use: reported once.
    let found = reported(&format!(
        "{}    var body = qCreatedBy(a, EntityType.BODY);\n    \
         opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});\n    \
         opModifyCompositePart(context, id + \"mod\", {{ \"composite\" : body, \"toAdd\" : body }});",
        make("a", "b")
    ));
    assert_eq!(found.len(), 1, "{found:#?}");

    // Inside a loop that deletes the body: read after the deletion in the same iteration.
    let found = reported(&format!(
        "{}    for (var i = 0; i < 2; i += 1)\n    {{\n        \
         var body = qCreatedBy(a, EntityType.BODY);\n        \
         opDeleteBodies(context, id + \"del\", {{ \"entities\" : body }});\n        {}\n    }}",
        make("a", "b"),
        MOVE.replace("%BODY%", "body")
    ));
    assert_eq!(
        found,
        ["`body` holds the query of id + \"a\", a body opDeleteBodies deleted before this use, so the query is empty at regeneration"]
    );
}

#[test]
fn a_var_given_another_value_is_not_followed() {
    // Given another value after the deletion: that is what the use reads.
    assert!(reported(&format!(
        "{}    var body = qCreatedBy(a, EntityType.BODY);\n    \
         opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});\n    \
         body = qCreatedBy(b, EntityType.BODY);\n    {}",
        make("a", "b"),
        MOVE.replace("%BODY%", "body")
    ))
    .is_empty());

    // Given its value in a branch: the use may read it, or not.
    assert!(reported(&format!(
        "{}    var body;\n    \
         if (size(evaluateQuery(context, qCreatedBy(a, EntityType.BODY))) > 0)\n    {{\n        body = qCreatedBy(a, EntityType.BODY);\n    }}\n    \
         opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});\n    {}",
        make("a", "b"),
        MOVE.replace("%BODY%", "body")
    ))
    .is_empty());

    // Given its value only after the use.
    assert!(reported(&format!(
        "{}    var body;\n    \
         opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});\n    {}\n    \
         body = qCreatedBy(a, EntityType.BODY);",
        make("a", "b"),
        MOVE.replace("%BODY%", "body")
    ))
    .is_empty());

    // Given its value in a loop, and read after the loop.
    assert!(reported(&format!(
        "{}    var body = qNothing();\n    \
         for (var i = 0; i < 3; i += 1)\n    {{\n        body = qCreatedBy(a, EntityType.BODY);\n    }}\n    \
         opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});\n    {}",
        make("a", "b"),
        MOVE.replace("%BODY%", "body")
    ))
    .is_empty());

    // Given another value in a function of the feature.
    assert!(reported(&format!(
        "{}    var body = qCreatedBy(a, EntityType.BODY);\n    \
         const f = function()\n    {{\n        body = qCreatedBy(b, EntityType.BODY);\n    }};\n    \
         opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});\n    {}",
        make("a", "b"),
        MOVE.replace("%BODY%", "body")
    ))
    .is_empty());

    // Deleted after the use.
    assert!(reported(&format!(
        "{}    var body = qCreatedBy(a, EntityType.BODY);\n    {}\n    \
         opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(a, EntityType.BODY) }});",
        make("a", "b"),
        MOVE.replace("%BODY%", "body")
    ))
    .is_empty());
}

#[test]
fn what_a_helper_deletes_or_consumes_for_its_caller_is_carried_to_the_call() {
    const HELPERS: &str = r#"
function removeOne(context is Context, id is Id, bodyId is Id)
{
    opDeleteBodies(context, id + "del", { "entities" : qCreatedBy(bodyId, EntityType.BODY) });
}
function cutWith(context is Context, id is Id, targetId is Id, toolId is Id)
{
    opBoolean(context, id + "cut", { "targets" : qCreatedBy(targetId, EntityType.BODY), "tools" : qCreatedBy(toolId, EntityType.BODY), "operationType" : BooleanOperationType.SUBTRACTION });
}
function removeAll(context is Context, id is Id, bodyIds is array)
{
    for (var bodyId in bodyIds)
    {
        opDeleteBodies(context, id + "del", { "entities" : qCreatedBy(bodyId, EntityType.BODY) });
    }
}
"#;
    let found = reported_with(
        HELPERS,
        &format!(
            "{MADE4}    \
             removeOne(context, id + \"x\", a);\n    \
             cutWith(context, id + \"y\", c, d);\n    \
             removeAll(context, id + \"z\", [b]);\n    \
             {}{}{}{}",
            MOVE.replace("id + \"mv\"", "id + \"m1\"").replace("%BODY%", "qCreatedBy(a, EntityType.BODY)"),
            MOVE.replace("id + \"mv\"", "id + \"m2\"").replace("%BODY%", "qCreatedBy(b, EntityType.BODY)"),
            MOVE.replace("id + \"mv\"", "id + \"m3\"").replace("%BODY%", "qCreatedBy(d, EntityType.BODY)"),
            MOVE.replace("id + \"mv\"", "id + \"m4\"").replace("%BODY%", "qCreatedBy(c, EntityType.BODY)"),
        ),
    );
    assert_eq!(
        found,
        [
            "qCreatedBy targets id + \"a\", a body opDeleteBodies deleted before this query, so the query is empty at regeneration",
            "qCreatedBy targets id + \"b\", a body opDeleteBodies deleted before this query, so the query is empty at regeneration",
            "qCreatedBy targets id + \"d\", a tool body the SUBTRACTION consumed before this query (keepTools is off), so the query is empty at regeneration; keep the tools, or query a body that survives",
        ]
    );
}

#[test]
fn what_a_helper_may_delete_or_consume_is_not_carried() {
    const HELPERS: &str = r#"
function deleteIfBig(context is Context, id is Id, bodyId is Id)
{
    var box = evBoundingBox(context, { "entities" : qCreatedBy(bodyId, EntityType.BODY) });
    if (box.maxCorner[0] > box.minCorner[0]) { return; }
    opDeleteBodies(context, id + "del", { "entities" : qCreatedBy(bodyId, EntityType.BODY) });
}
function deleteAllButLast(context is Context, id is Id, bodyIds is array)
{
    for (var i = 0; i < size(bodyIds) - 1; i += 1)
    {
        opDeleteBodies(context, id + ("del" ~ i), { "entities" : qCreatedBy(bodyIds[i], EntityType.BODY) });
    }
}
function deleteFaces(context is Context, id is Id, bodyId is Id)
{
    opDeleteBodies(context, id + "del", { "entities" : qEntityFilter(qCreatedBy(bodyId, EntityType.BODY), EntityType.FACE) });
}
function deleteInBranch(context is Context, id is Id, bodyId is Id)
{
    if (size(evaluateQuery(context, qCreatedBy(bodyId, EntityType.BODY))) > 0)
    {
        opDeleteBodies(context, id + "del", { "entities" : qCreatedBy(bodyId, EntityType.BODY) });
    }
}
function removeUntilEmpty(context is Context, id is Id, bodyIds is array)
{
    for (var bodyId in bodyIds)
    {
        if (size(evaluateQuery(context, qCreatedBy(bodyId, EntityType.BODY))) == 0) { return; }
        opDeleteBodies(context, id + "del", { "entities" : qCreatedBy(bodyId, EntityType.BODY) });
    }
}
function removeFirstOnly(context is Context, id is Id, bodyIds is array)
{
    bodyIds = [bodyIds[0]];
    for (var bodyId in bodyIds)
    {
        opDeleteBodies(context, id + "del", { "entities" : qCreatedBy(bodyId, EntityType.BODY) });
    }
}
function replaceFirstThenRemove(context is Context, id is Id, bodyIds is array)
{
    bodyIds[0] = bodyIds[1];
    for (var bodyId in bodyIds)
    {
        opDeleteBodies(context, id + "del", { "entities" : qCreatedBy(bodyId, EntityType.BODY) });
    }
}
function removeOthers(context is Context, id is Id, bodyIds is array)
{
    for (var bodyId in bodyIds)
    {
        bodyId = id;
        opDeleteBodies(context, id + "del", { "entities" : qCreatedBy(bodyId, EntityType.BODY) });
    }
}
function removeOne(context is Context, id is Id, bodyId is Id)
{
    opDeleteBodies(context, id + "del", { "entities" : qCreatedBy(bodyId, EntityType.BODY) });
}
function removeMaybe(context is Context, id is Id, bodyId is Id)
{
    if (size(evaluateQuery(context, qCreatedBy(bodyId, EntityType.BODY))) > 0)
    {
        removeOne(context, id, bodyId);
    }
}
function removeOtherInLoop(context is Context, id is Id, bodyIds is array, otherId is Id)
{
    for (var bodyId in bodyIds)
    {
        opDeleteBodies(context, id + "del", { "entities" : qCreatedBy(otherId, EntityType.BODY) });
    }
}
"#;
    let found = reported_with(
        HELPERS,
        &format!(
            "{MADE4}    \
             deleteIfBig(context, id + \"x\", a);\n    \
             deleteAllButLast(context, id + \"y\", [b, c]);\n    \
             deleteFaces(context, id + \"z\", c);\n    \
             deleteInBranch(context, id + \"w\", d);\n    \
             removeUntilEmpty(context, id + \"v\", [a, b]);\n    \
             removeFirstOnly(context, id + \"u\", [a, b]);\n    \
             replaceFirstThenRemove(context, id + \"t\", [c, d]);\n    \
             removeOthers(context, id + \"s\", [a, b]);\n    \
             removeMaybe(context, id + \"r\", d);\n    \
             removeOtherInLoop(context, id + \"n\", [], c);\n    \
             {}{}{}{}",
            MOVE.replace("id + \"mv\"", "id + \"m1\"").replace("%BODY%", "qCreatedBy(a, EntityType.BODY)"),
            MOVE.replace("id + \"mv\"", "id + \"m2\"").replace("%BODY%", "qCreatedBy(b, EntityType.BODY)"),
            MOVE.replace("id + \"mv\"", "id + \"m3\"").replace("%BODY%", "qCreatedBy(c, EntityType.BODY)"),
            MOVE.replace("id + \"mv\"", "id + \"m4\"").replace("%BODY%", "qCreatedBy(d, EntityType.BODY)"),
        ),
    );
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn what_a_helper_ends_through_another_helper_is_carried_too() {
    const HELPERS: &str = r#"
function removeOne(context is Context, id is Id, bodyId is Id)
{
    opDeleteBodies(context, id + "del", { "entities" : qCreatedBy(bodyId, EntityType.BODY) });
}
function removeTwo(context is Context, id is Id, first is Id, second is Id)
{
    removeOne(context, id + "first", first);
    removeOne(context, id + "second", second);
}
function removeAll(context is Context, id is Id, bodyIds is array)
{
    for (var bodyId in bodyIds)
    {
        opDeleteBodies(context, id + "del", { "entities" : qCreatedBy(bodyId, EntityType.BODY) });
    }
}
function removeEvery(context is Context, id is Id, bodyIds is array)
{
    removeAll(context, id, bodyIds);
}
function removeEachOf(context is Context, id is Id, bodyIds is array)
{
    for (var bodyId in bodyIds)
    {
        removeOne(context, id + "one", bodyId);
    }
}
function cutWith(context is Context, id is Id, targetId is Id, toolId is Id)
{
    opBoolean(context, id + "cut", { "targets" : qCreatedBy(targetId, EntityType.BODY), "tools" : qCreatedBy(toolId, EntityType.BODY), "operationType" : BooleanOperationType.SUBTRACTION });
}
function cutThenRemove(context is Context, id is Id, targetId is Id, toolId is Id)
{
    cutWith(context, id + "cut", targetId, toolId);
    removeOne(context, id + "remove", targetId);
}
"#;
    let found = reported_with(
        HELPERS,
        &format!(
            "{MADE4}    \
             removeTwo(context, id + \"p\", a, b);\n    \
             removeEvery(context, id + \"q\", [c]);\n    \
             removeEachOf(context, id + \"e\", [d]);\n    \
             cutThenRemove(context, id + \"cut\", b, d);\n    \
             {}{}{}{}",
            MOVE.replace("id + \"mv\"", "id + \"m1\"").replace("%BODY%", "qCreatedBy(a, EntityType.BODY)"),
            MOVE.replace("id + \"mv\"", "id + \"m2\"").replace("%BODY%", "qCreatedBy(b, EntityType.BODY)"),
            MOVE.replace("id + \"mv\"", "id + \"m3\"").replace("%BODY%", "qCreatedBy(c, EntityType.BODY)"),
            MOVE.replace("id + \"mv\"", "id + \"m4\"").replace("%BODY%", "qCreatedBy(d, EntityType.BODY)"),
        ),
    );
    assert_eq!(
        found,
        [
            "qCreatedBy targets id + \"a\", a body opDeleteBodies deleted before this query, so the query is empty at regeneration",
            "qCreatedBy targets id + \"b\", a body opDeleteBodies deleted before this query, so the query is empty at regeneration",
            "qCreatedBy targets id + \"c\", a body opDeleteBodies deleted before this query, so the query is empty at regeneration",
            "qCreatedBy targets id + \"d\", a tool body the SUBTRACTION consumed before this query (keepTools is off), so the query is empty at regeneration; keep the tools, or query a body that survives"
        ]
    );
}

#[test]
fn an_id_whose_number_part_is_a_constant_or_an_expression_is_read() {
    // `id + 2` names a body the model follows. The same number through a
    // constant, an expression or a negation names the same ID.
    const READ: [&str; 1] =
        ["qCreatedBy targets id + \"2\", a body opDeleteBodies deleted before this query, so the query is empty at regeneration"];
    let body = |decls: &str, part: &str| {
        format!(
            "{decls}    const p = id + {part};\n    fCuboid(context, p, CUBE);\n    \
             opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(p, EntityType.BODY) }});\n    \
             opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(p, EntityType.BODY), \"transform\" : identityTransform() }});"
        )
    };
    assert_eq!(reported(&body("", "2")), READ);
    for (decls, part) in [
        ("const N = 2;\n", "N"),
        ("", "(1 + 1)"),
        ("const HALF = 1;\n", "(HALF + HALF)"),
        ("", "8 / 2 / 2"),
        ("const NEG = -2;\n", "-NEG"),
        ("const FOUR = 4;\nconst TWO = FOUR / 2;\n", "TWO"),
    ] {
        assert_eq!(reported(&body(decls, part)), READ, "{part}");
    }
    // Joined one after the other: `id + 1 + 1` is `(id + 1) + 1`, two parts.
    assert_eq!(
        reported(&body("", "1 + 1")),
        ["qCreatedBy targets id + \"1\" + \"1\", a body opDeleteBodies deleted before this query, so the query is empty at regeneration"]
    );
    // A constant of the module, and one through another.
    assert_eq!(reported_with("const N = 2;\n", &body("", "N")), READ);
    assert_eq!(reported_with("const N = 2;\nconst SAME = N;\n", &body("", "SAME")), READ);

    // What is not an ID part stays unread: a value with units, a number that is
    // not whole, a `var`, and a division that has no value.
    for (decls, part) in [
        ("const LEN = 2 * millimeter;\n", "LEN"),
        ("", "1.5"),
        ("var n = 2;\n", "n"),
        ("", "1 / 0"),
        ("const THREE = 3;\n", "THREE - THREE + 1.5"),
    ] {
        assert!(reported(&body(decls, part)).is_empty(), "{part}");
    }
    // A number a caller gives is not known where the helper is read.
    const BY_CALLER: &str = r#"
export function makeUnder(context is Context, id is Id, n is number)
{
    const p = id + n;
    fCuboid(context, p, CUBE);
    opDeleteBodies(context, id + "del", { "entities" : qCreatedBy(p, EntityType.BODY) });
    opTransform(context, id + "mv", { "bodies" : qCreatedBy(p, EntityType.BODY), "transform" : identityTransform() });
}
"#;
    assert!(reported_with(BY_CALLER, "    makeUnder(context, id + \"x\", 2);\n").is_empty());
}

#[test]
fn a_constant_of_the_module_that_holds_an_id_is_read() {
    // A constant whose value is an ID, not a literal: the folder has no value for it, and the
    // pass reads the initializer itself.
    const DELETED: &str = ", a body opDeleteBodies deleted before this query, so the query is empty at regeneration";
    let body = "    fCuboid(context, PART, CUBE);\n    \
             opDeleteBodies(context, id + \"del\", { \"entities\" : qCreatedBy(PART, EntityType.BODY) });\n    \
             opTransform(context, id + \"mv\", { \"bodies\" : qCreatedBy(PART, EntityType.BODY), \"transform\" : identityTransform() });";
    assert_eq!(reported_with("const PART = makeId(\"part\");\n", body), [format!("qCreatedBy targets makeId(\"part\"){DELETED}")]);
    assert_eq!(
        reported_with("const PART = makeId(\"part\");\nconst SAME = PART;\n", body),
        [format!("qCreatedBy targets makeId(\"part\"){DELETED}")]
    );
}

#[test]
fn a_wildcard_is_not_an_id_part() {
    // `ANY_ID` is `*`: an ID with it for a part covers IDs the pass cannot name, so `id + ANY_ID` is no ID here.
    let body = "    const p = id + ANY_ID;\n    \
             fCuboid(context, p, CUBE);\n    \
             opDeleteBodies(context, id + \"del\", { \"entities\" : qCreatedBy(p, EntityType.BODY) });\n    \
             opTransform(context, id + \"mv\", { \"bodies\" : qCreatedBy(p, EntityType.BODY), \"transform\" : identityTransform() });";
    assert!(reported(body).is_empty());
}

#[test]
fn a_binding_of_the_body_hides_the_constants_of_the_module() {
    // A binding of the body under the name of a constant of the module: the constant of the
    // module is not read in that body.
    const DELETED: &str = ", a body opDeleteBodies deleted before this query, so the query is empty at regeneration";
    let body = |shadow: &str| {
        format!(
            "{shadow}    const p = id + S;\n    fCuboid(context, p, CUBE);\n    \
             opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(p, EntityType.BODY) }});\n    \
             opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(p, EntityType.BODY), \"transform\" : identityTransform() }});"
        )
    };
    const DECLS: &str = "const S = \"a\";\n";
    assert_eq!(reported_with(DECLS, &body("")), [format!("qCreatedBy targets id + \"a\"{DELETED}")], "the control");
    // A constant of the body under that name is read with its own value.
    assert_eq!(reported_with(DECLS, &body("    const S = \"b\";\n")), [format!("qCreatedBy targets id + \"b\"{DELETED}")]);
    // A variable of the body under that name hides the constant, and has no value the pass reads.
    for shadow in ["    var S = \"b\";\n", "    var S;\n"] {
        assert!(reported_with(DECLS, &body(shadow)).is_empty(), "{shadow}");
    }
}

#[test]
fn a_string_id_part_keeps_being_read() {
    const DELETED: &str = ", a body opDeleteBodies deleted before this query, so the query is empty at regeneration";
    let body = |decls: &str, id: &str| {
        format!(
            "{decls}    const p = {id};\n    fCuboid(context, p, CUBE);\n    \
             opDeleteBodies(context, id + \"del\", {{ \"entities\" : qCreatedBy(p, EntityType.BODY) }});\n    \
             opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(p, EntityType.BODY), \"transform\" : identityTransform() }});"
        )
    };
    for (decls, id, target) in [
        ("", "id + \"a\"", "id + \"a\""),
        ("const S = \"a\";\n", "id + S", "id + \"a\""),
        ("const S = \"a\";\nconst T = S ~ \"b\";\n", "id + T", "id + \"ab\""),
        ("const A = \"a\";\nconst B = \"b\";\n", "id + (A ~ B ~ \"c\")", "id + \"abc\""),
        ("const S = \"x\";\nconst NAME = \"a\";\n", "makeId(NAME ~ S)", "makeId(\"ax\")"),
    ] {
        assert_eq!(reported(&body(decls, id)), [format!("qCreatedBy targets {target}{DELETED}")], "{id}");
    }
    // A constant of the module.
    assert_eq!(
        reported_with("const NAME = \"a\";\n", &body("", "makeId(NAME ~ \"x\")")),
        [format!("qCreatedBy targets makeId(\"ax\"){DELETED}")]
    );
    // A name that starts with `*` is not an ID.
    assert!(reported_with("const S = \"*a\";\n", &body("", "makeId(S)")).is_empty());
}
