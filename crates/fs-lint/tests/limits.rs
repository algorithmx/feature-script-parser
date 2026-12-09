// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Nesting limits (docs/MEMORY_AUDIT.md, R2): the deepest tree the parser
//! accepts passes every consumer within the documented stack, in a child
//! process on it, in debug and release builds alike. Each probe prints its
//! measured stack; with `FS_LIMITS_MEASURE=1` that is all it does.
//!
//! With `FS_LIMITS_MEASURE=1` each probe's measured stack is printed instead:
//!
//! ```text
//! FS_LIMITS_MEASURE=1 cargo test -p fs-lint --test limits -- --nocapture
//! FS_LIMITS_MEASURE=1 cargo test -p fs-lint --release --test limits -- --nocapture
//! ```

#[path = "../../../tests/support/shapes.rs"]
mod shapes;
#[path = "../../../tests/support/stack.rs"]
mod stack;

use fs_lint::{lint_source, Config};
use fs_syntax::ast::ItemKind;
use fs_syntax::{parse_module, print_module};
use std::sync::Arc;

/// Everything a consumer can do with a parsed module, by name.
const CONSUMERS: &[&str] =
    &["parse", "visit", "print", "json", "json_pretty", "debug", "debug_flat", "clone", "eq", "drop", "lint", "lint_std", "eval"];

/// A module with the std library importable, for the `lint_std` probe.
struct MockStd {
    dir: std::path::PathBuf,
}

impl MockStd {
    /// `None` if the directory cannot be written.
    fn new() -> Option<MockStd> {
        let dir = std::env::temp_dir().join(format!("fs-lint-limits-{}", std::process::id()));
        std::fs::create_dir_all(&dir).ok()?;
        let pred = fs_analysis::stdlib::StdIndex::get().typecheck_predicate("LengthBoundSpec")?;
        std::fs::write(
            dir.join("common.fs"),
            format!("FeatureScript 1;\n// MOCK module for tests only\nexport predicate {pred}(value)\n{{\n    value is string;\n}}\n"),
        )
        .ok()?;
        Some(MockStd { dir })
    }
}

impl Drop for MockStd {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.dir).ok();
    }
}

/// One probe, `<shape>:<consumer>:<depth>`: the stack in bytes it used
/// (`None` if the probe cannot be run). The module is parsed on the measuring
/// stack, outside the measured part (the parser has its own `parse` probe);
/// the consumer then runs inside it.
fn run(spec: &str) -> Option<usize> {
    let mut parts = spec.split(':');
    let shape = parts.next()?.to_string();
    let consumer = parts.next()?.to_string();
    let depth: usize = parts.next()?.parse().ok()?;
    let levels = shapes::levels_for(&shape, depth)?;
    let src = shapes::module_of(&shape, levels)?;
    let module = Arc::new(stack::on_stack(64 * 1024 * 1024, || parse_module(&src).ok())??);
    assert_eq!(shapes::tree_depth(&module), depth, "{shape} at {depth}");
    let _std = (consumer == "lint_std" || consumer == "eval").then(MockStd::new).flatten();
    let used = stack::used(move || {
        match consumer.as_str() {
            "parse" => {
                let m = parse_module(&src).ok()?;
                Some(shapes::tree_depth(&m))
            }
            "visit" => Some(shapes::tree_depth(&module)),
            "print" => Some(print_module(&module).len()),
            "json" => serde_json::to_string(&*module).ok().map(|json| json.len()),
            "json_pretty" => serde_json::to_string_pretty(&*module).ok().map(|json| json.len()),
            "debug" => Some(format!("{module:#?}").len()),
            "debug_flat" => Some(format!("{module:?}").len()),
            "clone" => Some(shapes::tree_depth(&module.clone())),
            // Two references that are equal, to compare the whole tree.
            "eq" => Some(usize::from(*module == *module.clone())),
            "drop" => {
                let mut owned = module;
                Arc::get_mut(&mut owned)?;
                drop(owned);
                Some(0)
            }
            "lint" => Some(lint_source("t.fs", &src, &Config { no_std: true, ..Config::default() }).diagnostics.len()),
            "lint_std" => {
                let cfg = Config { std_dir: Some(_std.as_ref()?.dir.clone()), ..Config::default() };
                Some(
                    lint_source("t.fs", &format!("import(path : \"onshape/std/common.fs\", version : \"1.0\");\n{src}"), &cfg)
                        .diagnostics
                        .len(),
                )
            }
            "eval" => {
                // The linter's `bounds` pass: a closed constant expression evaluated.
                let ItemKind::Const(v) = &module.items.first()?.kind else { return None };
                let mut ev = fs_analysis::eval::Evaluator::local(&module)?;
                Some(ev.eval(v.init.as_ref()?).map(|_| 1).unwrap_or(0))
            }
            _ => None,
        }
    })?;
    used.value?;
    Some(used.bytes)
}

