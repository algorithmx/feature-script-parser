use fs_lint::{lint_files, lint_source, Config, Level, SCHEMA};
use fs_syntax::Severity;

const SRC: &str = "FeatureScript 2960;\nexport function f()\n{\n    var unused = 1;\n    return 2;\n}\n";

#[test]
fn config_allow_and_deny() {
    let (d, _) = lint_source("a.fs", SRC, &Config::default());
    assert!(d.iter().any(|d| d.rule == "unused-variable" && d.severity == Severity::Warning));

    let mut cfg = Config::default();
    cfg.set("unused-variable", Level::Allow).unwrap();
    let (d, _) = lint_source("a.fs", SRC, &cfg);
    assert!(!d.iter().any(|d| d.rule == "unused-variable"));

    cfg.set("unused-variable", Level::Error).unwrap();
    let (d, _) = lint_source("a.fs", SRC, &cfg);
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
        "file", "rule", "severity", "message", "line", "column", "end_line", "end_column", "byte_start", "byte_end",
        "category", "basis", "doc",
    ] {
        assert!(d.get(k).is_some(), "missing field {k}");
    }
    assert_eq!(d["rule"], "unused-variable");
    assert_eq!(d["line"], 4);
    assert_eq!(d["column"], 9);
    assert_eq!(v["summary"]["warning"], 1);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn semantic_analysis_runs_on_recovered_trees() {
    let src = "FeatureScript 1;\nimport(path : \"onshape/std/common.fs\", version : \"1\");\n\
               function f() { var x = (1 + ; return mystery + y; }\n\
               export const B = { (degree) : [0, 1, 2] } as LengthBoundSpec;\n\
               export function g() { return helper(); }\n\
               function helper( { return 1; }\n";
    let (d, recovered) = lint_source("a.fs", src, &Config::default());
    assert!(recovered);
    let rules: Vec<&str> = d.iter().map(|d| d.rule.as_str()).collect();
    // syntax errors are reported...
    assert!(rules.contains(&"syntax-error"), "{rules:?}");
    // ...and semantic checks outside the broken items still run,
    assert!(rules.contains(&"bound-spec-unit"), "{rules:?}");
    // while scope findings inside a broken item are dropped, and names the text
    // declares (helper, whose header failed to parse) are not reported unknown.
    assert!(!rules.contains(&"unknown-identifier"), "{d:?}");
}
