// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

use fs_lint::{lint_files, lint_source, Config, Level, SCHEMA};
use fs_syntax::Severity;

const SRC: &str = "FeatureScript 2960;\nexport function f()\n{\n    var unused = 1;\n    return 2;\n}\n";

#[test]
fn config_allow_and_deny() {
    let d = lint_source("a.fs", SRC, &Config::default()).diagnostics;
    assert!(d.iter().any(|d| d.rule == "unused-variable" && d.severity == Severity::Info));

    let mut cfg = Config::default();
    cfg.set("unused-variable", Level::Allow).unwrap();
    let d = lint_source("a.fs", SRC, &cfg).diagnostics;
    assert!(!d.iter().any(|d| d.rule == "unused-variable"));

    cfg.set("unused-variable", Level::Error).unwrap();
    let d = lint_source("a.fs", SRC, &cfg).diagnostics;
    assert!(d.iter().any(|d| d.rule == "unused-variable" && d.severity == Severity::Error));

    assert!(cfg.set("no-such-rule", Level::Allow).is_err());
}

#[test]
fn config_file_json() {
    let dir = std::env::temp_dir().join(format!("fslint-cfg-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join(".fslint.json");
    std::fs::write(&p, r#"{ "rules": { "unused-variable": "allow" } }"#).unwrap();
    let cfg = Config::load(&p).unwrap();
    assert_eq!(cfg.rules.get("unused-variable"), Some(&Level::Allow));
    std::fs::write(&p, r#"{ "rules": { "bogus": "allow" } }"#).unwrap();
    assert!(Config::load(&p).is_err());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn json_report_shape_is_stable() {
    let dir = std::env::temp_dir().join(format!("fslint-json-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("a.fs");
    std::fs::write(&p, SRC).unwrap();
    let r = lint_files(&[p], &Config::default()).unwrap();
    let v: serde_json::Value = serde_json::to_value(&r).unwrap();
    assert_eq!(v["schema"], SCHEMA);
    assert_eq!(v["files"], 1);
    let d = &v["diagnostics"][0];
    for k in [
        "file",
        "rule",
        "severity",
        "message",
        "line",
        "column",
        "end_line",
        "end_column",
        "byte_start",
        "byte_end",
        "category",
        "basis",
        "doc",
    ] {
        assert!(d.get(k).is_some(), "missing field {k}");
    }
    assert_eq!(d["rule"], "unused-variable");
    // At the scope's block -- here the function's declaration -- not at the variable
    // (Onshape 3132, check 28b); info, as in Onshape (onshape-cases 28 [D]).
    assert_eq!(d["line"], 2);
    assert_eq!(d["column"], 1);
    assert_eq!(v["summary"]["info"], 1);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn semantic_analysis_runs_on_recovered_trees() {
    let src = "FeatureScript 1;\nimport(path : \"onshape/std/common.fs\", version : \"1\");\n\
               function f() { var x = (1 + ; return mystery + y; }\n\
               export const B = { (degree) : [0, 1, 2] } as LengthBoundSpec;\n\
               export function g() { return helper(); }\n\
               function helper( { return 1; }\n";
    let result = lint_source("a.fs", src, &Config::default());
    let d = result.diagnostics;
    assert!(result.recovered);
    let rules: Vec<&str> = d.iter().map(|d| d.rule).collect();
    // syntax errors are reported...
    assert!(rules.contains(&"syntax-error"), "{rules:?}");
    // ...and semantic checks outside the broken items still run,
    assert!(rules.contains(&"bound-spec-unit-dimension"), "{rules:?}");
    // while scope findings inside a broken item are dropped, and names the text
    // declares (helper, whose header failed to parse) are not reported unknown.
    assert!(!rules.contains(&"unknown-identifier"), "{d:?}");
}

/// Rules relaxed to allow-by-default after Onshape 3132 accepted the construct
/// silently (onshape-cases 01, 05, 11, 22 [I] [J]) stay available on request.
#[test]
fn allow_by_default_rules_fire_when_enabled() {
    let src = r#"FeatureScript 2960;
import(path : "onshape/std/common.fs", version : "2960.0");
export enum E1 { A, B, }
export enum E2 { C, D };
export function sw(x) { return switch (x) { "a" : 1, "b" : 2 }; }
export predicate namedLength(definition is map, label is string)
{
    annotation { "Name" : label }
    isLength(definition.len, LENGTH_BOUNDS);
}
annotation { "Feature Type Name" : "F", "Bogus Feature Key" : 1 }
export const f = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Flag", "Bogus Key" : 1 }
        definition.flag is boolean;
    }
    {
    });
"#;
    let rules = [
        "enum-trailing-comma",
        "enum-trailing-semicolon",
        "switch-expression",
        "annotation-local-variable",
        "unknown-feature-annotation-key",
        "unknown-parameter-annotation-key",
    ];
    let d = lint_source("a.fs", src, &Config::default()).diagnostics;
    for r in rules {
        assert!(!d.iter().any(|d| d.rule == r), "{r} should be allow-by-default");
    }
    let mut cfg = Config::default();
    for r in rules {
        cfg.set(r, Level::Info).unwrap();
    }
    let d = lint_source("a.fs", src, &cfg).diagnostics;
    for r in rules {
        assert!(d.iter().any(|d| d.rule == r && d.severity == Severity::Info), "{r} not reported when enabled: {d:?}");
    }
}
