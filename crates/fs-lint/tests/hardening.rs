//! The hardening round: a run that cannot be read as a clean one.
//!
//! Every test here pins a behaviour that a consumer depends on: a file that
//! cannot be read is reported, a file with more problems than the diagnostic
//! cap allows says so, a file that exhausts the work budget says so, and a
//! file above the size limit is not read.

#![cfg(test)]

use fs_lint::{lint_files, lint_source, Config, Level};
use std::path::PathBuf;

fn tmp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fs-lint-hardening-{}-{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the temporary directory");
    dir
}

fn write(dir: &std::path::Path, name: &str, text: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, text).expect("the file");
    path
}

/// A file that cannot be read does not stop the run: the other files are
/// linted, and the unreadable one is reported.
#[test]
fn an_unreadable_file_is_reported_and_the_run_continues() {
    let dir = tmp_dir("unreadable");
    let good = write(&dir, "good.fs", "FeatureScript 3132;\nexport const A = 1;\n");
    let bad = write(&dir, "bad.fs", "not valid at all");
    // A directory cannot be read as a file.
    let dir_as_file = dir.join("a-directory");
    std::fs::create_dir_all(&dir_as_file).expect("the directory");

    let report = lint_files(&[good.clone(), bad.clone(), dir_as_file.clone()], &Config::default()).expect("the run");
    assert_eq!(report.summary.files_failed, 1, "the directory is not a file: {report:?}");
    assert_eq!(report.file_errors.len(), 1);
    assert_eq!(report.file_errors[0].file, dir_as_file.display().to_string());
    assert!(report.file_errors[0].message.contains("could not be read"), "{}", report.file_errors[0].message);
    // The other two files were linted as usual: the good one is clean, the
    // bad one has its syntax error.
    assert!(!report.diagnostics.iter().any(|d| d.file == good.display().to_string()), "the good file has no findings");
    assert!(report.diagnostics.iter().any(|d| d.file == bad.display().to_string()), "the bad file was linted");
}

/// A file with more problems than the diagnostic cap allows says so: its
/// findings are incomplete, and a consumer has to be able to tell.
#[test]
fn a_file_with_more_problems_than_the_cap_says_so() {
    let dir = tmp_dir("truncated");
    // Every `\q` is an undocumented escape: one diagnostic each, and the cap
    // is 500.
    let src = format!("FeatureScript 3132;\nconst S = \"{}\";\n", "\\q".repeat(600));
    let path = write(&dir, "many.fs", &src);

    let result = lint_source(&path.display().to_string(), &src, &Config::default());
    assert!(result.truncated, "the file has 600 problems and the cap is 500");
    assert!(result.diagnostics.len() < 600, "the diagnostics are capped, not all of them reported: {}", result.diagnostics.len());

    let report = lint_files(&[path], &Config::default()).expect("the run");
    assert_eq!(report.summary.truncated_files, 1);
    assert_eq!(report.truncated_files.len(), 1);
    assert!(report.summary.truncated_files > 0);
}

/// A file whose analysis runs out of budget says so: an incomplete analysis
/// must not be read as a clean one.
#[test]
fn a_file_that_exhausts_the_budget_says_so() {
    let dir = tmp_dir("budget");
    let src = "FeatureScript 3132;\nexport const A = 1;\n";
    let path = write(&dir, "a.fs", src);

    // A deadline of zero seconds is already spent.
    let cfg = Config { timeout: Some(0), ..Config::default() };
    let result = lint_source(&path.display().to_string(), src, &cfg);
    assert!(
        result.diagnostics.iter().any(|d| d.rule == "analysis-budget-exhausted"),
        "the budget was spent, but nothing said so: {:#?}",
        result.diagnostics.iter().map(|d| (&d.rule, &d.message)).collect::<Vec<_>>()
    );
}

/// A file above the size limit is not read: it is reported instead.
#[test]
fn a_file_above_the_size_limit_is_not_read() {
    let dir = tmp_dir("size");
    let src = format!("FeatureScript 3132;\n{}export const A = 1;\n", "// pad\n".repeat(200));
    let path = write(&dir, "big.fs", &src);

    let cfg = Config { max_file_size: Some(16), ..Config::default() };
    let report = lint_files(std::slice::from_ref(&path), &cfg).expect("the run");
    assert_eq!(report.summary.files_failed, 1);
    assert!(report.file_errors[0].message.contains("larger than the limit"), "{}", report.file_errors[0].message);
    assert!(report.diagnostics.is_empty(), "the file was not read");

    // Without the limit, the same file is read.
    let report = lint_files(&[path], &Config::default()).expect("the run");
    assert_eq!(report.summary.files_failed, 0);
}

/// The configuration file speaks the same words as the command line.
#[test]
fn the_configuration_speaks_the_command_lines_words() {
    for (word, level) in [
        ("allow", Level::Allow),
        ("off", Level::Allow),
        ("info", Level::Info),
        ("warn", Level::Warning),
        ("warning", Level::Warning),
        ("deny", Level::Error),
        ("error", Level::Error),
    ] {
        assert_eq!(Level::parse(word), Some(level), "{word}");
        let json = format!("{{\"rules\": {{\"unused-variable\": \"{word}\"}}}}");
        let cfg: Config = serde_json::from_str(&json).unwrap_or_else(|e| panic!("{word}: {e}"));
        assert_eq!(cfg.rules.get("unused-variable"), Some(&level), "{word}");
    }
}

/// A key that the configuration does not know is an error: a typo must not
/// leave the linter running with its defaults.
#[test]
fn an_unknown_configuration_key_is_an_error() {
    let json = r#"{"rule": {"unused-variable": "allow"}}"#;
    let err = serde_json::from_str::<Config>(json).expect_err("the key `rule` is not `rules`");
    assert!(err.to_string().contains("rule"), "{err}");
}
