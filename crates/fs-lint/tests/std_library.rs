//! Lint the whole std-library copy (`../onshape-std-library-mirror`, or
//! `$FS_STD_DIR` / `$FS_STD_CORPUS`). The library is real, compiling Onshape code,
//! so every diagnostic it gets is either a linter false positive or a documented
//! doc-vs-library disagreement. This test pins the remaining set (see
//! docs/GRAMMAR_AUDIT.md "Linting the Standard Library").

use fs_lint::{lint_files, Config};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn std_dir() -> Option<PathBuf> {
    let mut c: Vec<PathBuf> = ["FS_STD_DIR", "FS_STD_CORPUS"].iter().filter_map(|v| std::env::var_os(v).map(PathBuf::from)).collect();
    c.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../onshape-std-library-mirror"));
    c.into_iter().find(|d| d.join("geometry.fs").is_file())
}

#[test]
fn std_library_lints_nearly_clean() {
    let Some(dir) = std_dir() else { return eprintln!("std copy not found; skipped") };
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "fs"))
        .collect();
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
        *warnings.entry(d.rule.as_str()).or_default() += 1;
    }
    // Static argument/return type mismatches are warnings (Onshape 3132 reports
    // them only at runtime, onshape-cases 31 [D], 32). The three calls no declared
    // overload accepts are genuine library issues on rarely-taken paths
    // (matrixWithUnits.fs:164, sheetMetalFlange.fs:3536, topologyUtils.fs:190);
    // the rest are documented doc-vs-library disagreements (GRAMMAR_AUDIT.md).
    let expected: BTreeMap<&str, usize> = [
        ("call-argument-type", 3),
        ("return-type-mismatch", 2),
        ("definition-field-type", 1),
        ("missing-conditional-definition-field", 1),
        ("undeclared-definition-parameter", 1),
    ]
    .into_iter()
    .collect();
    assert_eq!(warnings, expected);
}
