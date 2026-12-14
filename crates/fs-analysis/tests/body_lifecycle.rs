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
    let src = format!(
        "{STD}{CUBE}annotation {{ \"Feature Type Name\" : \"F\" }}\nexport const f = defineFeature(function(context is Context, id is Id)\n{{\n{body}\n}});\n"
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
