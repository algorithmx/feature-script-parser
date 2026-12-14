// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Guardians for what a `--no-std` run reads from the documentation index and
//! the recorded facts of the library's source: a redeclared imported Standard
//! Library symbol (`duplicate-imported-top-level`) is reported exactly as a
//! `--std` run (the library's source) reports it, and a module the library's
//! source has is not unknown. A symbol is visible when its module is imported,
//! or re-exported by a module that is, and so on: an umbrella imports what it
//! re-exports, not the whole library.

#[path = "../../../tests/support/std_dir.rs"]
mod std_dir;

use fs_lint::{lint_source, Config};
use std::collections::{BTreeMap, BTreeSet};

const INDEX: &str = include_str!("../../fs-analysis/data/std_index.json");

#[derive(serde::Deserialize)]
struct Index {
    modules: BTreeMap<String, Vec<Symbol>>,
    #[serde(default)]
    reexports: BTreeMap<String, Vec<String>>,
}

#[derive(serde::Deserialize)]
struct Symbol {
    name: String,
    kind: String,
}

fn header(imported: &str) -> String {
    format!("FeatureScript 3132;\nimport(path : \"onshape/std/{imported}\", version : \"3132.0\");\n")
}

fn redeclares(imported: &str, symbol: &str) -> String {
    format!("{}export const {symbol} = 1;\n", header(imported))
}

/// The lines a run reports `rule` on. `no_std`: from the documentation index
/// alone; else from the library's source.
fn reported_lines(src: &str, rule: &str, no_std: bool) -> BTreeSet<u32> {
    let cfg = Config { no_std, std_dir: if no_std { None } else { std_dir::std_dir() }, ..Config::default() };
    lint_source("probe.fs", src, &cfg).diagnostics.iter().filter(|d| d.rule == rule).map(|d| d.line).collect()
}

fn collides(src: &str, no_std: bool) -> bool {
    !reported_lines(src, "duplicate-imported-top-level", no_std).is_empty()
}

fn is_unknown_module(imported: &str) -> bool {
    !reported_lines(&header(imported), "unknown-std-module", true).is_empty()
}

fn is_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with(|c: char| c.is_ascii_digit()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// One documented symbol of every documented module, by module.
fn documented(index: &Index) -> BTreeMap<&str, &str> {
    index
        .modules
        .iter()
        .filter_map(|(module, symbols)| {
            let symbol = symbols.iter().find(|s| s.kind != "operator" && is_name(&s.name))?;
            Some((module.as_str(), symbol.name.as_str()))
        })
        .collect()
}

fn identifier_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Does `name` occur in `source` as a whole identifier?
fn declares(source: &str, name: &str) -> bool {
    source.match_indices(name).any(|(at, _)| {
        let before = source[..at].chars().next_back();
        let after = source.get(at..).and_then(|rest| rest.get(name.len()..)).and_then(|rest| rest.chars().next());
        !before.is_some_and(identifier_char) && !after.is_some_and(identifier_char)
    })
}

#[test]
fn an_umbrella_is_followed_through_what_it_reexports() {
    // `pattern.fs` re-exports `circularPattern.fs`, `curvePattern.fs` and `linearPattern.fs`.
    assert!(collides(&redeclares("pattern.fs", "curvePattern"), true), "`curvePattern` is visible through `pattern.fs`");
    // `feature.fs` re-exports the generated enums beside it.
    assert!(collides(&redeclares("feature.fs", "BoundingType"), true), "`BoundingType` is visible through `feature.fs`");
    // A re-export of a re-export: `common.fs` re-exports `feature.fs`, which re-exports `boundingtype.gen.fs`.
    assert!(collides(&redeclares("common.fs", "BoundingType"), true));
    // The module itself.
    assert!(collides(&redeclares("boolean.fs", "booleanBodies"), true));
}

#[test]
fn an_umbrella_does_not_import_what_it_does_not_reexport() {
    // `annotationdimensiondirection.gen.fs` is not re-exported by `common.fs`, nor `decalUtils.fs` by `geometry.fs`.
    assert!(!collides(&redeclares("common.fs", "AnnotationDimensionDirection"), true));
    assert!(!collides(&redeclares("geometry.fs", "DecalData"), true));
    // A plain `import` inside a module is not re-exported: `units.fs` uses `valueBounds.fs` and exports `millimeter`.
    assert!(!collides(&redeclares("units.fs", "LENGTH_BOUNDS"), true));
    assert!(collides(&redeclares("units.fs", "millimeter"), true));
}

#[test]
fn a_module_of_the_librarys_source_is_not_unknown() {
    // The documentation lists 217 modules; the library's source has more, and the index records them.
    assert!(!is_unknown_module("pattern.fs"), "`pattern.fs` is a module of the library");
    assert!(!is_unknown_module("smjointtype.gen.fs"));
    // A module that is nowhere.
    assert!(is_unknown_module("noSuchModule.fs"));
}

/// Every umbrella of the library imported alone, against one documented symbol
/// of every documented module the library's source has: the two modes report
/// the same collisions.
#[test]
fn the_index_mode_agrees_with_the_source_mode() {
    let Some(mirror) = std_dir::std_dir() else { return };
    let index: Index = serde_json::from_str(INDEX).unwrap();
    let source: String = std::fs::read_dir(&mirror)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "fs"))
        .map(|path| std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
        .collect::<Vec<_>>()
        .join("\n");
    // The documentation lists symbols the library's source does not have (49 when this was
    // written): there the index has only the documentation to go by.
    let symbols: Vec<(&str, &str)> = documented(&index).into_iter().filter(|(_, symbol)| declares(&source, symbol)).collect();
    assert!(symbols.len() > 200, "the documented modules shrank to {}", symbols.len());
    let mut imports: Vec<&str> = index.reexports.keys().map(String::as_str).collect();
    for leaf in ["units.fs", "decalUtils.fs", "valueBounds.fs", "query.fs", "sketch.fs", "primitives.fs"] {
        if !imports.contains(&leaf) {
            imports.push(leaf);
        }
    }

    let (mut compared, mut collisions) = (0usize, 0usize);
    let mut disagree = Vec::new();
    for imported in &imports {
        // One file redeclares every symbol; each collision is reported on its own line.
        // The header is two lines: the first declaration is on the third.
        let mut src = header(imported);
        let mut line = 3u32;
        let mut placed = Vec::new();
        for (module, symbol) in &symbols {
            placed.push((line, *module, *symbol));
            src.push_str(&format!("export const {symbol} = 1;\n"));
            line = line.saturating_add(1);
        }
        let (by_source, by_index) =
            (reported_lines(&src, "duplicate-imported-top-level", false), reported_lines(&src, "duplicate-imported-top-level", true));
        for (line, module, symbol) in placed {
            compared += 1;
            collisions += usize::from(by_source.contains(&line));
            if by_source.contains(&line) != by_index.contains(&line) {
                disagree.push(format!(
                    "{imported} redeclares `{symbol}` of {module}: the source says {}, the index {}",
                    by_source.contains(&line),
                    by_index.contains(&line)
                ));
            }
        }
    }
    assert!(compared > 19_000 && collisions > 300, "the matrix shrank to {compared} comparisons and {collisions} collisions");
    assert!(
        disagree.is_empty(),
        "{} of {compared} comparisons disagree (the first 12):\n{}",
        disagree.len(),
        disagree.iter().take(12).cloned().collect::<Vec<_>>().join("\n")
    );
}
