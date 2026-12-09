// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

/// docs/RULES.md must contain the registry's current table.
#[test]
fn rules_md_is_up_to_date() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/RULES.md");
    let md = std::fs::read_to_string(&path).expect("docs/RULES.md");
    let table = fs_analysis::rules::markdown_table();
    assert!(md.contains(&table), "docs/RULES.md is stale; regenerate with `fscript rules --markdown`");
}
