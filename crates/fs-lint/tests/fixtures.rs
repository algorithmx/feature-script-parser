//! Regression fixtures: `tests/fixtures/{pass,fail}/*.fs` at the workspace root.
//!
//! Each fixture starts with `// fixture: doc-derived` (or `Onshape-confirmed`, once a
//! file has been checked against Onshape itself; none have been yet) and a
//! `// source:` line citing the official documentation. Fail fixtures list
//! `// expect: <rule> @ <line>` lines; `// ignore: <rule>` drops a rule from the
//! comparison. Pass fixtures must produce no diagnostics at all.

use fs_lint::{lint_source, Config};
use std::path::{Path, PathBuf};

fn fixtures(kind: &str) -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures").join(kind);
    let mut v: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "fs"))
        .collect();
    v.sort();
    assert!(!v.is_empty(), "no fixtures in {}", dir.display());
    v
}

fn header_ok(src: &str, path: &Path) {
    assert!(
        src.starts_with("// fixture: doc-derived") || src.starts_with("// fixture: Onshape-confirmed"),
        "{}: missing `// fixture:` provenance marker",
        path.display()
    );
    assert!(src.lines().nth(1).is_some_and(|l| l.starts_with("// source: ")), "{}: missing `// source:` line", path.display());
}

#[test]
fn pass_fixtures_are_clean() {
    for p in fixtures("pass") {
        let src = std::fs::read_to_string(&p).unwrap();
        header_ok(&src, &p);
        let (d, _) = lint_source(&p.display().to_string(), &src, &Config::default());
        let got: Vec<_> = d.iter().map(|d| format!("{}:{} {} {}", d.line, d.column, d.rule, d.message)).collect();
        assert!(got.is_empty(), "{}: expected no diagnostics, got:\n{}", p.display(), got.join("\n"));
    }
}

#[test]
fn fail_fixtures_match_expectations() {
    let mut failures = Vec::new();
    for p in fixtures("fail") {
        let src = std::fs::read_to_string(&p).unwrap();
        header_ok(&src, &p);
        let mut want: Vec<(String, u32)> = Vec::new();
        let mut ignore: Vec<String> = Vec::new();
        for l in src.lines() {
            if let Some(r) = l.strip_prefix("// expect: ") {
                let (rule, line) = r.split_once(" @ ").expect("`// expect: rule @ line`");
                want.push((rule.trim().to_string(), line.trim().parse().expect("line number")));
            } else if let Some(r) = l.strip_prefix("// ignore: ") {
                ignore.push(r.trim().to_string());
            }
        }
        assert!(!want.is_empty(), "{}: fail fixture without expectations", p.display());
        let (d, _) = lint_source(&p.display().to_string(), &src, &Config::default());
        let mut got: Vec<(String, u32)> =
            d.iter().filter(|d| !ignore.contains(&d.rule)).map(|d| (d.rule.clone(), d.line)).collect();
        want.sort();
        got.sort();
        if want != got {
            failures.push(format!("{}:\n  expected {want:?}\n  got      {got:?}", p.display()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_diagnostic_rule_is_registered_with_a_doc_source() {
    for kind in ["pass", "fail"] {
        for p in fixtures(kind) {
            let src = std::fs::read_to_string(&p).unwrap();
            let (d, _) = lint_source("x", &src, &Config::default());
            for d in d {
                assert!(fs_analysis::rules::rule(&d.rule).is_some(), "unregistered rule {}", d.rule);
                assert!(!d.doc.is_empty(), "rule {} has no doc source", d.rule);
            }
        }
    }
}
