//! The data files the analysis is built on are read with `include_str!` and
//! parsed at run time. A file that does not parse used to be replaced by an
//! empty one: the documentation index, the std name history or the Onshape
//! facts were then silently gone, and the linter reported names as unknown
//! without saying why. These tests fail instead.

#![cfg(test)]

use std::path::Path;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

#[test]
fn the_embedded_data_files_parse() {
    for name in ["std_index.json", "std_name_history.json", "onshape_facts.json"] {
        let path = data_dir().join(name);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let value: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(value.is_object() || value.is_array(), "{}: the data file is neither an object nor an array", path.display());
    }
}

#[test]
fn the_embedded_data_files_are_not_empty() {
    // An empty index would make every documented name unknown; an empty
    // history would make every name's presence unknown. Both are silent
    // failures, so the files are checked for content too.
    for name in ["std_index.json", "std_name_history.json", "onshape_facts.json"] {
        let path = data_dir().join(name);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(text.len() > 100, "{} is nearly empty ({} bytes)", path.display(), text.len());
    }
}

#[test]
fn the_loaded_data_is_the_embedded_data() {
    // The three loaders read the files above; a name the index holds must
    // resolve through it, and a name the history knows must be known to it.
    let std = fs_analysis::stdlib::StdIndex::get();
    assert!(std.typecheck_predicate("LengthBoundSpec").is_some(), "the documentation index has no typecheck predicate");
    assert!(
        fs_analysis::history::presence("SecondDirectionBoundingType", 1521) != fs_analysis::history::Presence::Unknown,
        "the name history knows nothing about the std"
    );
    assert!(
        fs_analysis::facts::OnshapeFacts::get().removed_std_version("BoundingType.SYMMETRIC").is_some(),
        "the Onshape facts know nothing"
    );
}
