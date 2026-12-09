// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Guardian for the M13 fix (`docs/MEMORY_AUDIT.md`): `Diagnostic`'s constant
//! fields (`rule`, `category`, `basis`, `doc`) are interned `&'static str`
//! borrows of the rule registry, not per-diagnostic heap copies.
//!
//! Fails on the pre-fix struct (six owned `String`s, 176 B); passes on the
//! fixed struct (two owned `String`s + four `&'static str`, 144 B), and pins
//! the JSON output so the schema stays byte-identical.

use fs_lint::{lint_source, Config, Diagnostic};

const SRC: &str = "FeatureScript 3132;\nexport function foo() { return missingName; }\n";

/// Size of the value behind a reference (here: the size of a field's type).
fn size_of_field<T>(_: &T) -> usize {
    std::mem::size_of::<T>()
}

#[test]
fn diagnostic_constant_fields_are_borrowed() {
    // Pre-fix: `rule` is an owned String (24 B). Post-fix: a &'static str (16 B).
    let diags = lint_source("probe.fs", SRC, &Config::default()).diagnostics;
    assert!(!diags.is_empty(), "fixture must produce at least one diagnostic");
    for d in &diags {
        assert_eq!(size_of_field(&d.rule), std::mem::size_of::<&'static str>(), "rule must be a &'static str borrow, not an owned String");
        assert_eq!(size_of_field(&d.category), std::mem::size_of::<&'static str>());
        assert_eq!(size_of_field(&d.basis), std::mem::size_of::<&'static str>());
        assert_eq!(size_of_field(&d.doc), std::mem::size_of::<&'static str>());
        assert_eq!(size_of_field(&d.file), std::mem::size_of::<String>());
        assert_eq!(size_of_field(&d.message), std::mem::size_of::<String>());
    }
}

#[test]
fn diagnostic_struct_shrunk() {
    // Pre-fix: six Strings (6 x 24 B) + six u32 (24 B) + Severity = 176 B.
    // Post-fix: two Strings (48 B) + four &'static str (4 x 16 B) + six u32 (24 B)
    // + Severity = 144 B, and the four constant fields cost no heap allocation.
    assert!(
        std::mem::size_of::<Diagnostic>() <= 144,
        "Diagnostic is {} B; the interned-field layout must keep it <= 144 B",
        std::mem::size_of::<Diagnostic>()
    );
}

/// The JSON a lint of [`SRC`] produced before the fix (captured 2026-12-08):
/// the interning must not change a byte of the output schema.
#[test]
fn lint_json_output_is_unchanged() {
    let result = lint_source("probe.fs", SRC, &Config::default());
    let diags = result.diagnostics;
    assert!(!result.recovered);
    assert_eq!(diags.len(), 1);
    let json = serde_json::to_string_pretty(&diags).unwrap();
    let expected = r#"[
  {
    "file": "probe.fs",
    "rule": "unknown-identifier",
    "severity": "warning",
    "message": "Variable missingName not found.",
    "line": 2,
    "column": 32,
    "end_line": 2,
    "end_column": 43,
    "byte_start": 51,
    "byte_end": 62,
    "category": "scope",
    "basis": "doc-derived",
    "doc": "https://cad.onshape.com/FsDoc/variables.html (Statement blocks); https://cad.onshape.com/FsDoc/imports.html"
  }
]"#;
    assert_eq!(json, expected);
    // The constant fields carry the registry's text, not a copy.
    let d = &diags[0];
    assert_eq!(d.rule, "unknown-identifier");
    assert_eq!(d.category, "scope");
    assert_eq!(d.basis, "doc-derived");
    assert!(d.doc.starts_with("https://cad.onshape.com/FsDoc/variables.html"));
}
