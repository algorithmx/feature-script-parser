// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Metamorphic control-flow invariance and dominance matrix.
//!
//! Takes canonical FeatureScript producer/consumer pairs and systematically wraps
//! the producer, the consumer, or both in statement-level and expression-level
//! control flow (`if`, `else`, `for`, `for-in`, `while`, `try/catch`, `try(...)`,
//! plain `{ ... }` lexical block, and helper `function` bodies).
//!
//! Guards against blanket "dynamic control-flow" flags that either:
//! - suppress call-local or negative-identity contracts (false negatives), or
//! - treat non-dominating conditional producers as guaranteed (false positives).

use fs_analysis::{analyze, Options};

const STD: &str = "FeatureScript 3132;\nimport(path : \"onshape/std/common.fs\", version : \"3132.0\");\n";

fn lint_rules(src: &str) -> Vec<String> {
    let module = fs_syntax::parse_module(src).unwrap_or_else(|e| panic!("failed to parse:\n{src}\nerror: {e:?}"));
    analyze(&module, &Options::default()).into_iter().map(|f| f.rule.to_string()).collect()
}

fn in_feature(body: &str) -> String {
    format!(
        "{STD}annotation {{ \"Feature Type Name\" : \"Meta\" }}
export const meta = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {{
        annotation {{ \"Name\" : \"Flag\" }}
        definition.flag is boolean;
    }}
    {{
{body}
    }});
"
    )
}

fn in_helper(body: &str) -> String {
    format!(
        "{STD}export function metaHelper(context is Context, id is Id, definition is map)
{{
{body}
}}
"
    )
}

#[derive(Clone, Copy, Debug)]
struct Wrapper {
    name: &'static str,
    dominates_after: bool,
    prefix: &'static str,
    suffix: &'static str,
}

const WRAPPERS: &[Wrapper] = &[
    Wrapper { name: "straight", dominates_after: true, prefix: "", suffix: "" },
    Wrapper { name: "plain_block", dominates_after: true, prefix: "{\n", suffix: "\n}" },
    Wrapper { name: "if_then", dominates_after: false, prefix: "if (definition.flag) {\n", suffix: "\n}" },
    Wrapper { name: "if_else", dominates_after: false, prefix: "if (definition.flag) {} else {\n", suffix: "\n}" },
    Wrapper { name: "c_for", dominates_after: false, prefix: "for (var _k = 0; _k < 1; _k += 1) {\n    println(_k);\n", suffix: "\n}" },
    Wrapper { name: "for_in", dominates_after: false, prefix: "for (var _item in [0]) {\n    println(_item);\n", suffix: "\n}" },
    Wrapper { name: "while_loop", dominates_after: false, prefix: "while (definition.flag) {\n", suffix: "\n}" },
    Wrapper { name: "try_block", dominates_after: false, prefix: "try {\n", suffix: "\n}" },
    Wrapper { name: "catch_block", dominates_after: false, prefix: "try { throw 1; } catch {\n", suffix: "\n}" },
];

fn wrap(w: &Wrapper, code: &str) -> String {
    if w.prefix.is_empty() && w.suffix.is_empty() {
        code.to_string()
    } else {
        format!("{}{code}{}", w.prefix, w.suffix)
    }
}

/// 1. Call-local contracts must hold identically inside every control-flow wrapper
///    and inside both `defineFeature` and helper `function` bodies.
#[test]
fn call_local_contracts_are_control_flow_invariant() {
    let cases: &[(&str, &str, &str, bool)] = &[
        (
            "pattern-mismatch",
            r#"opPattern(context, id + "p", { "entities" : qNothing(), "transforms" : [identityTransform(), identityTransform()], "instanceNames" : ["a"] });"#,
            "pattern-instance-name-count",
            true,
        ),
        (
            "pattern-matching-control",
            r#"opPattern(context, id + "p", { "entities" : qNothing(), "transforms" : [identityTransform(), identityTransform()], "instanceNames" : ["a", "b"] });"#,
            "pattern-instance-name-count",
            false,
        ),
        (
            "conditional-def-field",
            r#"opExtrude(context, id + "e", { "entities" : qNothing(), "direction" : Z_DIRECTION, "endBound" : BoundingType.BLIND });"#,
            "missing-conditional-definition-field",
            true,
        ),
        (
            "def-field-type",
            r#"opExtrude(context, id + "e", { "entities" : "notAQuery", "direction" : Z_DIRECTION, "endBound" : BoundingType.THROUGH_ALL });"#,
            "definition-field-type",
            true,
        ),
        ("call-arity", r#"opTransform(context, id + "t");"#, "call-arity", true),
    ];

    for &(label, stmt, expected_rule, should_fire) in cases {
        for w in WRAPPERS {
            let body = wrap(w, stmt);
            for (host_name, src) in [("feature", in_feature(&body)), ("helper", in_helper(&body))] {
                let got = lint_rules(&src);
                assert_eq!(
                    got.iter().any(|r| r == expected_rule),
                    should_fire,
                    "case={label} wrapper={} host={host_name}: expected {expected_rule}={should_fire}, got {got:?}\n{src}",
                    w.name
                );
            }
        }
    }
}

/// 2. Negative identity contract: destructive `opBoolean(..., UNION)` never creates
///    a body under its own ID, whether the producer is conditional, the consumer is
///    conditional, or both share a branch (including expression-level `try(...)`).
#[test]
fn destructive_union_body_query_is_invariant_across_producer_and_consumer_wrappers() {
    let setup = r#"fCuboid(context, id + "a", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
fCuboid(context, id + "b", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });"#;
    let union_op = r#"opBoolean(context, id + "fuse", { "tools" : qUnion([qCreatedBy(id + "a", EntityType.BODY), qCreatedBy(id + "b", EntityType.BODY)]), "operationType" : BooleanOperationType.UNION });"#;
    let bad_consumer =
        r#"opTransform(context, id + "mv", { "bodies" : qCreatedBy(id + "fuse", EntityType.BODY), "transform" : identityTransform() });"#;
    let good_consumer =
        r#"opTransform(context, id + "mv", { "bodies" : qCreatedBy(id + "a", EntityType.BODY), "transform" : identityTransform() });"#;

    for wp in WRAPPERS {
        for wc in WRAPPERS {
            let bad_body = format!("{setup}\n{}\n{}", wrap(wp, union_op), wrap(wc, bad_consumer));
            for (host, src) in [("feature", in_feature(&bad_body)), ("helper", in_helper(&bad_body))] {
                let got = lint_rules(&src);
                assert!(
                    got.iter().any(|r| r == "invalid-operation-body-query"),
                    "producer={} consumer={} host={host}: expected invalid-operation-body-query, got {got:?}\n{src}",
                    wp.name,
                    wc.name
                );
            }

            let good_body = format!("{setup}\n{}\n{}", wrap(wp, union_op), wrap(wc, good_consumer));
            for (host, src) in [("feature", in_feature(&good_body)), ("helper", in_helper(&good_body))] {
                let got = lint_rules(&src);
                assert!(
                    got.is_empty(),
                    "clean control failed for producer={} consumer={} host={host}: got {got:?}\n{src}",
                    wp.name,
                    wc.name
                );
            }
        }

        // Same branch (producer + consumer wrapped together with a block-local const alias).
        let shared = wrap(
            wp,
            r#"const localFuse = id + "fuse";
opBoolean(context, localFuse, { "tools" : qUnion([qCreatedBy(id + "a", EntityType.BODY), qCreatedBy(id + "b", EntityType.BODY)]), "operationType" : BooleanOperationType.UNION });
opDeleteBodies(context, id + "del", { "entities" : qCreatedBy(localFuse, EntityType.BODY) });"#,
        );
        let src = in_feature(&format!("{setup}\n{shared}"));
        let got = lint_rules(&src);
        assert!(
            got.iter().any(|r| r == "invalid-operation-body-query"),
            "shared wrapper={}: expected invalid-operation-body-query, got {got:?}\n{src}",
            wp.name
        );
    }

    // Expression-level try(...) around producer and consumer.
    let expr_try = in_feature(&format!(
        "{setup}\ntry(opBoolean(context, id + \"fuse\", {{ \"tools\" : qUnion([qCreatedBy(id + \"a\", EntityType.BODY), qCreatedBy(id + \"b\", EntityType.BODY)]), \"operationType\" : BooleanOperationType.UNION }}));\ntry(opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(id + \"fuse\", EntityType.BODY), \"transform\" : identityTransform() }}));"
    ));
    assert!(lint_rules(&expr_try).contains(&"invalid-operation-body-query".to_string()));
}

/// 3. Dominance-sensitive rules (`boolean-union-tools` and near-miss `invalid-operation-body-query`)
///    must fire iff the body producer dominates the consumer.
#[test]
fn dominance_sensitive_rules_respect_wrapper_dominance() {
    let prod_base = r#"fCuboid(context, id + "base", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });"#;
    let prod_rib = r#"fCuboid(context, id + "rib", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });"#;
    let union_missing_base = r#"opBoolean(context, id + "fuse", { "targets" : qCreatedBy(id + "base", EntityType.BODY), "tools" : qCreatedBy(id + "rib", EntityType.BODY), "operationType" : BooleanOperationType.UNION });"#;

    let prod_copies = r#"opPattern(context, id + "copies", { "entities" : qCreatedBy(id + "rib", EntityType.BODY), "transforms" : [identityTransform()], "instanceNames" : ["a"] });"#;
    let typo_consumer =
        r#"opTransform(context, id + "mv", { "bodies" : qCreatedBy(id + "copy", EntityType.BODY), "transform" : identityTransform() });"#;

    for wp in WRAPPERS {
        for wc in WRAPPERS {
            // Sequential: producer wrapped in `wp`, consumer wrapped in `wc` after it.
            // `prod_base` dominates `union_missing_base` iff `wp.dominates_after` is true.
            let seq_union = in_feature(&format!("{}\n{prod_rib}\n{}", wrap(wp, prod_base), wrap(wc, union_missing_base)));
            let got_union = lint_rules(&seq_union);
            assert_eq!(
                got_union.iter().any(|r| r == "boolean-union-tools"),
                wp.dominates_after,
                "sequential boolean-union-tools wp={} wc={}: expected {}, got {got_union:?}\n{seq_union}",
                wp.name,
                wc.name,
                wp.dominates_after
            );

            let seq_typo = in_feature(&format!("{prod_rib}\n{}\n{}", wrap(wp, prod_copies), wrap(wc, typo_consumer)));
            let got_typo = lint_rules(&seq_typo);
            assert_eq!(
                got_typo.iter().any(|r| r == "invalid-operation-body-query"),
                wp.dominates_after,
                "sequential near-miss wp={} wc={}: expected {}, got {got_typo:?}\n{seq_typo}",
                wp.name,
                wc.name,
                wp.dominates_after
            );
        }

        // Co-wrapped in the same branch: producer ALWAYS precedes and dominates consumer within `wp`.
        let same_branch_union = in_feature(&wrap(wp, &format!("{prod_base}\n{prod_rib}\n{union_missing_base}")));
        let got_same_union = lint_rules(&same_branch_union);
        assert!(
            got_same_union.iter().any(|r| r == "boolean-union-tools"),
            "co-wrapped boolean-union-tools wp={}: expected true, got {got_same_union:?}",
            wp.name
        );

        let same_branch_typo = in_feature(&wrap(wp, &format!("{prod_rib}\n{prod_copies}\n{typo_consumer}")));
        let got_same_typo = lint_rules(&same_branch_typo);
        assert!(
            got_same_typo.iter().any(|r| r == "invalid-operation-body-query"),
            "co-wrapped near-miss wp={}: expected true, got {got_same_typo:?}",
            wp.name
        );
    }
}
