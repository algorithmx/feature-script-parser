// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Guardians for the interpreter-backed evaluation budget (M04) and the
//! element caps on the size-taking builtins: a hostile or pathological
//! linted file must be refused (no diagnostic, no hang, no growth), never
//! executed without a limit.

use fs_analysis::eval::EVAL_STEP_LIMIT;
use fs_analysis::{analyze, Options};

fn rules_with(src: &str, opts: &Options) -> Vec<String> {
    let m = fs_syntax::parse_module(src).expect("parses");
    analyze(&m, opts).into_iter().map(|f| f.rule.to_string()).collect()
}

const STD: &str = "FeatureScript 2960;\nimport(path : \"onshape/std/common.fs\", version : \"2960.0\");\n";

/// A mock std directory (the real Standard Library is not bundled): its
/// `LengthBoundSpec` typecheck predicate accepts only strings, so a number
/// or boolean value fails the typecheck while a string passes.
struct MockStd {
    dir: std::path::PathBuf,
}

impl MockStd {
    fn new(tag: &str) -> MockStd {
        let dir = std::env::temp_dir().join(format!("fs-analysis-fuel-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pred = fs_analysis::stdlib::StdIndex::get().typecheck_predicate("LengthBoundSpec").unwrap().to_string();
        std::fs::write(
            dir.join("common.fs"),
            format!("FeatureScript 1;\n// MOCK module for tests only\nexport predicate {pred}(value)\n{{\n    value is string;\n}}\n"),
        )
        .unwrap();
        MockStd { dir }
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

/// M04: a module constant whose initializer loops is forced when a
/// typecheck site names it. Pre-fix the loop runs to completion, the
/// predicate returns false and a `typecheck-failed` finding appears (this
/// test fails); with the fuel budget the evaluation is refused and nothing
/// is reported.
#[test]
fn loop_in_forced_constant_is_refused() {
    let _std = MockStd::new("loop");
    let loop_bound = 2 * EVAL_STEP_LIMIT;
    let src = format!(
        "{STD}function f() {{ var n = 0; while (n < {loop_bound}) {{ n += 1; }} return false; }}\nconst T = f();\nexport const B = T as LengthBoundSpec;\n"
    );
    let r = rules_with(&src, &_std.opts());
    assert!(!r.iter().any(|x| x == "typecheck-failed"), "{r:?}");
}

/// M04: the size-taking builtins refuse a count above the element cap, so an
/// oversized allocation is a clean refusal, not a `typecheck-failed` from a
/// successfully evaluated value. Pre-fix the array is built and the
/// finding appears (this test fails).
#[test]
fn oversized_builtin_allocation_is_refused() {
    let _std = MockStd::new("cap");
    let n = 2 * u64::try_from(fs_interp::intrinsics::MAX_ALLOC_ELEMENTS).unwrap_or(u64::MAX);
    let src = format!("{STD}const R = @range(0, 1, {n});\nexport const B = R as LengthBoundSpec;\n");
    let r = rules_with(&src, &_std.opts());
    assert!(!r.iter().any(|x| x == "typecheck-failed"), "{r:?}");
}

/// Regression (passes with and without the fix): ordinary numeric
/// evaluation of a bound spec still reports the same findings, and an
/// ordinary small `as` typecheck still reports a genuinely failing value
/// while accepting a valid one.
#[test]
fn ordinary_evaluation_is_unchanged() {
    let _std = MockStd::new("regression");
    // A bound spec whose numbers must be evaluated: 10 > 3.
    let src = format!(
        "{STD}annotation {{ \"Feature Type Name\" : \"F\" }}\nexport const f = defineFeature(function(context is Context, id is Id, definition is map)\n    precondition\n    {{\n        definition.a is boolean;\n        isLength(definition.x, {{ (meter) : [2 * 5, 3, 4 * 5] }});\n    }}\n    {{\n        println(definition.a);\n    }});\n"
    );
    let r = rules_with(&src, &_std.opts());
    assert!(r.iter().any(|x| x == "bound-spec-range"), "{r:?}");
    // A genuinely failing value is still reported; a valid one is not.
    let bad = format!("{STD}export const B = 5 as LengthBoundSpec;\n");
    let good = format!("{STD}export const B = \"ok\" as LengthBoundSpec;\n");
    let rb = rules_with(&bad, &_std.opts());
    let rg = rules_with(&good, &_std.opts());
    assert!(rb.iter().any(|x| x == "typecheck-failed"), "{rb:?}");
    assert!(!rg.iter().any(|x| x == "typecheck-failed"), "{rg:?}");
}
