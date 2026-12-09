// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! v4 policies that fixtures (rule @ line only) cannot pin: severities,
//! message notes, per-finding basis and local import resolution.

#[path = "../../../tests/support/std_dir.rs"]
mod std_dir;

use fs_lint::{lint_files, lint_source, Config};
use fs_syntax::Severity;
use std::path::PathBuf;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fslint-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

const UNKNOWN_TYPE: &str =
    "import(path : \"onshape/std/common.fs\", version : \"2960.0\");\nexport function f(x is NoSuchTypeAnywhere)\n{\n    return x;\n}\n";

/// Version policy (Onshape checks 11 / 11b, 20c/20d; the std's recorded history,
/// data/std_name_history.json): in a file whose header is older than the std copy, a
/// finding about a name the std exported at that version is an info that says so, one
/// about a name the std never exported keeps its severity, and call-arity is not
/// version-sensitive at all (Onshape still warns at header 1420, and the call throws).
#[test]
fn existence_findings_are_info_for_older_files_but_arity_is_not() {
    let Some(std) = std_dir::std_dir() else { return eprintln!("std copy not found; skipped") };
    let cfg = Config { std_dir: Some(std), ..Config::default() };
    let cur = lint_source("a.fs", &format!("FeatureScript 2960;\n{UNKNOWN_TYPE}"), &cfg).diagnostics;
    let t = cur.iter().find(|d| d.rule == "unknown-type").expect("unknown-type");
    assert_eq!(t.severity, Severity::Error);
    assert!(!t.message.contains("file targets"));
    // A name the std never exported: unknown at header 1000 as it is now.
    let old = lint_source("a.fs", &format!("FeatureScript 1000;\n{UNKNOWN_TYPE}"), &cfg).diagnostics;
    let t = old.iter().find(|d| d.rule == "unknown-type").expect("unknown-type");
    assert_eq!(t.severity, Severity::Error, "{}", t.message);
    assert!(!t.message.contains("file targets"), "{}", t.message);
    // A name the std exported at 1000 and removed since (checks 20c/20d: flagged from 1540).
    let gone = UNKNOWN_TYPE.replace("NoSuchTypeAnywhere", "SecondDirectionBoundingType");
    let old = lint_source("a.fs", &format!("FeatureScript 1000;\n{gone}"), &cfg).diagnostics;
    let t = old.iter().find(|d| d.rule == "unknown-type").expect("unknown-type");
    assert_eq!(t.severity, Severity::Info);
    assert!(
        t.message.ends_with("(file targets FeatureScript 1000; std is 2960: the Standard Library exported `SecondDirectionBoundingType` at version 1000 and no more)"),
        "{}",
        t.message
    );
    let arity = "FeatureScript 1000;\nimport(path : \"onshape/std/geometry.fs\", version : \"1000.0\");\nexport function f(context is Context)\n{\n    return clusterVertexQueries(context, qNothing(), 1);\n}\n";
    let d = lint_source("a.fs", arity, &cfg).diagnostics;
    let a = d.iter().find(|d| d.rule == "call-arity").expect("call-arity");
    assert_eq!(a.severity, Severity::Warning);
    assert!(a.message.starts_with("Function clusterVertexQueries with 3 argument(s) not found"), "{}", a.message);
    assert!(!a.message.contains("file targets"));
}

/// v6: a version search on the text of check 26 found Onshape's "Unused
/// declaration" marker from FeatureScript 1948 on (none at 1930 and below). An
/// older file gets the finding as an info that says so (the committed corpus
/// studios at header 1420, 708, 608 and 370 show none); from 1948 it is the
/// rule's warning, without a note.
#[test]
fn unused_declaration_is_a_warning_from_1948_only() {
    let src = |v: &str| {
        format!(
            "FeatureScript {v};\nimport(path : \"onshape/std/common.fs\", version : \"{v}.0\");\n\nconst UNUSED_1948 = 1;\nexport function usesNothing1948()\n{{\n    return 2;\n}}\n"
        )
    };
    let old = lint_source("a.fs", &src("1930"), &Config::default()).diagnostics;
    let t = old.iter().find(|d| d.rule == "unused-declaration").expect("unused-declaration");
    assert_eq!(t.severity, Severity::Info);
    assert!(t.message.starts_with("Unused declaration: UNUSED_1948"), "{}", t.message);
    assert!(
        t.message.ends_with("(file targets FeatureScript 1930: Onshape shows no \"Unused declaration\" marker below 1948 (check 26's text: none at 1930, marked at 1948))"),
        "{}",
        t.message
    );
    let new = lint_source("a.fs", &src("1948"), &Config::default()).diagnostics;
    let t = new.iter().find(|d| d.rule == "unused-declaration").expect("unused-declaration");
    assert_eq!(t.severity, Severity::Warning);
    assert_eq!(t.message, "Unused declaration: UNUSED_1948");
}

