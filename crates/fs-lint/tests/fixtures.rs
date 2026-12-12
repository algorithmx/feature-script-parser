// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Regression fixtures at the workspace root:
//!
//! * `tests/fixtures/{pass,fail}/*.fs` run twice: without a std-library copy
//!   (visibility from the documentation index) and with it (import graph +
//!   interpreter typechecks).
//! * `tests/fixtures/std/{pass,fail}/*.fs` need the std copy.
//!
//! Each fixture starts with `// fixture: doc-derived` or `// fixture: Onshape-confirmed
//! (FS 3132), onshape-cases NN` (every expectation matches a marker, or the absence of
//! one, observed in Onshape FeatureScript 3132; see `tests/onshape/cases/results.csv`) and a
//! `// source:` line citing the official documentation. Doc-derived fixtures that were
//! partly calibrated carry a `// onshape:` line naming the cases and what Onshape did.
//! `tools/update_fixture_expectations.py` regenerates expectation lines for review. Fail fixtures list
//! `// expect: <rule> @ <line>` lines (both modes), `// expect-std: ...` lines
//! (std mode only), and `// ignore: <rule>`. Pass fixtures must produce no diagnostics.
//!
//! The std copy is looked up as `$FS_STD_DIR`, `$FS_STD_CORPUS`, `onshape-std-library-mirror/`
//! inside the repository, or a copy beside it (tests/support/std_dir.rs). The std-mode tests
//! print a note and skip if none exists; `std_copy.rs` fails in that case.

#[path = "../../../tests/support/std_dir.rs"]
mod std_dir;

use fs_lint::{lint_source, Config};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixtures(kind: &str) -> Vec<PathBuf> {
    let dir = root().join("tests/fixtures").join(kind);
    let mut v: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "fs"))
        // A file named by an element id is the text of an imported tab, resolved
        // by `import(path : "<element id>", ...)`, not a fixture of its own (the
        // same convention as the Onshape check files).
        .filter(|p| !is_element_id(p))
        .collect();
    v.sort();
    assert!(!v.is_empty(), "no fixtures in {}", dir.display());
    v
}

/// The file name (without the extension) is an element id: 24 hex digits.
fn is_element_id(path: &Path) -> bool {
    path.file_stem().is_some_and(|s| {
        let s = s.to_string_lossy();
        s.len() == 24 && s.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    })
}

fn header_ok(src: &str, path: &Path) {
    assert!(
        src.starts_with("// fixture: doc-derived") || src.starts_with("// fixture: Onshape-confirmed"),
        "{}: missing `// fixture:` provenance marker",
        path.display()
    );
    assert!(src.lines().nth(1).is_some_and(|l| l.starts_with("// source: ")), "{}: missing `// source:` line", path.display());
}

fn cfg(std: Option<&Path>) -> Config {
    Config { std_dir: std.map(Path::to_path_buf), ..Config::default() }
}

fn check_pass(kind: &str, std: Option<&Path>) {
    for p in fixtures(kind) {
        let src = std::fs::read_to_string(&p).unwrap();
        header_ok(&src, &p);
        let d = lint_source(&p.display().to_string(), &src, &cfg(std)).diagnostics;
        let got: Vec<_> = d.iter().map(|d| format!("{}:{} {} {}", d.line, d.column, d.rule, d.message)).collect();
        assert!(got.is_empty(), "{} (std: {std:?}): expected no diagnostics, got:\n{}", p.display(), got.join("\n"));
    }
}

