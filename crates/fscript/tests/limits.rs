// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! The nesting limit through the command line (docs/MEMORY_AUDIT.md, R2):
//! `check`, `dump` and `lint` report a tree over the limit like any other
//! hard syntax error — with its span — exit 1, and go on with the next file;
//! a tree at the limit passes. The binary runs in a child process on the
//! documented stack, in a debug build as in release.

#[path = "../../../tests/support/shapes.rs"]
mod shapes;
#[path = "../../../tests/support/stack.rs"]
mod stack;

use fs_syntax::LineIndex;
use std::path::PathBuf;
use std::process::{Command, ExitStatus};

const LIMIT: u32 = fs_syntax::MAX_TREE_DEPTH;

/// A directory of files for one test.
struct Files {
    dir: PathBuf,
}

impl Files {
    /// `None` if the directory cannot be created.
    fn new(tag: &str) -> Option<Files> {
        let dir = std::env::temp_dir().join(format!("fscript-limits-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).ok()?;
        Some(Files { dir })
    }

    /// The path fscript takes for the file. A write that fails shows when
    /// fscript cannot read the file.
    fn write(&self, name: &str, src: &str) -> String {
        let _ = std::fs::write(self.dir.join(name), src);
        self.dir.join(name).display().to_string()
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.dir).ok();
    }
}

/// `fscript args...` on a main thread of the documented stack: its exit
/// status and everything it wrote.
fn fscript(args: &[&str]) -> Option<(ExitStatus, String)> {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_fscript"));
    cmd.args(args);
    stack::output_of(&mut stack::on_documented_stack(&cmd))
}

fn code(status: &ExitStatus) -> i32 {
    status.code().unwrap_or(-1)
}

/// A module whose deepest path is `depth` nodes, over the limit or under it.
fn module(shape: &str, depth: usize) -> Option<String> {
    shapes::module_of(shape, shapes::levels_for(shape, depth)?)
}

/// The shapes that cost the most stack to parse and to walk.
const HEAVY: &[&str] = &["map", "lambda", "try", "stmt-function"];

#[test]
fn check_reports_a_tree_over_the_limit_and_goes_on() {
    let files = Files::new("check").unwrap();
    for shape in HEAVY {
        let deep = module(shape, usize::try_from(LIMIT).unwrap() + 1).unwrap();
        let e = fs_syntax::parse_module(&deep).expect_err("over the limit");
        let index = LineIndex::new(&deep);
        let at = index.line_col(e.span.start);
        let deep_path = files.write(&format!("deep-{shape}.fs"), &deep);
        let good_path = files.write("good.fs", "FeatureScript 2;\nexport const OK = 1;\n");
        let orders = [("deep first", [deep_path.as_str(), good_path.as_str()]), ("good first", [good_path.as_str(), deep_path.as_str()])];
        for (name, order) in orders {
            let (status, out) = fscript(&["check", order[0], order[1]]).unwrap();
            assert_eq!(code(&status), 1, "{shape}, {name}: {out}");
            let expected = format!(
                "deep-{shape}.fs:{}:{}: error[syntax-error]: nesting exceeds the implementation limit of {LIMIT} levels",
                at.line, at.col
            );
            assert!(out.contains(&expected), "{shape}, {name}: expected `{expected}` in\n{out}");
            assert!(out.contains("2 files, 1 ok, 1 failed"), "{shape}, {name}: {out}");
            assert!(!out.contains("good.fs"), "{shape}, {name}: the good file is not reported: {out}");
        }
    }
}

#[test]
fn dump_refuses_a_tree_over_the_limit() {
    let files = Files::new("dump").unwrap();
    for shape in HEAVY {
        let deep = files.write(&format!("deep-{shape}.fs"), &module(shape, usize::try_from(LIMIT).unwrap() + 1).unwrap());
        for json in [false, true] {
            let mut args = vec!["dump"];
            if json {
                args.push("--json");
            }
            args.push(&deep);
            let (status, out) = fscript(&args).unwrap();
            assert_eq!(code(&status), 1, "{shape}, json {json}: {out}");
            assert!(
                out.contains(&format!("error: nesting exceeds the implementation limit of {LIMIT} levels")),
                "{shape}, json {json}: {out}"
            );
            assert!(out.contains('^'), "{shape}: the caret of the rendered error: {out}");
        }
    }
}

#[test]
fn lint_json_counts_the_recovered_file_and_keeps_the_span() {
    let files = Files::new("lint").unwrap();
    for shape in HEAVY {
        let deep = module(shape, usize::try_from(LIMIT).unwrap() + 1).unwrap();
        let e = fs_syntax::parse_module(&deep).expect_err("over the limit");
        let index = LineIndex::new(&deep);
        let start = index.line_col(e.span.start);
        let end = index.line_col(e.span.end);
        let deep_path = files.write(&format!("deep-{shape}.fs"), &deep);
        // The good file has a diagnostic of its own, to show it was linted.
        let good_path = files.write("good.fs", "FeatureScript 2;\nconst UNINITIALISED;\n");
        let args = ["lint", "--format", "json", "--no-std", &deep_path, &good_path];
        let (status, out) = fscript(&args).unwrap();
        assert_eq!(code(&status), 1, "{shape}: {out}");
        let report: serde_json::Value = serde_json::from_str(&out).unwrap_or_else(|err| panic!("{shape}: {err}: {out}"));
        let summary = &report["summary"];
        assert_eq!(summary["recovered_files"], 1, "{shape}: {report}");
        assert!(summary["error"].as_u64().unwrap_or(0) >= 1, "{shape}: {report}");
        assert_eq!(report["files"], 2, "{shape}: {report}");
        let diags = report["diagnostics"].as_array().expect("diagnostics");
        let limit: Vec<&serde_json::Value> = diags
            .iter()
            .filter(|d| d["rule"] == "syntax-error" && d["message"].as_str().is_some_and(|m| m.contains("implementation limit")))
            .collect();
        assert!(!limit.is_empty(), "{shape}: {report}");
        for d in &limit {
            let file = d["file"].as_str().unwrap();
            assert!(file.ends_with(&format!("deep-{shape}.fs")), "{shape}: {d}");
            assert_eq!(d["severity"], "error", "{d}");
            assert_eq!(d["line"], start.line, "{d}");
            assert_eq!(d["column"], start.col, "{d}");
            assert_eq!(d["end_line"], end.line, "{d}");
            assert_eq!(d["end_column"], end.col, "{d}");
            assert_eq!(d["byte_start"], e.span.start, "{d}");
            assert_eq!(d["byte_end"], e.span.end, "{d}");
            assert!(e.span.end > e.span.start, "{d}");
        }
        // The good file was linted too: its own diagnostic is there.
        assert!(
            diags.iter().any(|d| d["file"].as_str().is_some_and(|f| f.ends_with("good.fs")) && d["rule"] == "const-without-initializer"),
            "{shape}: {report}"
        );
        // The text form says the same.
        let (status, out) = fscript(&["lint", "--no-std", &deep_path, &good_path]).unwrap();
        assert_eq!(code(&status), 1, "{shape}: {out}");
        assert!(out.contains("1 file(s) had syntax errors"), "{shape}: {out}");
        assert!(
            out.contains(&format!("error[syntax-error]: nesting exceeds the implementation limit of {LIMIT} levels")),
            "{shape}: {out}"
        );
    }
}

#[test]
fn a_tree_at_the_limit_passes_every_command() {
    let files = Files::new("at-limit").unwrap();
    for shape in HEAVY {
        let (at, _) = shapes::depths_around(shape, usize::try_from(LIMIT).unwrap()).unwrap();
        let path = files.write(&format!("at-{shape}.fs"), &module(shape, at).unwrap());
        let (status, out) = fscript(&["check", &path]).unwrap();
        assert_eq!(code(&status), 0, "{shape}: {out}");
        assert!(out.contains("1 files, 1 ok, 0 failed"), "{shape}: {out}");
        let (status, out) = fscript(&["dump", "--json", &path]).unwrap();
        assert_eq!(code(&status), 0, "{shape}: {out}");
        assert!(out.contains("\"DEEP\"") || out.contains("\"deep\""), "{shape}: {out}");
        let (status, out) = fscript(&["lint", "--format", "json", "--no-std", &path]).unwrap();
        assert_eq!(code(&status), 0, "{shape}: {out}");
        let report: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(report["summary"]["recovered_files"], 0, "{shape}: {report}");
        assert_eq!(report["summary"]["error"], 0, "{shape}: {report}");
    }
}