#[test]
fn near_miss_under_unresolved_import_is_a_warning_with_a_hint() {
    let src = "FeatureScript 2960;\nimport(path : \"onshape/std/common.fs\", version : \"2960.0\");\nimport(path : \"aaaaaaaaaaaaaaaaaaaaaaaa\", version : \"bbbbbbbbbbbbbbbbbbbbbbbb\");\nexport function f()\n{\n    return [qEverytihng(EntityType.BODY), fromTheOtherTab(), Nope::x];\n}\n";
    let d = lint_source("a.fs", src, &Config::default()).diagnostics;
    let rules: Vec<&str> = d.iter().map(|d| d.rule).collect();
    assert_eq!(rules, ["unresolved-import", "unknown-identifier"], "{d:#?}");
    assert_eq!(d[0].severity, Severity::Info);
    assert_eq!(d[1].severity, Severity::Warning);
    assert!(d[1].message.contains("Did you mean `qEverything`?"));
}

/// v5 phase 3: under unresolved imports, an assignment to a bare unknown name
/// is reported (an import cannot provide a variable), a lowercase non-callee
/// read is a likely-undeclared-variable info naming the unresolved imports (an
/// info since the v6 corpus triage: Onshape marked none of them), and a name a
/// resolved import supplies is neither.
#[test]
fn undeclared_assignments_and_likely_locals_under_unresolved_imports() {
    let header = "FeatureScript 2960;\nimport(path : \"onshape/std/common.fs\", version : \"2960.0\");\nimport(path : \"aaaaaaaaaaaaaaaaaaaaaaaa\", version : \"bbbbbbbbbbbbbbbbbbbbbbbb\");\n";
    let assign = format!("{header}export function f() {{ undeclaredTarget = 1; }}\n");
    // Doc-index mode: like every unknown name there, info (undocumented std
    // symbols exist); with the std copy: the rule's Warning default.
    let d = lint_source("a.fs", &assign, &Config::default()).diagnostics;
    let t = d.iter().find(|d| d.rule == "unknown-identifier").expect("unknown-identifier for the assignment target");
    assert_eq!(t.severity, Severity::Info);
    assert!(t.message.starts_with("Variable undeclaredTarget not found."), "{}", t.message);
    let Some(std) = std_dir::std_dir() else { return eprintln!("std copy not found; skipped") };
    let d = lint_source("a.fs", &assign, &Config { std_dir: Some(std), ..Config::default() }).diagnostics;
    let t = d.iter().find(|d| d.rule == "unknown-identifier").expect("unknown-identifier for the assignment target");
    assert_eq!(t.severity, Severity::Warning);
    let d = lint_source("a.fs", &format!("{header}export function f() {{ const x = someMissingLocal; return x; }}\n"), &Config::default())
        .diagnostics;
    let t = d.iter().find(|d| d.rule == "likely-undeclared-variable").expect("likely-undeclared-variable");
    assert_eq!(t.severity, Severity::Info);
    assert!(t.message.starts_with("Variable someMissingLocal not found."), "{}", t.message);
    assert!(t.message.contains("aaaaaaaaaaaaaaaaaaaaaaaa"), "names the unresolved import: {}", t.message);
    // Not version-sensitive: an old header keeps the info (a lowercase name no
    // import supplies looks the same in any version).
    let old = format!("FeatureScript 1000;\n{}", &header["FeatureScript 2960;\n".len()..]);
    let d = lint_source("a.fs", &format!("{old}export function f() {{ const x = someMissingLocal; return x; }}\n"), &Config::default())
        .diagnostics;
    let t = d.iter().find(|d| d.rule == "likely-undeclared-variable").expect("likely-undeclared-variable");
    assert_eq!(t.severity, Severity::Info);
    assert!(!t.message.contains("file targets"), "{}", t.message);
}

