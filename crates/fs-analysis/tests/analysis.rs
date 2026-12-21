// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Unit-level checks of the analysis passes on small snippets. The broader,
//! doc-cited regression suite lives in `tests/fixtures` (run by fs-lint).

use fs_analysis::model::ModuleModel;
use fs_analysis::stdlib::StdIndex;
use fs_analysis::{analyze, Options};

fn rules(src: &str) -> Vec<String> {
    rules_with(src, &Options::default())
}

fn rules_with(src: &str, opts: &Options) -> Vec<String> {
    let m = fs_syntax::parse_module(src).expect("parses");
    analyze(&m, opts).into_iter().map(|f| f.rule.to_string()).collect()
}

const STD: &str = "FeatureScript 2960;\nimport(path : \"onshape/std/common.fs\", version : \"2960.0\");\n";

#[test]
fn std_import_makes_documented_symbols_visible() {
    let src = format!("{STD}export function f(context is Context) {{ return qEverything(EntityType.BODY); }}\n");
    assert!(rules(&src).is_empty(), "{:?}", rules(&src));
    let no_import = "FeatureScript 2960;\nexport function f() { return qEverything(EntityType.BODY); }\n";
    assert!(rules(no_import).contains(&"unknown-identifier".to_string()));
}

#[test]
fn non_std_import_suppresses_unknown_identifiers() {
    let src = "FeatureScript 2960;\nimport(path : \"abc123/def\", version : \"1\");\nexport function f() { return mystery(); }\n";
    assert!(!rules(src).contains(&"unknown-identifier".to_string()));
}

/// The unresolved-import relaxation is about names an import could provide:
/// functions (a callee), ALL_CAPS constants and camelCase values stay silent,
/// while a lowercase non-callee read is a likely undeclared local, and an
/// assignment to a bare name is reported outright (an import cannot provide a
/// variable).
#[test]
fn unresolved_import_relaxation_and_its_limits() {
    let unresolved = "import(path : \"abc123/def\", version : \"1\");\n";
    // Callee: stays silent (an import may provide the function).
    let callee = format!("{STD}{unresolved}export function f() {{ return mystery(); }}\n");
    assert!(!rules(&callee).iter().any(|r| r == "likely-undeclared-variable" || r == "unknown-identifier"));
    let read = |name: &str| format!("{STD}{unresolved}export function f() {{ const x = {name}; return x; }}\n");
    // ALL_CAPS (constant convention) and capitalized (type-like): silent.
    assert!(!rules(&read("MYSTERY_CAPS")).iter().any(|r| r == "likely-undeclared-variable"));
    assert!(!rules(&read("Mystery")).iter().any(|r| r == "likely-undeclared-variable"));
    // Lowercase non-callee read: likely undeclared local.
    let r = rules(&read("mysteryValue"));
    assert!(r.contains(&"likely-undeclared-variable".to_string()), "{r:?}");
    // Assignment targets.
    let base = |target: &str| format!("{STD}{unresolved}export function f() {{ {target}\n}}\n");
    let r = rules(&base("undeclaredTarget = 1;"));
    assert!(r.contains(&"unknown-identifier".to_string()), "{r:?}");
    let r = rules(&base("undeclaredTarget += 1;"));
    assert!(r.contains(&"unknown-identifier".to_string()), "{r:?}");
    // A std function as target is not a variable (Onshape 3132, check 18 [C1]:
    // "Variable isInteger not found."), a std constant is (check 18 [C2]).
    let r = rules(&base("flip = 3;"));
    assert!(r.contains(&"unknown-identifier".to_string()), "{r:?}");
    assert!(!r.contains(&"assign-to-constant".to_string()), "{r:?}");
    let r = rules(&base("LENGTH_BOUNDS = 3;"));
    assert!(r.contains(&"assign-to-constant".to_string()), "{r:?}");
    assert!(!r.contains(&"unknown-identifier".to_string()), "{r:?}");
}

