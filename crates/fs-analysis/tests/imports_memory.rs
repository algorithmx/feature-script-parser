// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Memory guardians for the import resolver export cache (M07) and the
//! near-miss edit distance (M08).

use fs_analysis::imports::{edit_distance, near_miss, Resolver};
use fs_analysis::{analyze, Options};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fsanalysis-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn analyze_file(path: &std::path::Path) -> Vec<fs_analysis::Finding> {
    let src = std::fs::read_to_string(path).unwrap();
    let module = fs_syntax::parse_module(&src).expect("parses");
    analyze(&module, &Options { file: Some(path.to_path_buf()), ..Options::default() })
}

/// M07: a second `analyze` of a file whose resolved import target was edited
/// in between must see the target's new exports. Pre-fix the export cache was
/// a process-wide static keyed by canonical path, so the second run was
/// served the stale closure and reported nothing for the removed export
/// (this assertion failed there).
#[test]
fn analyze_rereads_an_import_target_edited_between_runs() {
    let dir = tmp("m07-stale");
    let main = dir.join("main.fs");
    let eid = "m07stalenesstarget00000001";
    let lib = dir.join(format!("{eid}.fs"));
    std::fs::write(
        &main,
        format!("FeatureScript 2960;\nimport(path : \"{eid}\", version : \"aaaaaaaaaaaaaaaa\");\nexport function f() {{ return helperThing(1); }}\n"),
    )
    .unwrap();
    std::fs::write(&lib, "FeatureScript 2960;\nexport function helperThing(x) { return x; }\n").unwrap();
    let first = analyze_file(&main);
    assert!(!first.iter().any(|f| f.rule == "unknown-identifier"), "imported name resolves: {first:#?}");
    // The target no longer exports `helperThing`.
    std::fs::write(&lib, "FeatureScript 2960;\nexport function otherThing(x) { return x; }\n").unwrap();
    let second = analyze_file(&main);
    assert!(
        second.iter().any(|f| f.rule == "unknown-identifier" && f.message.contains("helperThing")),
        "the removed export must be unknown on the second run: {second:#?}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

/// M07: the cache is per `Resolver` (hence per `analyze` call, which builds a
/// fresh one per file): one resolver caches within itself, a fresh resolver
/// re-reads a target that changed.
#[test]
fn resolver_export_cache_is_per_instance() {
    let dir = tmp("m07-resolver");
    let eid = "m07resolvertarget000000001";
    let lib = dir.join(format!("{eid}.fs"));
    std::fs::write(&lib, "FeatureScript 2960;\nexport function helperThing(x) { return x; }\n").unwrap();
    let cache = RefCell::new(HashMap::new());
    let r1 = Resolver { map: None, dir: Some(&dir), graph: None, cache: &cache };
    let e1 = r1.exports(eid, None).expect("resolves from the directory");
    assert!(e1.contains_key("helperThing"));
    // The same resolver is served from its cache (the identical Arc).
    let e1b = r1.exports(eid, None).unwrap();
    assert!(std::sync::Arc::ptr_eq(&e1, &e1b), "cached within one resolver");
    // A fresh resolver — what the next `analyze` constructs — sees the edit.
    std::fs::write(&lib, "FeatureScript 2960;\nexport function otherThing(x) { return x; }\n").unwrap();
    let cache2 = RefCell::new(HashMap::new());
    let r2 = Resolver { map: None, dir: Some(&dir), graph: None, cache: &cache2 };
    let e2 = r2.exports(eid, None).unwrap();
    assert!(!e2.contains_key("helperThing"), "stale export must not survive a fresh resolver");
    assert!(e2.contains_key("otherThing"));
    std::fs::remove_dir_all(&dir).ok();
}

/// M08: no near-miss hint is computed for names above the length cutoff.
/// Pre-fix the full-matrix distance found the one-character difference in
/// 300-character names and the unknown-identifier message carried
/// "Did you mean ...?" (this assertion failed there).
#[test]
fn no_near_miss_hint_for_long_identifiers() {
    let dir = tmp("m08-long");
    let main = dir.join("main.fs");
    let declared = format!("{}a", "x".repeat(299));
    let referenced = format!("{}b", "x".repeat(299));
    std::fs::write(&main, format!("FeatureScript 2960;\nexport const {declared} = 1;\nexport function f() {{ return {referenced}; }}\n"))
        .unwrap();
    let findings = analyze_file(&main);
    let u = findings
        .iter()
        .find(|f| f.rule == "unknown-identifier" && f.message.contains(&referenced))
        .unwrap_or_else(|| panic!("unknown-identifier for the long name: {findings:#?}"));
    assert!(u.message.contains("not found"), "{}", u.message);
    assert!(!u.message.contains("Did you mean"), "no near-miss hint above the cutoff: {}", u.message);
    std::fs::remove_dir_all(&dir).ok();
}

/// M08 (unit level): `near_miss` returns `None` above 256 characters for both
/// a long name and a long candidate, and still finds a one-edit difference at
/// exactly 256. Pre-fix the 257-character cases returned `Some` (failed here).
#[test]
fn near_miss_cut_off_beyond_256_chars() {
    let declared = "x".repeat(300);
    let mut referenced = "x".repeat(299);
    referenced.push('y');
    assert_eq!(near_miss(&referenced, [declared.as_str()]), None, "long name: no hint");
    assert_eq!(near_miss("shortName", [declared.as_str()]), None, "long candidate: no hint");
    // Exactly at the cutoff the hint is still computed.
    let at = "x".repeat(256);
    let mut near = "x".repeat(255);
    near.push('y');
    assert_eq!(near_miss(&near, [at.as_str()]), Some(at.as_str()), "256 characters: hint as before");
    let over = "x".repeat(257);
    let mut near_over = "x".repeat(256);
    near_over.push('y');
    assert_eq!(near_miss(&near_over, [over.as_str()]), None, "257 characters: cut off");
}

/// M08: the rolling-row `edit_distance` returns exactly the values of the old
/// full-matrix implementation, including the transposition term, and needs no
/// (n+1) x (m+1) matrix: a 300 x 300 pair costs three 301-element rows.
#[test]
fn edit_distance_matches_the_full_matrix_reference() {
    // The pre-fix implementation, kept here as the reference.
    fn matrix(a: &str, b: &str) -> usize {
        let a: Vec<char> = a.chars().collect();
        let b: Vec<char> = b.chars().collect();
        let (n, m) = (a.len(), b.len());
        let mut d = vec![vec![0usize; m + 1]; n + 1];
        for (i, row) in d.iter_mut().enumerate() {
            row[0] = i;
        }
        for (j, cell) in d[0].iter_mut().enumerate().take(m + 1) {
            *cell = j;
        }
        for i in 1..=n {
            for j in 1..=m {
                let c = usize::from(a[i - 1] != b[j - 1]);
                d[i][j] = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + c);
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
                }
            }
        }
        d[n][m]
    }
    let long: String = "ab".repeat(150);
    let mut long_changed = "ab".repeat(149);
    long_changed.push_str("ax");
    let mut transposed = "ab".repeat(149);
    transposed.push_str("ba");
    let samples = [
        "",
        "a",
        "b",
        "ab",
        "ba",
        "abc",
        "acb",
        "aaa",
        "abab",
        "baba",
        "opExtrude",
        "opExrtude",
        "qUnion",
        "qUnoin",
        "Reference_type",
        "a_very_much_longer_identifier_name",
        "x",
    ];
    for x in samples {
        for y in samples {
            assert_eq!(edit_distance(x, y), matrix(x, y), "{x:?} vs {y:?}");
            assert_eq!(edit_distance(y, x), matrix(x, y), "{y:?} vs {x:?} (swapped)");
        }
    }
    // One-edit and transposition cases on 300-character names.
    assert_eq!(edit_distance(&long, &long_changed), 1);
    assert_eq!(edit_distance(&long, &transposed), 1);
    assert_eq!(edit_distance(&long, &long), 0);
    assert_eq!(edit_distance(&long, &long_changed), matrix(&long, &long_changed));
    assert_eq!(edit_distance(&long, &transposed), matrix(&long, &transposed));
}

/// Regression guard, unchanged by the M08 fix (passes with and without it):
/// short misspellings get exactly the hints they always did.
#[test]
fn short_name_near_miss_hints_unchanged() {
    assert_eq!(near_miss("opExtrde", ["opExtrude", "opFillet"]), Some("opExtrude"));
    assert_eq!(near_miss("qUnoin", ["qUnion"]), Some("qUnion"));
    assert_eq!(near_miss("opRoll", ["opHole"]), None);
    assert_eq!(near_miss("_debug", ["debug"]), None);
}
