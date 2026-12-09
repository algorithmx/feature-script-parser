// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Memory-bounds guards for the lexer (docs/MEMORY_AUDIT.md, M05).
//!
//! One undocumented escape used to mean one diagnostic embedding the WHOLE
//! string literal, with no cap on the diagnostic count: a literal of L bytes
//! with K bad escapes cost K x L bytes. A 200 KB literal of `\q` pairs asked
//! for tens of gigabytes. The fix caps the lexer diagnostics (at the same
//! 500 as the parser) and, only above a generous literal-length threshold,
//! embeds a short excerpt instead of the whole token.

use fs_syntax::{codes, parse_module_recovering, Severity};

const H: &str = "FeatureScript 2960;\n";

/// One ~300-byte literal with 600 bad escapes. Pre-fix this produced 600
/// diagnostics of ~310 bytes each (about 186 KB — fast and small, but
/// unbounded in principle); post-fix at most 500 diagnostics, each embedding
/// only a short excerpt.
#[test]
fn bad_escape_storm_is_capped_and_excerpted() {
    // 300 bytes, over the excerpt threshold but far from any real message.
    let pad = "x".repeat(298);
    let mut lit = String::from("\\q");
    for _ in 0..599 {
        lit.push_str(&pad);
        lit.push_str("\\q");
    }
    let src = format!("{H}const S = \"{lit}\";\n");
    let out = parse_module_recovering(&src);
    let escapes: Vec<_> = out.diagnostics.iter().filter(|d| d.code == codes::UNDOCUMENTED_ESCAPE).collect();
    assert!(!escapes.is_empty());
    assert!(escapes.len() <= 500, "{} bad-escape diagnostics (cap is 500)", escapes.len());
    for d in &escapes {
        assert_eq!(d.severity, Severity::Error);
        assert!(d.message.len() <= 160, "message embeds more than an excerpt: {} bytes: {:?}", d.message.len(), d.message);
        assert!(d.message.starts_with("String '"), "{:?}", d.message);
        assert!(d.message.ends_with("' (\\u0022) is not a valid token"), "{:?}", d.message);
    }
}

/// A short literal keeps Onshape 3132's exact per-escape wording, with the
/// whole token embedded. Regression guard against over-fixing: this test
/// passed before the M05 fix too (the literal is under the excerpt
/// threshold), so it is not expected to fail with the fix reverted.
#[test]
fn small_literal_messages_are_byte_identical() {
    let out = parse_module_recovering(&format!("{H}const S = \"a\\q\\qb\";"));
    let escapes: Vec<_> = out.diagnostics.iter().filter(|d| d.code == codes::UNDOCUMENTED_ESCAPE).collect();
    assert_eq!(escapes.len(), 2, "{:#?}", out.diagnostics);
    for d in &escapes {
        assert_eq!(d.severity, Severity::Error);
        assert_eq!(d.message, "String '\"a\\q\\qb\"' (\\u0022) is not a valid token");
    }
    // Distinct spans: reported once per escape, at the escape.
    assert_ne!(escapes[0].span, escapes[1].span);
}
