// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Guardians for the M04 caps on the size-taking builtins
//! (`docs/MEMORY_AUDIT.md`), added in the close-up review of that fix: the
//! element cap alone understated `@repeatString` (its result is `n × len(s)`
//! BYTES), and `@concatenateArrays`/`@mergeMaps` had no cap at all, so a
//! doubling loop could still drive an allocation failure.
//!
//! Pre-fix the first two tests FAIL fast and safely: `@repeatString` allocates
//! ~64 MiB and succeeds, `@concatenateArrays` builds 1.4M elements and
//! succeeds. Post-fix both are refused with a runtime error. The last test is
//! a regression guard (passes both ways) that within-cap use is unchanged.

use fs_interp::intrinsics::{MAX_ALLOC_BYTES, MAX_ALLOC_ELEMENTS};
use fs_interp::{Interp, MemoryLoader, StubKernel};

fn interp() -> Interp {
    let mut loader = MemoryLoader::default();
    loader.modules.insert("test/main.fs".into(), String::new());
    Interp::new(Box::new(StubKernel::new()), Box::new(loader))
}

fn eval_err(src: &str) -> String {
    let mut i = interp();
    let m = i.load_module("test/main.fs").unwrap();
    i.eval_in(&m, src).unwrap_err().to_string()
}

/// `@repeatString` output is `n × len(s)` bytes: 64 KiB × 1025 is 64 MiB + 1 KiB,
/// just over `MAX_ALLOC_BYTES`. Count-only capping allowed this.
#[test]
fn repeat_string_is_capped_by_bytes() {
    let big = "x".repeat(64 * 1024);
    let n = MAX_ALLOC_BYTES / big.len() + 1;
    assert!(big.len().saturating_mul(n) > MAX_ALLOC_BYTES, "test must ask past the byte cap");
    let err = eval_err(&format!("@repeatString(\"{big}\", {n})"));
    assert!(err.contains("@repeatString"), "{err}");
    assert!(err.contains("bytes"), "{err}");
}

/// `@concatenateArrays` output is the sum of its inputs: two 700001-element
/// ranges total 1400002 elements, past the element cap. (One argument: an
/// array of arrays, as the std library calls it.)
#[test]
fn concatenate_arrays_is_capped_by_elements() {
    let half = MAX_ALLOC_ELEMENTS / 2 + 1;
    let err = eval_err(&format!("@concatenateArrays([@range(0, 1, {half}), @range(0, 1, {half})])"));
    assert!(err.contains("@concatenateArrays"), "{err}");
    assert!(err.contains("elements"), "{err}");
}

/// Regression guard (passes with and without the caps): ordinary sizes still
/// evaluate exactly as before.
#[test]
fn within_cap_use_is_unchanged() {
    let mut i = interp();
    let m = i.load_module("test/main.fs").unwrap();
    let v = i.eval_in(&m, "@repeatString(\"ab\", 3) ~ \"|\" ~ @size(@concatenateArrays([@range(0, 1, 5), @range(0, 1, 5)]))").unwrap();
    assert_eq!(v.as_str(), Some("ababab|10"));
}