#[test]
fn resolved_import_symbols_are_neither_likely_locals_nor_unknown() {
    let dir = tmp("likely");
    let main = "FeatureScript 2960;\nimport(path : \"onshape/std/common.fs\", version : \"2960.0\");\nimport(path : \"cccccccccccccccccccccccc\", version : \"dddddddddddddddddddddddd\");\nexport function f()\n{\n    const read = helperConst;\n    helperConst = 4;\n    return read;\n}\n";
    let lib = "FeatureScript 2960;\nexport const helperConst = 3;\n";
    std::fs::write(dir.join("main.fs"), main).unwrap();
    std::fs::write(dir.join("cccccccccccccccccccccccc.fs"), lib).unwrap();
    let r = lint_files(&[dir.join("main.fs")], &Config { no_std: true, ..Config::default() }).unwrap();
    let got: Vec<(&str, &str)> =
        r.diagnostics.iter().filter(|d| d.file.ends_with("main.fs")).map(|d| (d.rule, d.message.as_str())).collect();
    assert_eq!(got, [("assign-to-constant", "Cannot assign to constant helperConst.")], "{got:?}");
    std::fs::remove_dir_all(&dir).ok();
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
        r.diagnostics.iter().filter(|d| d.file.ends_with("main.fs")).map(|d| (d.rule, d.message.as_str())).collect();
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "unknown-identifier");
    // A callee keeps Onshape's wording (check 19): "Function helperAA with 1 argument(s) not found".
    assert!(got[0].1.starts_with("Function helperAA with 1 argument(s) not found"), "{}", got[0].1);
    // 2. `--import-map` naming another file.
    std::fs::remove_file(dir.join("cccccccccccccccccccccccc.fs")).unwrap();
    std::fs::create_dir_all(dir.join("libs")).unwrap();
    std::fs::write(dir.join("libs/helpers.fs"), lib).unwrap();
    std::fs::write(dir.join("map.json"), r#"{ "cccccccccccccccccccccccc": "libs/helpers.fs" }"#).unwrap();
    let cfg = Config { no_std: true, import_map: Some(dir.join("map.json")), ..Config::default() };
    let r = lint_files(&[dir.join("main.fs")], &cfg).unwrap();
    let rules: Vec<&str> = r.diagnostics.iter().map(|d| d.rule).collect();
    assert_eq!(rules, ["unknown-identifier"]);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn std_source_facts_carry_their_basis() {
    let Some(std) = std_dir::std_dir() else { return eprintln!("std copy not found; skipped") };
    // skConstraint's documented table lacks localFirst; the std source reads it.
    let src = "FeatureScript 2960;\nimport(path : \"onshape/std/common.fs\", version : \"2960.0\");\nexport function f(sketch is Sketch)\n{\n    skConstraint(sketch, \"c\", { \"constraintType\" : ConstraintType.FIX, \"localFirst\" : \"a\", \"locallFirst\" : \"b\", \"bogusFieldName\" : 1 });\n}\n";
    let d = lint_source("a.fs", src, &Config { std_dir: Some(std), ..Config::default() }).diagnostics;
    let f: Vec<_> = d.iter().filter(|d| d.rule == "unknown-definition-field").collect();
    assert_eq!(f.len(), 2, "{d:#?}");
    assert!(f[0].message.contains("did you mean `localFirst`?"));
    assert_eq!(f[1].basis, "std-source");
    assert!(f.iter().all(|d| d.severity == Severity::Warning));
    let d = lint_source("a.fs", src, &Config { no_std: true, ..Config::default() }).diagnostics;
    let f: Vec<_> = d.iter().filter(|d| d.rule == "unknown-definition-field").collect();
    assert_eq!(f.len(), 3, "without std localFirst is only unconfirmed: {d:#?}");
    assert!(f.iter().any(|d| d.severity == Severity::Info));
}
