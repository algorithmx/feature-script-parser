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
