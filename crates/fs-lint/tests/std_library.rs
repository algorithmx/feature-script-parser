// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Lint the whole std-library copy (located by tests/support/std_dir.rs: `$FS_STD_DIR` /
//! `$FS_STD_CORPUS`, a copy inside the repository, or one beside it). The library is real,
//! compiling Onshape code, so every diagnostic it gets is either a linter false positive or a
//! documented doc-vs-library disagreement. This test pins the remaining set (see
//! docs/GRAMMAR_AUDIT.md "Linting the Standard Library").

#[path = "../../../tests/support/std_dir.rs"]
mod std_dir;

use fs_lint::{lint_files, Config};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[test]
fn std_library_lints_nearly_clean() {
    let Some(dir) = std_dir::std_dir() else { return eprintln!("std copy not found; skipped") };
    let mut files: Vec<PathBuf> =
        std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "fs")).collect();
    files.sort();
    assert!(files.len() > 200);
    let report = lint_files(&files, &Config::default()).unwrap();
    assert_eq!(report.summary.recovered_files, 0, "std files must parse without hard errors");
    let mut errors: Vec<String> = report
        .diagnostics
        .iter()
        .filter(|d| d.severity == fs_syntax::Severity::Error)
        .map(|d| format!("{} {}:{}", d.rule, PathBuf::from(&d.file).file_name().unwrap().to_string_lossy(), d.line))
        .collect();
    errors.sort();
    assert!(errors.is_empty(), "errors on the std library: {errors:?}");
    let mut warnings: BTreeMap<&str, usize> = BTreeMap::new();
    for d in report.diagnostics.iter().filter(|d| d.severity == fs_syntax::Severity::Warning) {
        *warnings.entry(d.rule).or_default() += 1;
    }
    // Static argument/return type mismatches are warnings (Onshape 3132 reports
    // them only at runtime, onshape-cases 31 [D], 32). The three calls no declared
    // overload accepts are genuine library issues on rarely-taken paths
    // (matrixWithUnits.fs:164, sheetMetalFlange.fs:3536, topologyUtils.fs:190);
    // the rest are documented doc-vs-library disagreements (GRAMMAR_AUDIT.md).
    // The two dimension mismatches are a library issue too: `decalUtils.fs:234` and
    // `:236` add `2 * PI` (no unit) to `theta`, the angle `atan2` returns, and
    // `units.fs` declares `operator+` for `(ValueWithUnits, ValueWithUnits)` only.
    let expected: BTreeMap<&str, usize> = [
        ("call-argument-type", 3),
        ("return-type-mismatch", 2),
        ("definition-field-type", 1),
        ("missing-conditional-definition-field", 1),
        ("unit-dimension-mismatch", 2),
    ]
    .into_iter()
    .collect();
    assert_eq!(warnings, expected);
}