/// A namespaced import used as an uploaded tab (`icon::BLOB_DATA`: an image, CSV, JSON or
/// TEXT file) is an element that is no Feature Studio (Onshape is silent on the 42 such ids
/// of the corpus; the v6 plan phase 4): it is not an unresolved module, so it is not reported
/// and it does not relax the file -- an unknown name beside it is reported as usual.
#[test]
fn an_image_import_is_not_an_unresolved_module() {
    let icon = "icon::import(path : \"4f8bba4c22f54e218425c23b\", version : \"635231531c26e7a5ea7028a6\");\n";
    // `icon::BLOB_DATA`: an uploaded tab beside an unknown name.
    let src = format!("{STD}{icon}export function f() {{ const x = icon::BLOB_DATA; println(mysteryValue); return x; }}\n");
    let r = rules(&src);
    assert!(!r.contains(&"unresolved-import".to_string()), "{r:?}");
    assert!(r.contains(&"unknown-identifier".to_string()), "the unknown name is reported as usual: {r:?}");
    assert!(!r.contains(&"likely-undeclared-variable".to_string()), "{r:?}");
    // The namespace as a value is an uploaded tab too; another member is not: then it is an
    // unresolved module, and `NS::member` an unknown namespace.
    let src = format!("{STD}{icon}export function f() {{ const x = icon; return x; }}\n");
    assert!(rules(&src).is_empty(), "{:?}", rules(&src));
    let src = format!("{STD}{icon}export function f() {{ return icon::other; }}\n");
    let r = rules(&src);
    assert!(r.contains(&"unresolved-import".to_string()), "{r:?}");
    // An un-namespaced non-std import is a module.
    let src = format!("{STD}import(path : \"abc123/def\", version : \"1\");\nexport function f() {{ return mystery(); }}\n");
    assert!(rules(&src).contains(&"unresolved-import".to_string()));
}

#[test]
fn bound_spec_kinds_are_table_driven() {
    for (spec, unit, ok) in [
        ("LengthBoundSpec", "meter", true),
        ("LengthBoundSpec", "unitless", false),
        ("LengthBoundSpec", "degree", false),
        ("AngleBoundSpec", "radian", true),
        ("AngleBoundSpec", "inch", false),
        ("IntegerBoundSpec", "unitless", true),
        ("IntegerBoundSpec", "meter", false),
        ("RealBoundSpec", "unitless", true),
        ("RealBoundSpec", "degree", false),
    ] {
        let src = format!("{STD}export const B = {{ ({unit}) : [0, 1, 2] }} as {spec};\n");
        let r = rules(&src);
        let unit_rules = ["bound-spec-unit", "bound-spec-unit-dimension"].map(String::from);
        assert_eq!(!r.iter().any(|x| unit_rules.contains(x)), ok, "{spec} with ({unit}): {r:?}");
    }
}

#[test]
fn documented_signature_arity_and_types() {
    let src = format!("{STD}export function f() {{ return isLength(1 * meter, ANGLE_360_BOUNDS); }}\n");
    // A bound spec of the wrong kind is `bound-spec-kind` (onshape-cases 37).
    assert!(rules(&src).contains(&"bound-spec-kind".to_string()), "{:?}", rules(&src));
    let src = format!("{STD}export function f() {{ return isLength(1 * meter, LENGTH_BOUNDS); }}\n");
    assert!(rules(&src).is_empty(), "{:?}", rules(&src));
}

#[test]
fn std_index_has_bound_spec_typechecks_and_definition_fields() {
    let s = StdIndex::get();
    assert!(s.typecheck_predicate("LengthBoundSpec").is_some());
    assert!(s.is_enum("EntityType"));
    assert!(s.enum_members("EntityType").unwrap().iter().any(|m| m == "FACE"));
}

