// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! `fscript check`: the syntax checker's own surface.
//!
//! `check` reports every error-severity syntax diagnostic — the hard parse
//! errors and the conformance errors (a missing header, the `✨` version
//! placeholder, an undocumented escape, a reserved word, a bare `throw`, a
//! `@name` without a call, a `new` of something else than a box, a
//! parenthesized assignment target, an operator that cannot be overloaded) —
//! and exits 1 when there is one. The exit status is 0 for a clean file, 1 for
//! findings and 2 for a usage error.

use std::path::PathBuf;
use std::process::{Command, ExitStatus};

/// A directory of files for one test.
struct Files {
    dir: PathBuf,
}

impl Files {
    /// `None` if the directory cannot be created.
    fn new(tag: &str) -> Option<Files> {
        let dir = std::env::temp_dir().join(format!("fscript-check-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).ok()?;
        Some(Files { dir })
    }

    /// The path fscript takes for the file.
    fn write(&self, name: &str, src: &str) -> String {
        let _ = std::fs::write(self.dir.join(name), src);
        self.dir.join(name).display().to_string()
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// `fscript args...`: its exit status and everything it wrote.
fn fscript(args: &[&str]) -> (ExitStatus, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_fscript"));
    cmd.args(args);
    let out = cmd.output().expect("the binary runs");
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    (out.status, text)
}

fn code(status: &ExitStatus) -> i32 {
    status.code().unwrap_or(-1)
}

/// A file with a header and nothing else: it has no error.
const CLEAN: &str = "FeatureScript 3132;\nconst x = 1;\n";

/// One file per error-severity syntax diagnostic, with the rule it must be
/// reported under.
const ERRORS: &[(&str, &str, &str)] = &[
    ("missing-header.fs", "missing-version-header", "const x = 1;\n"),
    ("placeholder.fs", "version-placeholder", "FeatureScript ✨;\nconst x = 1;\n"),
    ("escape.fs", "undocumented-escape", "FeatureScript 3132;\nconst x = \"a\\qb\";\n"),
    ("reserved.fs", "reserved-word", "FeatureScript 3132;\nconst case = 1;\n"),
    ("throw.fs", "throw-without-value", "FeatureScript 3132;\nfunction f() { throw; }\n"),
    ("builtin.fs", "builtin-without-call", "FeatureScript 3132;\nfunction f() { @size; }\n"),
    ("new.fs", "new-non-box", "FeatureScript 3132;\nfunction f() { new map(); }\n"),
    ("paren.fs", "parenthesized-assignment-target", "FeatureScript 3132;\nfunction f(m) { (m).x = 1; }\n"),
    ("operator.fs", "operator-not-overloadable", "FeatureScript 3132;\noperator==(a, b) { return true; }\n"),
    ("hard.fs", "syntax-error", "FeatureScript 3132;\nfunction f( {\n"),
];

#[test]
fn a_clean_file_passes() {
    let files = Files::new("clean").expect("a directory");
    let path = files.write("clean.fs", CLEAN);
    let (status, text) = fscript(&["check", &path]);
    assert_eq!(code(&status), 0, "{text}");
    assert!(text.contains("1 ok"), "{text}");
}

#[test]
fn every_error_is_reported() {
    let files = Files::new("errors").expect("a directory");
    for (name, rule, src) in ERRORS {
        let path = files.write(name, src);
        let (status, text) = fscript(&["check", &path]);
        assert_eq!(code(&status), 1, "{name}: {text}");
        assert!(text.contains(rule), "{name}: {rule} is not reported: {text}");
    }
}

#[test]
fn the_json_report_names_the_diagnostic() {
    let files = Files::new("json").expect("a directory");
    let path = files.write("missing-header.fs", "const x = 1;\n");
    let (status, text) = fscript(&["check", &path, "--format", "json"]);
    assert_eq!(code(&status), 1, "{text}");
    assert!(text.contains("\"schema\": \"fs-check/1\""), "{text}");
    assert!(text.contains("\"rule\": \"missing-version-header\""), "{text}");
    assert!(text.contains("\"files_with_errors\": 1"), "{text}");
    assert!(text.contains("\"error\": 1"), "{text}");
}

#[test]
fn a_usage_error_exits_two() {
    // No paths.
    let (status, _) = fscript(&["check"]);
    assert_eq!(code(&status), 2, "no paths");
    // An unknown option.
    let (status, _) = fscript(&["check", "--nope", "x.fs"]);
    assert_eq!(code(&status), 2, "an unknown option");
    // An unknown command.
    let (status, _) = fscript(&["nope"]);
    assert_eq!(code(&status), 2, "an unknown command");
}

#[test]
fn the_version_and_the_help_are_printed() {
    let (status, text) = fscript(&["--version"]);
    assert_eq!(code(&status), 0, "{text}");
    assert!(text.starts_with("fscript "), "{text}");
    let (status, text) = fscript(&["check", "--help"]);
    assert_eq!(code(&status), 0, "{text}");
    assert!(text.contains("fscript check"), "{text}");
}

#[test]
fn an_unreadable_file_does_not_stop_the_run() {
    // A file that cannot be read is reported, and the other files are
    // checked. The exit status is 1: the run did not do its work.
    let Some(files) = Files::new("unreadable") else { return };
    let good = files.write("good.fs", "FeatureScript 3132;\nexport const A = 1;\n");
    let bad = files.write("bad.fs", "this is not a program");
    // A path that is not there.
    let missing = files.dir.join("missing.fs").display().to_string();

    let (status, text) = fscript(&["check", &good, &bad, &missing]);
    assert_eq!(status.code(), Some(1), "{text}");
    assert!(text.contains("could not be read"), "{text}");
    // The bad file's own error is reported as well: the run continued.
    assert!(text.contains("syntax-error") || text.contains("expected"), "{text}");
}

#[test]
fn a_directory_of_symbolic_links_is_walked_once() {
    // A link that points at an ancestor of itself would make the walk never
    // end; the walk skips a directory it has already seen.
    let Some(files) = Files::new("symlink") else { return };
    let sub = files.dir.join("sub");
    std::fs::create_dir_all(&sub).expect("the subdirectory");
    std::fs::write(sub.join("a.fs"), "FeatureScript 3132;\nexport const A = 1;\n").expect("the file");
    // A link back to the parent: the walk must not follow it for ever.
    #[cfg(unix)]
    {
        let link = sub.join("loop");
        if std::os::unix::fs::symlink(&files.dir, &link).is_ok() {
            let (status, text) = fscript(&["check", &files.dir.display().to_string()]);
            assert_eq!(status.code(), Some(0), "{text}");
            assert!(text.contains("1 files"), "the file is checked once: {text}");
        }
    }
}

#[test]
fn the_check_report_says_a_file_could_not_be_read() {
    let Some(files) = Files::new("report") else { return };
    let missing = files.dir.join("missing.fs").display().to_string();
    let (status, text) = fscript(&["check", &missing, "--format", "json"]);
    assert_eq!(status.code(), Some(1), "{text}");
    assert!(text.contains("\"file_errors\""), "{text}");
    assert!(text.contains("could not be read"), "{text}");
    assert!(text.contains("\"files_failed\": 1"), "{text}");
}

#[test]
fn the_check_command_is_configured_the_way_lint_is() {
    // A syntax rule that is an info is reported by default, and `--allow` turns
    // it off: the same configuration the linter uses.
    let Some(files) = Files::new("config") else { return };
    let path = files.write("a.fs", "FeatureScript 3132;\nconst A = 1;\nvar b is number;\n");

    let (status, text) = fscript(&["check", &path]);
    assert_eq!(status.code(), Some(0), "an info is not an error: {text}");
    assert!(text.contains("typed-var-without-initializer"), "{text}");

    let (status, text) = fscript(&["check", &path, "--allow", "typed-var-without-initializer"]);
    assert_eq!(status.code(), Some(0), "{text}");
    assert!(!text.contains("typed-var-without-initializer"), "the rule is off: {text}");
}

#[test]
fn the_check_findings_go_to_stdout() {
    // The report is what a pipe reads: the findings are on stdout, not stderr.
    let Some(files) = Files::new("stdout") else { return };
    let path = files.write("a.fs", "FeatureScript 3132;\nvar b is number;\n");
    let out = Command::new(env!("CARGO_BIN_EXE_fscript")).args(["check", &path]).output().expect("the binary runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("typed-var-without-initializer"), "the finding is on stdout: {stdout}");
}

#[test]
fn the_sarif_report_is_well_formed() {
    let Some(files) = Files::new("sarif") else { return };
    let path = files.write("a.fs", "FeatureScript 3132;\nconst A = 1;\nvar b is number;\n");
    let out = Command::new(env!("CARGO_BIN_EXE_fscript")).args(["lint", &path, "--format", "sarif"]).output().expect("the binary runs");
    let text = String::from_utf8_lossy(&out.stdout);
    let json: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}: {text}"));
    assert_eq!(json["version"], "2.1.0");
    let run = &json["runs"][0];
    assert_eq!(run["tool"]["driver"]["name"], "fscript");
    assert_eq!(run["invocations"][0]["executionSuccessful"], true, "{json}");
    assert_eq!(run["properties"]["fscript"]["files_failed"], 0, "{json}");
    assert_eq!(run["properties"]["fscript"]["truncated_files"], 0, "{json}");
    assert_eq!(run["properties"]["fscript"]["recovered_files"], 0, "{json}");
    let rules = run["tool"]["driver"]["rules"].as_array().expect("the rules");
    assert!(!rules.is_empty(), "the rules of the run are named");
    for r in rules {
        assert!(r["id"].is_string(), "a rule id: {r}");
        assert!(r["defaultConfiguration"]["level"].is_string(), "a level: {r}");
    }
    let results = run["results"].as_array().expect("the results");
    assert!(!results.is_empty(), "the findings are results");
    for r in results {
        assert!(r["ruleId"].is_string(), "a rule id: {r}");
        assert!(r["message"]["text"].is_string(), "a message: {r}");
        assert!(r["partialFingerprints"]["fscript/v1"].is_string(), "a fingerprint: {r}");
        assert!(r["locations"][0]["physicalLocation"]["region"]["startLine"].is_number(), "a position: {r}");
    }
}

#[test]
fn std_option_errors_exit_two_for_eval_and_std_check() {
    for command in ["eval", "std-check"] {
        for args in [vec![command, "--std"], vec![command]] {
            let (status, text) = fscript(&args);
            assert_eq!(code(&status), 2, "{args:?}: {text}");
            assert!(text.contains("--std"), "{args:?}: {text}");
        }
    }
}