fn check_fail(kind: &str, std: Option<&Path>) {
    let mut failures = Vec::new();
    for p in fixtures(kind) {
        let src = std::fs::read_to_string(&p).unwrap();
        header_ok(&src, &p);
        let mut want: Vec<(String, u32)> = Vec::new();
        let mut ignore: Vec<String> = Vec::new();
        for l in src.lines() {
            let exp = l.strip_prefix("// expect: ").or_else(|| if std.is_some() { l.strip_prefix("// expect-std: ") } else { None });
            if let Some(r) = exp {
                let (rule, line) = r.split_once(" @ ").expect("`// expect: rule @ line`");
                want.push((rule.trim().to_string(), line.trim().parse().expect("line number")));
            } else if let Some(r) = l.strip_prefix("// ignore: ") {
                ignore.push(r.trim().to_string());
            }
        }
        assert!(!want.is_empty(), "{}: fail fixture without expectations", p.display());
        let d = lint_source(&p.display().to_string(), &src, &cfg(std)).diagnostics;
        let mut got: Vec<(String, u32)> =
            d.iter().filter(|d| !ignore.iter().any(|i| i == d.rule)).map(|d| (d.rule.to_string(), d.line)).collect();
        want.sort();
        got.sort();
        if want != got {
            failures.push(format!("{} (std: {}):\n  expected {want:?}\n  got      {got:?}", p.display(), std.is_some()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn pass_fixtures_are_clean_without_std() {
    check_pass("pass", None);
}

#[test]
fn fail_fixtures_match_expectations_without_std() {
    check_fail("fail", None);
}

#[test]
fn pass_fixtures_are_clean_with_std() {
    let Some(d) = std_dir::std_dir() else { return eprintln!("std copy not found; skipped") };
    check_pass("pass", Some(&d));
    check_pass("std/pass", Some(&d));
}

#[test]
fn fail_fixtures_match_expectations_with_std() {
    let Some(d) = std_dir::std_dir() else { return eprintln!("std copy not found; skipped") };
    check_fail("fail", Some(&d));
    check_fail("std/fail", Some(&d));
}

#[test]
fn every_diagnostic_rule_is_registered_with_a_doc_source() {
    for kind in ["pass", "fail", "std/pass", "std/fail"] {
        for p in fixtures(kind) {
            let src = std::fs::read_to_string(&p).unwrap();
            let d = lint_source("x", &src, &Config::default()).diagnostics;
            for d in d {
                assert!(fs_analysis::rules::rule(d.rule).is_some(), "unregistered rule {}", d.rule);
                assert!(!d.doc.is_empty(), "rule {} has no doc source", d.rule);
            }
        }
    }
}

/// v5 plan §4: every documented symbol of the Standard Library's sketch module
/// must be referenced by some fixture, so a signature or definition-table
/// change in the docs surfaces as a fixture update instead of silently
/// untested behaviour. `std/pass/sketch_api.fs` covers Sketch,
/// newSketchOnPlane, skSolve, skLineSegment, skCircle and skConstraint;
/// `pass/sketch_coverage.fs` the rest.
#[test]
fn every_documented_sketch_symbol_is_referenced_by_a_fixture() {
    let mut text = String::new();
    for kind in ["pass", "fail", "std/pass", "std/fail"] {
        for p in fixtures(kind) {
            text.push_str(&std::fs::read_to_string(p).unwrap());
        }
    }
    let index = fs_analysis::stdlib::StdIndex::get();
    let missing: Vec<String> = index
        .names()
        .filter(|n| index.lookup(n).iter().any(|s| s.module == "sketch.fs"))
        .filter(|n| !text.contains(n))
        .map(|n| n.to_string())
        .collect();
    assert!(missing.is_empty(), "documented sketch.fs symbols referenced by no fixture: {missing:?}");
}

/// Every active (non-`allow_by_default`) rule in `RULES` must have at least one
/// positive `// expect:` or `// expect-std:` assertion in `tests/fixtures/` so a
/// registered rule cannot silently go dead without breaking the fixture gate.
/// Only `analysis-budget-exhausted` is exempt because it requires a synthetic
/// evaluation/wall-clock budget (tested in `crates/fs-lint/tests/hardening.rs`).
#[test]
fn every_active_rule_is_exercised_by_a_fail_fixture() {
    let mut covered = std::collections::HashSet::new();
    for kind in ["fail", "std/fail"] {
        for p in fixtures(kind) {
            let src = std::fs::read_to_string(&p).unwrap();
            for line in src.lines() {
                let exp = line.strip_prefix("// expect: ").or_else(|| line.strip_prefix("// expect-std: "));
                if let Some((rule, _)) = exp.and_then(|s| s.split_once(" @ ")) {
                    covered.insert(rule.trim().to_string());
                }
            }
        }
    }
    let missing: Vec<&str> = fs_analysis::rules::RULES
        .iter()
        .filter(|r| !r.allow_by_default && r.id != "analysis-budget-exhausted")
        .map(|r| r.id)
        .filter(|id| !covered.contains(*id))
        .collect();
    assert!(missing.is_empty(), "active rules with no `// expect:` coverage in tests/fixtures/{{fail,std/fail}}: {missing:?}");
}
