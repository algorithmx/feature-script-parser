//! Unit-level checks of the analysis passes on small snippets. The broader,
//! doc-cited regression suite lives in `tests/fixtures` (run by fs-lint).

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
        assert_eq!(!r.contains(&"bound-spec-unit".to_string()), ok, "{spec} with ({unit}): {r:?}");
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