/// One probe per child: the test binary re-run with `FS_LIMIT_CHILD`.
const TAG: &str = "fs-lint-limits";
const TEST: &str = "deepest_tree_passes_every_consumer";

/// The child mode of the test below.
const TAG_DEEP: &str = "fs-lint-limits-deep";
const TEST_DEEP: &str = "a_value_deep_by_nesting_is_linted_not_crashed";

/// A file whose constant is a value that is deep by nesting: a loop that
/// builds `a = [a]` leaves a chain of arrays. Dropping, comparing and writing
/// such a value recursed once per level and overflowed the stack, so linting
/// the file aborted (docs/MEMORY_AUDIT.md, R3).
const DEEP_VALUE: &str = concat!(
    "import(path : \"onshape/std/common.fs\", version : \"1.0\");\n",
    "function build(n) { var a = []; for (var i = 0; i < n; i += 1) { a = [a]; } return a; }\n",
    "const T = build(50000);\n",
    "export const B = T as LengthBoundSpec;\n",
);

/// `<shape>:<consumer>:<depth>` for every shape that can be `depth` deep. The
/// `eval` probe evaluates the module's constant, so it is for the expression
/// shapes only.
fn specs(depth: usize) -> Vec<String> {
    shapes::all_names()
        .into_iter()
        .filter(|s| shapes::levels_for(s, depth).is_some())
        .flat_map(|s| {
            CONSUMERS.iter().filter(|c| **c != "eval" || shapes::Shape::from_name(s).is_some()).map(move |c| format!("{s}:{c}:{depth}"))
        })
        .collect()
}

#[test]
fn deepest_tree_passes_every_consumer() {
    if let Some(p) = stack::child_probe(TAG) {
        let bytes = run(&p.spec).expect("measured");
        stack::result(&format!("{bytes} {}", p.spec));
        return;
    }
    // The deepest tree the parser accepts by default.
    let depth = usize::try_from(fs_syntax::MAX_TREE_DEPTH).expect("fits");
    let specs = specs(depth);
    assert!(specs.len() > 200, "{}", specs.len());
    let budget = stack::budget();
    let mut worst = (0usize, String::new());
    for spec in &specs {
        let bytes = stack::used_in_child(TEST, TAG, spec).unwrap_or_else(|| panic!("{spec}: overflowed the measuring stack"));
        println!("{:>8} KiB  {spec}  ({:>3}% of the budget)", bytes / 1024, bytes * 100 / budget);
        if bytes > worst.0 {
            worst = (bytes, spec.clone());
        }
        if !stack::measuring() {
            assert!(
                bytes <= budget,
                "{spec} used {bytes} bytes, over the {budget}-byte budget of a {} KiB stack",
                stack::DOCUMENTED_STACK / 1024
            );
        }
    }
    println!(
        "deepest tree at depth {depth}: worst {} KiB ({}) of a {budget}-byte budget on a {} KiB stack",
        worst.0 / 1024,
        worst.1,
        stack::DOCUMENTED_STACK / 1024
    );
}

#[test]
fn a_value_deep_by_nesting_is_linted_not_crashed() {
    if let Some(_p) = stack::child_probe(TAG_DEEP) {
        // The child: lint the file on the documented stack. A value deep
        // enough to overflow it would kill the child, which is how a
        // regression shows up: as a failed test, once.
        let std = MockStd::new().expect("the mock std library");
        let cfg = Config { std_dir: Some(std.dir.clone()), ..Config::default() };
        let diags = lint_source("t.fs", DEEP_VALUE, &cfg).diagnostics;
        stack::result(&format!("{} {:?}", diags.len(), diags.iter().map(|d| d.rule).collect::<Vec<_>>()));
        return;
    }
    let (status, lines) = stack::child(TEST_DEEP, TAG_DEEP, "deep-value").expect("the child");
    assert!(status.success(), "{status:?} {lines:?}");
    let line = lines.first().unwrap_or_else(|| panic!("no result {lines:?}"));
    // The value does not satisfy the typecheck of `LengthBoundSpec`, which the
    // mock library checks with a predicate: the finding is reported, the file
    // is linted.
    assert!(line.contains("typecheck-failed"), "{line}");
}