/// Exercises the interpreter-backed typecheck path with a MOCK std module
/// written for this test (NOT the Onshape Standard Library, which is not
/// bundled): the mock `canBeLengthBoundSpec` accepts only strings, so a
/// number (which no `bound-spec-*` rule examines) fails.
#[test]
fn interpreter_typecheck_with_mock_std_module() {
    let pred = StdIndex::get().typecheck_predicate("LengthBoundSpec").unwrap().to_string();
    let dir = std::env::temp_dir().join(format!("fs-analysis-mockstd-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("common.fs"),
        format!("FeatureScript 1;\n// MOCK module for tests only\nexport predicate {pred}(value)\n{{\n    value is string;\n}}\n"),
    )
    .unwrap();
    let opts = Options { std_dir: Some(dir.clone()), ..Options::default() };
    let bad = format!("{STD}export const B = 5 as LengthBoundSpec;\n");
    let good = format!("{STD}export const B = \"ok\" as LengthBoundSpec;\n");
    let rb = rules_with(&bad, &opts);
    let rg = rules_with(&good, &opts);
    std::fs::remove_dir_all(&dir).ok();
    assert!(rb.contains(&"typecheck-failed".to_string()), "{rb:?}");
    assert!(!rg.contains(&"typecheck-failed".to_string()), "{rg:?}");
}

#[test]
fn feature_definition_parameters() {
    let src = format!(
        "{STD}annotation {{ \"Feature Type Name\" : \"F\" }}\nexport const f = defineFeature(function(context is Context, id is Id, definition is map)\n    precondition\n    {{\n        annotation {{ \"Name\" : \"A\" }}\n        definition.a is boolean;\n    }}\n    {{\n        println(definition.a ~ definition.b);\n    }});\n"
    );
    let r = rules(&src);
    assert_eq!(r, vec!["undeclared-definition-parameter".to_string()]);
}

#[test]
fn last_duplicate_controls_static_type_inference() {
    for (first, last, expected) in [("\"bad\"", "1", false), ("1", "\"bad\"", true)] {
        let src = format!("{STD}const X = {first};\nconst X = {last};\nfunction typed(x is number) returns number {{ return x; }}\nexport function f() {{ return typed(X); }}\n");
        let r = rules(&src);
        assert_eq!(r.iter().any(|rule| rule == "call-argument-type"), expected, "first={first}, last={last}: {r:?}");
    }
}

fn lookup_source(declaration: &str) -> String {
    format!(
        "{STD}{declaration}\nannotation {{ \"Feature Type Name\" : \"Lookup\" }}\nexport const lookup = defineFeature(function(context is Context, id is Id, definition is map)\nprecondition {{\n    annotation {{ \"Name\" : \"Size\", \"Lookup Table\" : SIZES }}\n    definition.size is LookupTablePath;\n}}\n{{}});\n"
    )
}

const GOOD_LOOKUP: &str = r#"{ "name" : "size", "displayName" : "Size", "entries" : {} }"#;

#[test]
fn last_duplicate_controls_the_root_lookup_table() {
    for (first, last, expected) in [(GOOD_LOOKUP, "{}", true), ("{}", GOOD_LOOKUP, false)] {
        let src = lookup_source(&format!("const SIZES = {first};\nconst SIZES = {last};"));
        let r = rules(&src);
        assert_eq!(r.iter().any(|rule| rule == "lookup-table-form"), expected, "first={first}, last={last}: {r:?}");
    }
}

#[test]
fn last_duplicate_controls_a_nested_lookup_table_constant() {
    let bad = r#"{ "name" : "child" }"#;
    for (first, last, expected) in [(GOOD_LOOKUP, bad, true), (bad, GOOD_LOOKUP, false)] {
        let declaration = format!(
            "const CHILD = {first};\nconst CHILD = {last};\nconst SIZES = {{ \"name\" : \"root\", \"displayName\" : \"Root\", \"entries\" : {{ \"child\" : CHILD }} }};"
        );
        let r = rules(&lookup_source(&declaration));
        assert_eq!(r.iter().any(|rule| rule == "lookup-table-form"), expected, "first={first}, last={last}: {r:?}");
    }
}

#[test]
fn last_duplicate_controls_assignment_target_kind() {
    for (declarations, function_last) in [("const X = 1;\nfunction X() {}", true), ("function X() {}\nconst X = 1;", false)] {
        let src = format!("{STD}{declarations}\nexport function f() {{ X = 2; }}\n");
        let r = rules(&src);
        assert_eq!(r.iter().any(|rule| rule == "unknown-identifier"), function_last, "{declarations}: {r:?}");
        assert_eq!(r.iter().any(|rule| rule == "assign-to-constant"), !function_last, "{declarations}: {r:?}");
    }
}

#[test]
fn last_duplicate_controls_map_key_value_semantics() {
    for (declarations, const_last) in [("enum X { A }\nconst X = 1;", true), ("const X = 1;\nenum X { A }", false)] {
        let src = format!("{STD}{declarations}\nexport const M = {{ X : 2 }};\n");
        let r = rules(&src);
        assert_eq!(r.iter().any(|rule| rule == "map-key-shadows-variable"), const_last, "{declarations}: {r:?}");
    }
}

#[test]
fn only_an_effective_enum_supplies_enum_members() {
    for (declarations, expected) in [("enum X { A }\nconst X = 1;", false), ("const X = 1;\nenum X { A }", true)] {
        let module = fs_syntax::parse_module(&format!("FeatureScript 2960;\n{declarations}\n")).expect("parses");
        let model = ModuleModel::build(&module);
        assert_eq!(model.enum_members("X").is_some(), expected, "{declarations}");
    }
}

fn feature_wrap(body: &str) -> String {
    format!(
        "{STD}annotation {{ \"Feature Type Name\" : \"Probe\" }}\nexport const probe = defineFeature(function(context is Context, id is Id, definition is map)\n    precondition\n    {{\n        annotation {{ \"Name\" : \"Flag\" }}\n        definition.flag is boolean;\n    }}\n    {{\n{body}\n    }});\n"
    )
}

#[test]
fn operations_control_flow_and_lexical_scope_guardians() {
    // 1. Literal opPattern cardinality inside if/for/while/try/helper function still fires.
    let pat_if = feature_wrap(
        r#"        if (definition.flag) {
            opPattern(context, id + "p", { "entities" : qNothing(), "transforms" : [identityTransform(), identityTransform()], "instanceNames" : ["a"] });
        }"#,
    );
    assert!(rules(&pat_if).contains(&"pattern-instance-name-count".to_string()));

    let pat_dyn_id_helper = format!(
        "{STD}export function helper(ctx is Context, opId is Id, count is number) {{\n    for (var i = 0; i < count; i += 1) {{\n        opPattern(ctx, opId + i + \"p\", {{ \"entities\" : qNothing(), \"transforms\" : [identityTransform(), identityTransform()], \"instanceNames\" : [\"a\"] }});\n    }}\n}}\n"
    );
    assert!(rules(&pat_dyn_id_helper).contains(&"pattern-instance-name-count".to_string()));

    // 2. Block-local const alias inside if + dynamic-id consumer + query wrapper + pipe.
    let block_const_union = feature_wrap(
        r#"        fCylinder(context, id + "a", { "bottomCenter" : vector(0, 0, 0) * meter, "topCenter" : vector(0, 0, 1) * meter, "radius" : 1 * millimeter });
        fCylinder(context, id + "b", { "bottomCenter" : vector(0, 0, 0) * meter, "topCenter" : vector(0, 0, 1) * meter, "radius" : 1 * millimeter });
        if (definition.flag) {
            const fuseId = id + "fuse";
            opBoolean(context, fuseId, { "tools" : qUnion(qCreatedBy(id + "a", EntityType.BODY), qCreatedBy(id + "b", EntityType.BODY)), "operationType" : BooleanOperationType.UNION });
            opDeleteBodies(context, id + "del", { "entities" : qCreatedBy(fuseId, EntityType.BODY)->qBodyType(BodyType.SOLID) });
        }"#,
    );
    assert!(rules(&block_const_union).contains(&"invalid-operation-body-query".to_string()));

    // 3. Dominating producers inside the same if branch trigger boolean-union-tools,
    // while non-dominating conditional or try-wrapped producers stay silent.
    let dom_if = feature_wrap(
        r#"        if (definition.flag) {
            fCuboid(context, id + "base", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
            fCuboid(context, id + "rib", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
            const t = qCreatedBy(id + "base", EntityType.BODY);
            opBoolean(context, id + "fuse", { "targets" : t, "tools" : qCreatedBy(id + "rib", EntityType.BODY), "operationType" : BooleanOperationType.UNION });
        }"#,
    );
    assert!(rules(&dom_if).contains(&"boolean-union-tools".to_string()));

    let non_dom_if = feature_wrap(
        r#"        if (definition.flag) {
            fCuboid(context, id + "base", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
        }
        fCuboid(context, id + "rib", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
        opBoolean(context, id + "fuse", { "targets" : qCreatedBy(id + "base", EntityType.BODY), "tools" : qCreatedBy(id + "rib", EntityType.BODY), "operationType" : BooleanOperationType.UNION });"#,
    );
    assert!(!rules(&non_dom_if).contains(&"boolean-union-tools".to_string()));

    let try_producer = feature_wrap(
        r#"        try(fCuboid(context, id + "base", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter }));
        fCuboid(context, id + "rib", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
        opBoolean(context, id + "fuse", { "targets" : qCreatedBy(id + "base", EntityType.BODY), "tools" : qCreatedBy(id + "rib", EntityType.BODY), "operationType" : BooleanOperationType.UNION });"#,
    );
    assert!(!rules(&try_producer).contains(&"boolean-union-tools".to_string()));

    // 4. Lexical scoping: inner block const does not leak; var shadows outer const; local const shadows std opPattern.
    let no_leak = feature_wrap(
        r#"        const targetId = id + "a";
        fCuboid(context, id + "a", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
        fCuboid(context, id + "b", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
        {
            const targetId = id + "fuse";
            opBoolean(context, targetId, { "tools" : qUnion([qCreatedBy(id + "a", EntityType.BODY), qCreatedBy(id + "b", EntityType.BODY)]), "operationType" : BooleanOperationType.UNION });
        }
        opTransform(context, id + "mv", { "bodies" : qCreatedBy(targetId, EntityType.BODY), "transform" : identityTransform() });"#,
    );
    assert!(rules(&no_leak).is_empty(), "{:?}", rules(&no_leak));

    let var_shadows_const = feature_wrap(
        r#"        fCuboid(context, id + "a", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
        fCuboid(context, id + "b", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
        opBoolean(context, id + "fuse", { "tools" : qUnion([qCreatedBy(id + "a", EntityType.BODY), qCreatedBy(id + "b", EntityType.BODY)]), "operationType" : BooleanOperationType.UNION });
        const targetId = id + "fuse";
        {
            var targetId = id + "a";
            opTransform(context, id + "mv", { "bodies" : qCreatedBy(targetId, EntityType.BODY), "transform" : identityTransform() });
        }"#,
    );
    assert!(!rules(&var_shadows_const).contains(&"invalid-operation-body-query".to_string()));

    let local_shadow_op = feature_wrap(
        r#"        const opPattern = function(c, i, d) {};
        opPattern(context, id + "p", { "entities" : qNothing(), "transforms" : [identityTransform(), identityTransform()], "instanceNames" : ["a"] });"#,
    );
    assert!(!rules(&local_shadow_op).contains(&"pattern-instance-name-count".to_string()));

    // 5. Expression-level try(opBoolean(..., UNION)), opExtrude producer, makeId, and opPattern.entities consumer.
    let try_union_pattern = feature_wrap(
        r#"        const extId = id + makeId("ext");
        opExtrude(context, extId, { "entities" : qNothing(), "direction" : Z_DIRECTION, "endBound" : BoundingType.BLIND, "endDepth" : 1 * millimeter });
        opExtrude(context, id + "ext2", { "entities" : qNothing(), "direction" : Z_DIRECTION, "endBound" : BoundingType.BLIND, "endDepth" : 1 * millimeter });
        try(opBoolean(context, id + "fuse", { "tools" : qUnion([qCreatedBy(extId, EntityType.BODY), qCreatedBy(id + "ext2", EntityType.BODY)]), "operationType" : BooleanOperationType.UNION }));
        opPattern(context, id + "pat", { "entities" : qCreatedBy(id + "fuse", EntityType.BODY), "transforms" : [identityTransform()], "instanceNames" : ["a"] });"#,
    );
    assert!(rules(&try_union_pattern).contains(&"invalid-operation-body-query".to_string()));
}

#[test]
fn operations_soundness_controls() {
    // keepTools / makeSolid UNION may create bodies under its own id; dynamic targetsAndToolsNeedGrouping stays silent.
    let keep_tools_union = feature_wrap(
        r#"        fCuboid(context, id + "a", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
        opBoolean(context, id + "fuse", { "tools" : qCreatedBy(id + "a", EntityType.BODY), "operationType" : BooleanOperationType.UNION, "keepTools" : true });
        opTransform(context, id + "mv", { "bodies" : qCreatedBy(id + "fuse", EntityType.BODY), "transform" : identityTransform() });"#,
    );
    assert!(rules(&keep_tools_union).is_empty(), "{:?}", rules(&keep_tools_union));

    let make_solid_union = feature_wrap(
        r#"        opBoolean(context, id + "fuse", { "tools" : qNothing(), "operationType" : BooleanOperationType.UNION, "makeSolid" : true });
        opTransform(context, id + "mv", { "bodies" : qCreatedBy(id + "fuse", EntityType.BODY), "transform" : identityTransform() });"#,
    );
    assert!(rules(&make_solid_union).is_empty(), "{:?}", rules(&make_solid_union));

    let dynamic_grouping = feature_wrap(
        r#"        fCuboid(context, id + "a", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
        fCuboid(context, id + "b", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
        opBoolean(context, id + "fuse", { "targets" : qCreatedBy(id + "a", EntityType.BODY), "tools" : qCreatedBy(id + "b", EntityType.BODY), "targetsAndToolsNeedGrouping" : definition.flag, "operationType" : BooleanOperationType.UNION });"#,
    );
    assert!(!rules(&dynamic_grouping).contains(&"boolean-union-tools".to_string()));

    // Mixed producer kinds across branches join to Opaque -> silent.
    let mixed_branches = feature_wrap(
        r#"        if (definition.flag) {
            opBoolean(context, id + "part", { "tools" : qNothing(), "operationType" : BooleanOperationType.UNION });
        } else {
            fCuboid(context, id + "part", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
        }
        opTransform(context, id + "mv", { "bodies" : qCreatedBy(id + "part", EntityType.BODY), "transform" : identityTransform() });"#,
    );
    assert!(rules(&mixed_branches).is_empty(), "{:?}", rules(&mixed_branches));

    // Opaque helper taking `id` protects child queries; hierarchical prefix parent matches child; ANY_ID wildcard stays silent.
    // Opaque is a helper that cannot be read to its end: `makeThings` calls itself.
    let branch_body = r#"        if (definition.flag) {
            opBoolean(context, id + "fuse", { "tools" : qNothing(), "operationType" : BooleanOperationType.UNION });
        } else {
            makeThings(context, id);
        }
        opTransform(context, id + "mv", { "bodies" : qCreatedBy(id + "fuse", EntityType.BODY), "transform" : identityTransform() });"#;
    let opaque_helper =
        feature_wrap(branch_body) + "function makeThings(ctx is Context, i is Id) { if (i == \"\") { makeThings(ctx, i + \"x\"); } }\n";
    assert!(!rules(&opaque_helper).contains(&"invalid-operation-body-query".to_string()));

    // A helper read to do nothing protects nothing: a UNION never creates a body under its own ID.
    let does_nothing = feature_wrap(branch_body) + "function makeThings(ctx is Context, i is Id) {}\n";
    assert!(rules(&does_nothing).contains(&"invalid-operation-body-query".to_string()), "{:?}", rules(&does_nothing));

    let hierarchical_prefix = feature_wrap(
        r#"        fCuboid(context, id + "group" + "a", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
        fCuboid(context, id + "groux", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
        opTransform(context, id + "mv", { "bodies" : qCreatedBy(id + "group", EntityType.BODY), "transform" : identityTransform() });"#,
    );
    assert!(rules(&hierarchical_prefix).is_empty(), "{:?}", rules(&hierarchical_prefix));

    let any_id_wildcard = feature_wrap(
        r#"        fCuboid(context, id + "a" + "rib", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
        opTransform(context, id + "mv", { "bodies" : qCreatedBy(id + ANY_ID + "rix", EntityType.BODY), "transform" : identityTransform() });"#,
    );
    assert!(rules(&any_id_wildcard).is_empty(), "{:?}", rules(&any_id_wildcard));

    // Short unrelated IDs (e.g. "rib" vs "top") must not trigger false near-miss suggestions,
    // and helper functions must not emit near-miss warnings for caller-owned IDs.
    let short_unrelated = feature_wrap(
        r#"        fCuboid(context, id + "rib", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
        opTransform(context, id + "mv", { "bodies" : qCreatedBy(id + "top", EntityType.BODY), "transform" : identityTransform() });"#,
    );
    assert!(rules(&short_unrelated).is_empty(), "{:?}", rules(&short_unrelated));

    let helper_caller_id = format!(
        "{STD}export function sub(context is Context, id is Id) {{\n    fCuboid(context, id + \"rib\", {{ \"corner1\" : vector(0, 0, 0) * meter, \"corner2\" : vector(1, 1, 1) * meter }});\n    opTransform(context, id + \"mv\", {{ \"bodies\" : qCreatedBy(id + \"ria\", EntityType.BODY), \"transform\" : identityTransform() }});\n}}\n"
    );
    assert!(rules(&helper_caller_id).is_empty(), "{:?}", rules(&helper_caller_id));

    // Defensive isQueryEmpty(context, qCreatedBy(unionId, EntityType.BODY)) check stays silent.
    let defensive_empty = feature_wrap(
        r#"        fCuboid(context, id + "a", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * meter });
        opBoolean(context, id + "fuse", { "tools" : qCreatedBy(id + "a", EntityType.BODY), "operationType" : BooleanOperationType.UNION });
        if (!isQueryEmpty(context, qCreatedBy(id + "fuse", EntityType.BODY))) {}"#,
    );
    assert!(rules(&defensive_empty).is_empty(), "{:?}", rules(&defensive_empty));
}

#[test]
fn duplicate_imported_top_level_fallback_respects_import_scope_and_overloads() {
    // Narrow std import (`units.fs`): collides on `millimeter`, stays silent on `LENGTH_BOUNDS` (from `valueBounds.fs`).
    let narrow_hit = "FeatureScript 3132;\nimport(path : \"onshape/std/units.fs\", version : \"3132.0\");\nexport const millimeter = 1;\n";
    assert!(rules(narrow_hit).contains(&"duplicate-imported-top-level".to_string()));

    let narrow_miss =
        "FeatureScript 3132;\nimport(path : \"onshape/std/units.fs\", version : \"3132.0\");\nexport const LENGTH_BOUNDS = 1;\n";
    assert!(!rules(narrow_miss).contains(&"duplicate-imported-top-level".to_string()));

    // Umbrella `geometry.fs` import catches `LENGTH_BOUNDS` in doc-index fallback mode.
    let geom_hit =
        "FeatureScript 3132;\nimport(path : \"onshape/std/geometry.fs\", version : \"3132.0\");\nexport const LENGTH_BOUNDS = 1;\n";
    assert!(rules(geom_hit).contains(&"duplicate-imported-top-level".to_string()));

    // Namespaced import and no std import stay silent.
    let namespaced =
        "FeatureScript 3132;\nStd::import(path : \"onshape/std/common.fs\", version : \"3132.0\");\nexport const LENGTH_BOUNDS = 1;\n";
    assert!(!rules(namespaced).contains(&"duplicate-imported-top-level".to_string()));

    let no_import = "FeatureScript 3132;\nexport const LENGTH_BOUNDS = 1;\n";
    assert!(!rules(no_import).contains(&"duplicate-imported-top-level".to_string()));

    // Silent: a name the imports do not make visible (`tag` and `extendSurface`
    // are not reached from `common.fs`), and an overload of an imported
    // function or predicate (check 54c).
    let overload_or_unseen = format!(
        r#"{STD}
export function tag(x) {{ return x; }}
annotation {{ "Feature Type Name" : "Extend" }}
export const extendSurface = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {{}}
    {{}});
function skPoint(x) {{ return x; }}
predicate isInteger(v) {{ true; }}
"#
    );
    assert!(!rules(&overload_or_unseen).contains(&"duplicate-imported-top-level".to_string()));

    // No exception for the kind of the declaration: an enum, a type and a feature
    // definition beside a visible name are each "Duplicate top level symbol
    // name" in Onshape (checks 54a, 54b, 54h).
    let kinds = format!(
        r#"{STD}
export enum Color {{ RED }}
type Line typecheck isLine;
annotation {{ "Feature Type Name" : "Second" }}
export const second = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {{}}
    {{}});
"#
    );
    assert_eq!(rules(&kinds).iter().filter(|r| *r == "duplicate-imported-top-level").count(), 3);
}
