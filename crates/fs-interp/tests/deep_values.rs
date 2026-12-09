// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! A value that is deep by nesting (docs/MEMORY_AUDIT.md, R3).
//!
//! A loop that builds `a = [a]` leaves a chain of containers thousands of
//! levels deep, while no call recurses and the tree of the program is a few
//! nodes deep. Dropping, comparing, hashing and writing such a value recursed
//! once per level and overflowed the stack: `fscript lint` on a file with such
//! a constant aborted with "thread 'main' has overflowed its stack". The four
//! operations now work from an explicit stack.
//!
//! The test runs them on the documented 2 MiB stack, in a child process, in a
//! debug build as in release.

#[path = "../../../tests/support/stack.rs"]
mod stack;

use fs_interp::{Interp, MemoryLoader, StubKernel, Value};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

/// The child mode of this test.
const TAG: &str = "fs-interp-deep-values";
/// The test the child re-runs.
const TEST: &str = "a_deep_value_is_dropped_compared_hashed_and_written";

/// How deep the values are. The reproducer of the audit used 300,000 levels;
/// 50,000 overflow the stack of the recursive implementation on the
/// documented stack, and keep the test quick.
const DEPTH: usize = 50_000;

/// A module whose constants are values of the three kinds that nest: a chain
/// of arrays, a chain of maps, and a chain of boxes.
const SRC: &str = concat!(
    "FeatureScript 2;\n",
    "function deepArray(n) { var a = []; for (var i = 0; i < n; i += 1) { a = [a]; } return a; }\n",
    "function deepMap(n) { var a = { \"x\": 1 }; for (var i = 0; i < n; i += 1) { a = { \"x\": a }; } return a; }\n",
    "function deepBox(n) { var a = new box(1); for (var i = 0; i < n; i += 1) { a = new box(a); } return a; }\n",
);

/// The module and the three values, loaded once.
fn values() -> (Interp, Rc<fs_interp::env::ModuleEnv>) {
    let mut loader = MemoryLoader::default();
    loader.modules.insert("test/main.fs".to_string(), SRC.to_string());
    let mut i = Interp::new(Box::new(StubKernel::new()), Box::new(loader));
    let m = i.load_module("test/main.fs").expect("the module");
    (i, m)
}

/// The value of `call`, built `depth` levels deep.
fn build(i: &mut Interp, m: &Rc<fs_interp::env::ModuleEnv>, call: &str, depth: usize) -> Value {
    i.eval_in(m, &format!("{call}({depth})")).expect("the deep value")
}

/// Write, compare, hash and drop a deep value: the four operations that used
/// to recurse once per level.
fn exercise(v: &Value) -> String {
    // Written.
    let text = v.to_string();
    // Compared with an equal value.
    assert_eq!(v, &v.clone(), "a value equals its copy");
    // Hashed: equal values hash the same.
    let mut hasher = DefaultHasher::new();
    v.hash(&mut hasher);
    let mut copy = DefaultHasher::new();
    v.clone().hash(&mut copy);
    assert_eq!(hasher.finish(), copy.finish(), "a value hashes like its copy");
    text
}

#[test]
fn a_deep_value_is_dropped_compared_hashed_and_written() {
    if let Some(_p) = stack::child_probe(TAG) {
        let (mut i, m) = values();
        let mut report = Vec::new();
        for call in ["deepArray", "deepMap", "deepBox"] {
            let v = build(&mut i, &m, call, DEPTH);
            let text = exercise(&v);
            report.push(format!("{call} {}", text.len()));
            drop(v);
        }
        stack::result(&report.join(" "));
        return;
    }
    // The parent: the child does the work on the documented stack. A value
    // deep enough to overflow it would kill the child, which is how a
    // regression shows up: as a failed test, once.
    let (status, lines) = stack::child(TEST, TAG, "deep").expect("the child");
    assert!(status.success(), "{status:?} {lines:?}");
    let line = lines.first().unwrap_or_else(|| panic!("no result {lines:?}"));
    // Every value is written in full: the text of a value `DEPTH` levels deep
    // is at least four characters per level.
    for call in ["deepArray", "deepMap", "deepBox"] {
        let length: usize = line
            .split_whitespace()
            .skip_while(|w| *w != call)
            .nth(1)
            .and_then(|w| w.parse().ok())
            .unwrap_or_else(|| panic!("{call}: no length in {line:?}"));
        assert!(length > DEPTH * 2, "{call}: written as {length} characters, too short for {DEPTH} levels");
    }
}

/// The values of a smaller depth are written as before: the ordinary
/// representations are unchanged (the byte-exact check is in
/// `cyclic_values.rs`).
/// The index of a whole number: the value itself, for every whole number a
/// program can index with.
#[test]
fn a_whole_number_is_its_own_index() {
    let whole = [
        (0.0f64, 0usize),
        (1.0, 1),
        (2.0, 2),
        (7.0, 7),
        (255.0, 255),
        (65535.0, 65535),
        (1_000_000.0, 1_000_000),
        (1e9, 1_000_000_000),
        (4_503_599_627_370_496.0, 4_503_599_627_370_496),
    ];
    for (n, expected) in whole {
        assert_eq!(fs_interp::value::whole_index(n), Some(expected), "{n}");
    }
    // Not whole numbers, negative ones, and the ones that do not fit a `usize`.
    for n in [0.5f64, -1.0, -0.5, f64::NAN, f64::INFINITY, 9_007_199_254_740_992.0] {
        assert_eq!(fs_interp::value::whole_index(n), None, "{n}");
    }
}

#[test]
fn a_shallow_value_is_written_as_before() {
    let (mut i, m) = values();
    let v = build(&mut i, &m, "deepArray", 1);
    // One level: an array with one element, the empty array.
    assert_eq!(v.to_string(), "[ [] ]");
    let w = build(&mut i, &m, "deepMap", 1);
    assert_eq!(w.to_string(), "{ \"x\" : { \"x\" : 1 } }");
    let b = build(&mut i, &m, "deepBox", 1);
    assert_eq!(b.to_string(), "box(box(1))");
}
