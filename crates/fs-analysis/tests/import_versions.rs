// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! The microversion of an import: the linter must read the text the import
//! pins, and say so when it could not.
//!
//! An import of another tab carries a microversion (`import(path : "...",
//! version : "<microversion>")`). The import map may hold several versions of
//! one element, and says which microversion a file holds.

use fs_analysis::imports::ImportMap;
use fs_analysis::{analyze, Options};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const EID: &str = "aa11bb22cc33dd44ee55ff66";

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fsanalysis-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A map file with one entry per form the map accepts.
fn write_map(dir: &Path, entries: &str) -> PathBuf {
    let path = dir.join("import-map.json");
    std::fs::write(&path, entries).unwrap();
    path
}

fn analyze_with_map(main: &Path, map: &Path) -> Vec<fs_analysis::Finding> {
    let src = std::fs::read_to_string(main).unwrap();
    let module = fs_syntax::parse_module(&src).expect("parses");
    let map = ImportMap::load(map).expect("the map loads");
    analyze(&module, &Options { file: Some(main.to_path_buf()), import_map: Some(std::sync::Arc::new(map)), ..Options::default() })
}

/// The map says which microversion a file holds, and the import pins another:
/// the linter says so, because the text it read may not be the text the
/// importer meant.
#[test]
fn an_import_that_pins_another_microversion_says_so() {
    let dir = tmp("mv-mismatch");
    let main = dir.join("main.fs");
    std::fs::write(&main, format!("FeatureScript 2960;\nimport(path : \"{EID}\", version : \"pinnedversion\");\n")).unwrap();
    let map = write_map(&dir, &format!(r#"{{"{EID}": {{"file": "lib.fs", "microversion": "otherversion"}}}}"#));
    std::fs::write(dir.join("lib.fs"), "FeatureScript 2960;\nexport function f() { return 1; }\n").unwrap();

    let findings = analyze_with_map(&main, &map);
    let m = findings
        .iter()
        .find(|f| f.rule == "import-microversion-unverified")
        .unwrap_or_else(|| panic!("the mismatch must be reported: {findings:#?}"));
    assert!(m.message.contains("pinnedversion"), "{}", m.message);
    assert!(m.message.contains("otherversion"), "{}", m.message);
    std::fs::remove_dir_all(&dir).ok();
}

/// The map holds the microversion the import pins: nothing is reported.
#[test]
fn an_import_that_pins_the_microversion_the_map_holds_is_silent() {
    let dir = tmp("mv-match");
    let main = dir.join("main.fs");
    std::fs::write(&main, format!("FeatureScript 2960;\nimport(path : \"{EID}\", version : \"pinnedversion\");\n")).unwrap();
    let map = write_map(&dir, &format!(r#"{{"{EID}": {{"file": "lib.fs", "microversion": "pinnedversion"}}}}"#));
    std::fs::write(dir.join("lib.fs"), "FeatureScript 2960;\nexport function f() { return 1; }\n").unwrap();

    let findings = analyze_with_map(&main, &map);
    assert!(!findings.iter().any(|f| f.rule == "import-microversion-unverified"), "the versions agree: {findings:#?}");
    std::fs::remove_dir_all(&dir).ok();
}

/// A key that carries the microversion is the one the import asks for: the
/// linter reads that file, and the entry without a version is the fallback.
#[test]
fn the_version_qualified_key_is_the_one_the_import_pins() {
    let dir = tmp("mv-qualified");
    let main = dir.join("main.fs");
    std::fs::write(&main, format!("FeatureScript 2960;\nimport(path : \"{EID}\", version : \"wanted\");\n")).unwrap();
    // Two versions of the same element: the one the import pins exports the
    // name the file uses, the other does not.
    std::fs::write(dir.join("old.fs"), "FeatureScript 2960;\nexport function oldThing() { return 1; }\n").unwrap();
    std::fs::write(dir.join("new.fs"), "FeatureScript 2960;\nexport function newThing() { return 1; }\n").unwrap();
    let map = write_map(&dir, &format!(r#"{{"{EID}": "old.fs", "{EID}@wanted": "new.fs"}}"#));
    std::fs::write(
        dir.join("main.fs"),
        format!("FeatureScript 2960;\nimport(path : \"{EID}\", version : \"wanted\");\nexport function f() {{ return newThing(); }}\n"),
    )
    .unwrap();

    let findings = analyze_with_map(&main, &map);
    assert!(
        !findings.iter().any(|f| f.rule == "unknown-identifier" && f.message.contains("newThing")),
        "the pinned version is read: {findings:#?}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

/// A map that says nothing about the microversion cannot tell: the import is
/// resolved, and nothing is reported about the version.
#[test]
fn a_map_without_a_microversion_reports_nothing_about_it() {
    let dir = tmp("mv-unknown");
    let main = dir.join("main.fs");
    std::fs::write(&main, format!("FeatureScript 2960;\nimport(path : \"{EID}\", version : \"pinnedversion\");\n")).unwrap();
    let map = write_map(&dir, &format!(r#"{{"{EID}": "lib.fs"}}"#));
    std::fs::write(dir.join("lib.fs"), "FeatureScript 2960;\nexport function f() { return 1; }\n").unwrap();

    let findings = analyze_with_map(&main, &map);
    assert!(
        !findings.iter().any(|f| f.rule == "import-microversion-unverified"),
        "the map does not say: nothing is reported: {findings:#?}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

/// The map's two forms are read: a file name and an object.
#[test]
fn the_map_reads_both_forms() {
    let dir = tmp("mv-forms");
    let map = write_map(&dir, r#"{"a": "one.fs", "b": {"file": "two.fs", "microversion": "v2"}}"#);
    let map = ImportMap::load(&map).expect("the map loads");
    assert_eq!(map.len(), 2);
    assert_eq!(map.entry("a").map(|e| e.file.clone()), Some(dir.join("one.fs")));
    assert_eq!(map.entry("a").and_then(|e| e.microversion.clone()), None);
    assert_eq!(map.entry("b").map(|e| e.file.clone()), Some(dir.join("two.fs")));
    assert_eq!(map.entry("b").and_then(|e| e.microversion.clone()), Some("v2".to_string()));
    std::fs::remove_dir_all(&dir).ok();
}

/// An entry that is neither a file name nor an object is an error, not a
/// silently ignored entry.
#[test]
fn a_malformed_map_entry_is_an_error() {
    let dir = tmp("mv-bad");
    let map = write_map(&dir, r#"{"a": 42}"#);
    assert!(ImportMap::load(&map).is_err(), "the entry is neither a file name nor an object");
    let map = write_map(&dir, r#"{"a": {"microversion": "v"}}"#);
    assert!(ImportMap::load(&map).is_err(), "the entry has no file");
    std::fs::remove_dir_all(&dir).ok();
}

/// The map of plain file names still works: the entries are read the way they
/// were before the microversion was added.
#[test]
fn a_map_of_file_names_still_resolves() {
    let dir = tmp("mv-plain");
    let main = dir.join("main.fs");
    std::fs::write(
        &main,
        format!("FeatureScript 2960;\nimport(path : \"{EID}\", version : \"v\");\nexport function f() {{ return helper(); }}\n"),
    )
    .unwrap();
    std::fs::write(dir.join("lib.fs"), "FeatureScript 2960;\nexport function helper() { return 1; }\n").unwrap();
    let map = write_map(&dir, &format!(r#"{{"{EID}": "lib.fs"}}"#));

    let findings = analyze_with_map(&main, &map);
    assert!(
        !findings.iter().any(|f| f.rule == "unknown-identifier" && f.message.contains("helper")),
        "the imported name resolves: {findings:#?}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

/// The map of plain file names is what `from_entries` builds.
#[test]
fn the_plain_entries_are_still_built() {
    let mut entries = HashMap::new();
    entries.insert("a".to_string(), PathBuf::from("one.fs"));
    let map = ImportMap::from_entries(entries);
    assert_eq!(map.len(), 1);
    assert_eq!(map.entry("a").and_then(|e| e.microversion.clone()), None);
}
