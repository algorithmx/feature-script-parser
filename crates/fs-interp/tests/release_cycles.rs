// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Memory-audit guardian tests (M09): the `StubKernel` accumulators are
//! capped, so an embedder keeping one stub kernel across runs cannot grow
//! `calls`/`output` without bound. Within the caps, recording is exact.

use fs_interp::{Interp, MemoryLoader, StubKernel, Value, MAX_OUTPUT_BYTES, MAX_RECORDED_CALLS};

/// Build an interpreter with `main` as `test/main.fs` plus extra modules.
fn interp(modules: &[(&str, &str)]) -> Interp {
    let mut loader = MemoryLoader::default();
    for (path, src) in modules {
        loader.modules.insert(path.to_string(), src.to_string());
    }
    Interp::new(Box::new(StubKernel::new()), Box::new(loader))
}

fn stub(i: &Interp) -> &StubKernel {
    i.kernel.as_any().downcast_ref::<StubKernel>().unwrap()
}

/// `@print` output is capped: thousands of prints through one kept kernel
/// must not grow `output` past the byte budget.
#[test]
fn stub_kernel_output_is_capped() {
    let mut i = interp(&[(
        "test/main.fs",
        r#"function run() { for (var k = 0; k < 5000; k += 1) { @print("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"); } }"#,
    )]);
    let m = i.load_module("test/main.fs").unwrap();
    // 5000 x 64 chars = 320 KiB of prints; the cap is 64 KiB.
    i.eval_in(&m, "run()").unwrap();
    let out = stub(&i).output.borrow();
    assert!(out.len() <= MAX_OUTPUT_BYTES, "stub output grew past the cap: {} bytes", out.len());
    // Everything within the cap is recorded exactly: the first prints are
    // all there, unmodified.
    assert_eq!(out.len(), MAX_OUTPUT_BYTES, "the cap leaves the budget unfilled");
    assert!(out.starts_with("0123456789abcdef"));
    assert!(out.ends_with("0123456789abcdef"));
}

/// Unhandled-builtin records are capped: only the first `MAX_RECORDED_CALLS`
/// are kept, later ones are still answered `NotHandled` but not recorded.
#[test]
fn stub_kernel_calls_are_capped() {
    let mut i = interp(&[("test/main.fs", "")]);
    let m = i.load_module("test/main.fs").unwrap();
    // Unimplemented is deliberately not catchable, so each call is its own
    // (failed) evaluation. Well past the 1024 cap.
    for k in 0..1500 {
        let err = i.eval_in(&m, &format!("@mysteryBuiltin({k}, {k})")).unwrap_err();
        assert!(err.to_string().contains("@mysteryBuiltin"), "{err}");
    }
    let calls = stub(&i).calls.borrow();
    assert!(calls.len() <= MAX_RECORDED_CALLS, "stub recorded {} calls, past the cap", calls.len());
    assert_eq!(calls.len(), MAX_RECORDED_CALLS, "the cap should be reached by 1500 calls");
    // The first calls are recorded exactly as before.
    assert_eq!(calls[0].name, "@mysteryBuiltin");
    assert_eq!(calls[0].args, vec![Value::from(0.0), Value::from(0.0)]);
    assert_eq!(calls[1023].name, "@mysteryBuiltin");
    assert_eq!(calls[1023].args, vec![Value::from(1023.0), Value::from(1023.0)]);
}
