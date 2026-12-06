//! v4 policies that fixtures (rule @ line only) cannot pin: severities,
//! message notes, per-finding basis and local import resolution.

use fs_lint::{lint_files, lint_source, Config};
use fs_syntax::Severity;
use std::path::{Path, PathBuf};

fn mirror() -> Option<PathBuf> {
    let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../onshape-std-library-mirror");
    d.join("geometry.fs").is_file().then_some(d)
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fslint-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

const UNKNOWN_TYPE: &str =
    "import(path : \"onshape/std/common.fs\", version : \"2960.0\");\nexport function f(x is NoSuchTypeAnywhere)\n{\n    return x;\n}\n";

/// Version policy (Onshape checks 11 / 11b): existence findings for std API
/// are info for a file whose header is older than the std copy; call-arity is
/// not version-sensitive (Onshape still warns at header 1420, and the call throws).
#[test]
fn existence_findings_are_info_for_older_files_but_arity_is_not() {
    let Some(std) = mirror() else { return eprintln!("std copy not found; skipped") };
    let cfg = Config { std_dir: Some(std), ..Config::default() };
    let (cur, _) = lint_source("a.fs", &format!("FeatureScript 2960;\n{UNKNOWN_TYPE}"), &cfg);
    let t = cur.iter().find(|d| d.rule == "unknown-type").expect("unknown-type");
    assert_eq!(t.severity, Severity::Error);
    assert!(!t.message.contains("file targets"));
    let (old, _) = lint_source("a.fs", &format!("FeatureScript 1000;\n{UNKNOWN_TYPE}"), &cfg);
    let t = old.iter().find(|d| d.rule == "unknown-type").expect("unknown-type");
    assert_eq!(t.severity, Severity::Info);
    assert!(
        t.message.ends_with("(file targets FeatureScript 1000; std is 2960: the type may have existed at version 1000)"),
        "{}",
        t.message
    );
    let arity = "FeatureScript 1000;\nimport(path : \"onshape/std/geometry.fs\", version : \"1000.0\");\nexport function f(context is Context)\n{\n    return clusterVertexQueries(context, qNothing(), 1);\n}\n";
    let (d, _) = lint_source("a.fs", arity, &cfg);
    let a = d.iter().find(|d| d.rule == "call-arity").expect("call-arity");
    assert_eq!(a.severity, Severity::Warning);
    assert!(a.message.starts_with("Function clusterVertexQueries with 3 argument(s) not found"), "{}", a.message);
    assert!(!a.message.contains("file targets"));
}

#[test]
fn near_miss_under_unresolved_import_is_a_warning_with_a_hint() {
    let src = "FeatureScript 2960;\nimport(path : \"onshape/std/common.fs\", version : \"2960.0\");\nimport(path : \"aaaaaaaaaaaaaaaaaaaaaaaa\", version : \"bbbbbbbbbbbbbbbbbbbbbbbb\");\nexport function f()\n{\n    return [qEverytihng(EntityType.BODY), fromTheOtherTab(), Nope::x];\n}\n";
    let (d, _) = lint_source("a.fs", src, &Config::default());
    let rules: Vec<&str> = d.iter().map(|d| d.rule.as_str()).collect();
    assert_eq!(rules, ["unresolved-import", "unknown-identifier"], "{d:#?}");
    assert_eq!(d[0].severity, Severity::Info);
    assert_eq!(d[1].severity, Severity::Warning);
    assert!(d[1].message.contains("Did you mean `qEverything`?"));
}

#[test]
fn element_id_import_resolves_from_the_directory_and_the_import_map() {
    let dir = tmp("imports");
    let main = "FeatureScript 2960;\nimport(path : \"onshape/std/common.fs\", version : \"2960.0\");\nimport(path : \"cccccccccccccccccccccccc\", version : \"dddddddddddddddddddddddd\");\nexport function f()\n{\n    return [helperA(1), helperAA(1)];\n}\n";
    let lib = "FeatureScript 2960;\nexport function helperA(x) { return x; }\n";
    std::fs::write(dir.join("main.fs"), main).unwrap();
    // 1. `<element id>.fs` beside the file.
    std::fs::write(dir.join("cccccccccccccccccccccccc.fs"), lib).unwrap();
    let r = lint_files(&[dir.join("main.fs")], &Config { no_std: true, ..Config::default() }).unwrap();
    let got: Vec<(&str, &str)> =
        r.diagnostics.iter().filter(|d| d.file.ends_with("main.fs")).map(|d| (d.rule.as_str(), d.message.as_str())).collect();
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "unknown-identifier");
    assert!(got[0].1.starts_with("Variable helperAA not found."), "{}", got[0].1);
    // 2. `--import-map` naming another file.
    std::fs::remove_file(dir.join("cccccccccccccccccccccccc.fs")).unwrap();
    std::fs::create_dir_all(dir.join("libs")).unwrap();
    std::fs::write(dir.join("libs/helpers.fs"), lib).unwrap();
    std::fs::write(dir.join("map.json"), r#"{ "cccccccccccccccccccccccc": "libs/helpers.fs" }"#).unwrap();
    let cfg = Config { no_std: true, import_map: Some(dir.join("map.json")), ..Config::default() };
    let r = lint_files(&[dir.join("main.fs")], &cfg).unwrap();
    let rules: Vec<&str> = r.diagnostics.iter().map(|d| d.rule.as_str()).collect();
    assert_eq!(rules, ["unknown-identifier"]);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn std_source_facts_carry_their_basis() {
    let Some(std) = mirror() else { return eprintln!("std copy not found; skipped") };
    // skConstraint's documented table lacks localFirst; the std source reads it.
    let src = "FeatureScript 2960;\nimport(path : \"onshape/std/common.fs\", version : \"2960.0\");\nexport function f(sketch is Sketch)\n{\n    skConstraint(sketch, \"c\", { \"constraintType\" : ConstraintType.FIX, \"localFirst\" : \"a\", \"locallFirst\" : \"b\", \"bogusFieldName\" : 1 });\n}\n";
    let (d, _) = lint_source("a.fs", src, &Config { std_dir: Some(std), ..Config::default() });
    let f: Vec<_> = d.iter().filter(|d| d.rule == "unknown-definition-field").collect();
    assert_eq!(f.len(), 2, "{d:#?}");
    assert!(f[0].message.contains("did you mean `localFirst`?"));
    assert_eq!(f[1].basis, "std-source");
    assert!(f.iter().all(|d| d.severity == Severity::Warning));
    let (d, _) = lint_source("a.fs", src, &Config { no_std: true, ..Config::default() });
    let f: Vec<_> = d.iter().filter(|d| d.rule == "unknown-definition-field").collect();
    assert_eq!(f.len(), 3, "without std localFirst is only unconfirmed: {d:#?}");
    assert!(f.iter().any(|d| d.severity == Severity::Info));
}
