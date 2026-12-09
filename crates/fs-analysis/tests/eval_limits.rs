// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Evaluation-depth limits of the linter's interpreter-backed evaluation
//! (docs/MEMORY_AUDIT.md, R1).
//!
//! A site whose evaluation recurses past the interpreter's call depth, or
//! forces a chain of constants longer than it, is left without a speculative
//! finding, as a site that runs out of fuel is (`eval_fuel.rs`). A site after
//! it that genuinely fails its typecheck is still reported.

use fs_analysis::eval::Evaluator;
use fs_analysis::{analyze, Options};
use fs_interp::Value;

const STD: &str = "FeatureScript 2960;\nimport(path : \"onshape/std/common.fs\", version : \"2960.0\");\n";

/// A mock std directory (the real Standard Library is not bundled). The
/// typecheck predicates of `LengthBoundSpec` and `AngleBoundSpec` accept
/// strings only, so a number fails both.
struct MockStd {
    dir: std::path::PathBuf,
}

impl MockStd {
    /// `None` if the mock cannot be written.
    fn new(tag: &str) -> Option<MockStd> {
        let dir = std::env::temp_dir().join(format!("fs-analysis-depth-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).ok()?;
        let std = fs_analysis::stdlib::StdIndex::get();
        let length = std.typecheck_predicate("LengthBoundSpec")?;
        let angle = std.typecheck_predicate("AngleBoundSpec")?;
        std::fs::write(
            dir.join("common.fs"),
            format!(
                "FeatureScript 1;\n// MOCK module for tests only\nexport predicate {length}(value)\n{{\n    value is string;\n}}\nexport predicate {angle}(value)\n{{\n    value is string;\n}}\n"
            ),
        )
        .ok()?;
        Some(MockStd { dir })
    }

    fn opts(&self) -> Options {
        Options { std_dir: Some(self.dir.clone()), ..Options::default() }
    }
}

impl Drop for MockStd {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.dir).ok();
    }
}

/// The line of each finding of `rule` in `src` (`None` if `src` does not
/// parse).
fn lines_of(src: &str, opts: &Options, rule: &str) -> Option<Vec<usize>> {
    let m = fs_syntax::parse_module(src).ok()?;
    Some(analyze(&m, opts).into_iter().filter(|f| f.rule == rule).map(|f| line_at(src, f.span.start)).collect())
}

/// The line of the byte `offset` of `src`.
fn line_at(src: &str, offset: u32) -> usize {
    src.get(..usize::try_from(offset).unwrap_or(0)).unwrap_or("").matches('\n').count().saturating_add(1)
}

/// The lines of the `typecheck-failed` findings in `src`.
fn failed_typecheck_lines(src: &str, opts: &Options) -> Option<Vec<usize>> {
    lines_of(src, opts, "typecheck-failed")
}

/// The line of the first line of `src` that holds `text`.
fn line_of(src: &str, text: &str) -> Option<usize> {
    Some(src.lines().position(|l| l.contains(text))?.saturating_add(1))
}

/// A function named like the typecheck predicate shadows it: the linter's
/// evaluation of `B as LengthBoundSpec` runs user code, here a recursion
/// that never ends. Before the depth limit it reached the end of the stack
/// and took the linter down with it.
#[test]
fn a_site_whose_evaluation_recurses_past_the_depth_is_left_alone() {
    let mock = MockStd::new("recursion").unwrap();
    let src = format!(
        "{STD}function canBeLengthBoundSpec(value) {{ return canBeLengthBoundSpec(value); }}\nexport const B = 5 as LengthBoundSpec;\nexport const A = 5 as AngleBoundSpec;\n"
    );
    let lines = failed_typecheck_lines(&src, &mock.opts()).unwrap();
    let genuine = line_of(&src, "export const A").unwrap();
    assert_eq!(lines, vec![genuine], "{lines:?}");
}

/// Constants are forced lazily, each within the evaluation of the one before
/// it: a chain longer than the depth is refused where a short one evaluates.
#[test]
fn a_site_that_forces_too_long_a_chain_of_constants_is_left_alone() {
    let mock = MockStd::new("chain").unwrap();
    let mut src = String::from(STD);
    src.push_str("const c0 = 1;\n");
    for i in 1..=200 {
        src.push_str(&format!("const c{i} = c{} + 1;\n", i - 1));
    }
    src.push_str(
        "export const S = c10 as LengthBoundSpec;\nexport const B = c200 as LengthBoundSpec;\nexport const A = 5 as AngleBoundSpec;\n",
    );
    let lines = failed_typecheck_lines(&src, &mock.opts()).unwrap();
    let expected = [line_of(&src, "export const S").unwrap(), line_of(&src, "export const A").unwrap()];
    assert_eq!(lines, expected, "{lines:?}");
}

/// The interpreter behind the evaluator is used site after site: one that
/// stopped at the depth evaluates the next expression as if it were the first.
#[test]
fn the_evaluator_is_ready_for_the_next_site() {
    let mock = MockStd::new("evaluator").unwrap();
    let mut src = String::from(STD);
    src.push_str("function spin() { return spin(); }\nconst c0 = 1;\n");
    for i in 1..=200 {
        src.push_str(&format!("const c{i} = c{} + 1;\n", i - 1));
    }
    let m = fs_syntax::parse_module(&src).expect("parses");
    let mut ev = Evaluator::with_std(&m, &mock.dir).expect("evaluates");

    assert!(ev.eval_src("spin()").is_err());
    assert!(ev.eval_src("c200").is_err());
    assert_eq!(ev.eval_src("1 + 1").ok(), Some(Value::from(2.0)));
    // The module is the one linted, not the std module of the predicate.
    assert_eq!(ev.eval_src("@getLanguageVersion()").ok(), Some(Value::from(2960.0)));
    // A chain within the depth is forced, after the longer one was refused
    // part-way.
    assert_eq!(ev.eval_src("c10").ok(), Some(Value::from(11.0)));
    // ...and the std predicate is still reached with it.
    assert_eq!(ev.eval_src("canBeLengthBoundSpec(\"s\")").ok(), Some(Value::from(true)));
    assert_eq!(ev.eval_src("canBeLengthBoundSpec(c10)").ok(), Some(Value::from(false)));
}
