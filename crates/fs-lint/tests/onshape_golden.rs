// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Golden diagnostics from Onshape FeatureScript 3132. The expectations live in
//! `tests/onshape/checks/results.json` (the one record of every check: what Onshape showed, every
//! run of it, and `expect`, the mapping to the linter), which `tools/onshape/check.py verify`
//! ties to the check files and to recorded notices; `RESULTS.md` is generated from it.
//! For every check file, the warnings and errors the linter reports must be exactly the
//! Onshape-observed ones: rule, severity, line, the column where Onshape's marker starts at the
//! same place, and a message that starts with Onshape's text (`linter_text` where the linter's
//! wording differs from Onshape's). Yellow markers whose feature Onshape hides are errors here
//! (the feature-hiding policy); runtime-only failures are warnings; where Onshape's marker is
//! yellow and the linter reports an info by a recorded decision, the entry is an info expectation
//! with `onshape`: "warning" (check 19b). Checks Onshape showed clean
//! must have no warning or error. Needs the std copy (skipped without it).

#[path = "../../../tests/support/std_dir.rs"]
mod std_dir;

use fs_lint::{lint_source, Config};
use fs_syntax::Severity::{self, Error, Warning};
use serde::Deserialize;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// One `expect` entry: Onshape's marker and the diagnostic the linter must report for it.
#[derive(Deserialize)]
struct Expect {
    line: u32,
    col: Option<u32>,
    severity: String,
    rule: String,
    text: String,
    #[serde(default)]
    linter_text: Option<String>,
    /// The linter reports it where Onshape shows no marker: the reason (a rule
    /// beyond Onshape static). `check.py verify` checks that silence.
    #[serde(default)]
    linter_only: Option<String>,
    /// Onshape's marker is this severity where the linter's is lower (yellow,
    /// an info here: check 19b); recorded so that the marker is not lost.
    #[serde(default)]
    onshape: Option<String>,
}

#[derive(Deserialize)]
struct Check {
    file: String,
    expect: Vec<Expect>,
}

#[derive(Deserialize)]
struct Results {
    checks: Vec<Check>,
}

fn severity(s: &str) -> Severity {
    match s {
        "error" => Error,
        "warning" => Warning,
        _ => Severity::Info,
    }
}

#[test]
fn onshape_checks_match_onshape_markers() {
    let Some(std) = std_dir::std_dir() else { return eprintln!("std copy not found; skipped") };
    let cfg = Config { std_dir: Some(std), ..Config::default() };
    let dir = root().join("tests/onshape/checks");
    let results: Results =
        serde_json::from_str(&std::fs::read_to_string(dir.join("results.json")).expect("tests/onshape/checks/results.json"))
            .expect("results.json parses");
    let mut on_disk: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
        // A file named by an element id is a resolved import source (the text of a tab of the verification
        // document, read by the linter for `import(path : "<element id>", ...)`), not a check.
        .filter(|n| {
            n.ends_with(".fs")
                && !n
                    .strip_suffix(".fs")
                    .is_some_and(|s| s.len() == 24 && s.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()))
        })
        .collect();
    on_disk.sort();
    let mut listed: Vec<String> = results.checks.iter().map(|c| c.file.clone()).collect();
    listed.sort();
    assert_eq!(on_disk, listed, "every check file needs a record in results.json, and none without a file");
    let mut failures = Vec::new();
    for check in &results.checks {
        let path = dir.join(&check.file);
        let src = std::fs::read_to_string(&path).unwrap();
        let diags = lint_source(path.to_str().unwrap(), &src, &cfg).diagnostics;
        let got: Vec<_> = diags.iter().filter(|d| matches!(d.severity, Error | Warning)).collect();
        // An `info` expectation is matched against the linter's infos below, not zipped with the
        // warnings and errors: where Onshape puts "Variable x set but not used" (check 28b), or
        // where Onshape's marker is yellow and the linter reports an info by a recorded decision
        // (`onshape`: "warning"; check 19b).
        let golden: Vec<_> = check.expect.iter().filter(|e| e.severity != "info").collect();
        if got.len() != golden.len() {
            failures.push(format!(
                "{}: {} warning/error diagnostics, expected {}: {:#?}",
                check.file,
                got.len(),
                golden.len(),
                got.iter().map(|d| (d.line, d.column, d.rule, d.message.as_str())).collect::<Vec<_>>()
            ));
            continue;
        }
        // Each expectation is matched to a finding of its own: two findings of
        // the same rule at the same place are matched as a set, because the
        // order of the expectation list is the order Onshape's notices were
        // recorded in, and carries no meaning.
        let mut used = vec![false; got.len()];
        for e in golden {
            if let Some(why) = &e.linter_only {
                assert!(!why.trim().is_empty(), "{}: linter-only finding {}:{} without a reason", check.file, e.line, e.col.unwrap_or(0));
            }
            let text = e.linter_text.as_deref().unwrap_or(&e.text);
            let found = got.iter().enumerate().position(|(i, d)| {
                !used[i]
                    && d.line == e.line
                    && e.col.is_none_or(|c| d.column == c)
                    && d.severity == severity(&e.severity)
                    && d.rule == e.rule
                    && d.message.starts_with(text)
            });
            match found {
                Some(i) => used[i] = true,
                None => {
                    let at = got
                        .iter()
                        .find(|d| d.line == e.line && e.col.is_none_or(|c| d.column == c) && d.rule == e.rule)
                        .map(|d| format!("{}:{} {:?} {} \"{}\"", d.line, d.column, d.severity, d.rule, d.message))
                        .unwrap_or_else(|| "no finding there".to_string());
                    failures
                        .push(format!("{}: got {at}, expected {}:{:?} {} {} \"{text}...\"", check.file, e.line, e.col, e.severity, e.rule));
                }
            }
        }
        for e in check.expect.iter().filter(|e| e.severity == "info") {
            assert!(e.onshape.as_deref().is_none_or(|s| s == "warning"), "{}: `onshape` names a yellow marker of Onshape", check.file);
            let text = e.linter_text.as_deref().unwrap_or(&e.text);
            let ok = diags.iter().any(|d| {
                matches!(d.severity, fs_syntax::Severity::Info)
                    && d.line == e.line
                    && e.col.is_none_or(|c| d.column == c)
                    && d.rule == e.rule
                    && d.message.starts_with(text)
            });
            if !ok {
                failures.push(format!(
                    "{}: no info {}:{:?} {:?} \"{text}...\" (Onshape has a marker there)",
                    check.file, e.line, e.col, e.rule
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
