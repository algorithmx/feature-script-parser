//! Resolution of imports of other Feature Studios (non-std imports).
//!
//! imports.html: `import(path : "<element id>", version : "<microversion>")`
//! imports another tab of the same document; a path `"<did>/<wid>/<eid>"` (as
//! the Onshape editor writes it) imports a tab of another document. Offline,
//! such a path resolves only if the user says where the source is:
//! * `--import-map map.json`: `{ "<path or element id>": "file.fs", ... }`
//!   (relative file names are relative to the map file), or
//! * directory-based: a file named `<element id>.fs` next to the importing file.
//!
//! A resolved import contributes its exported symbols (and, transitively, those
//! of its `export import`s, std or local) exactly like a std module does.
//! Unresolved imports are reported once each (`unresolved-import`, info) and
//! relax the unknown-name checks of the file.

use crate::stdgraph::{std_file, sym_of, Exports, StdGraph};
use fs_syntax::ast::*;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Module label prefix of symbols exported by a resolved non-std import.
pub const IMPORT_LABEL: &str = "import:";

/// One entry of the import map: the file that stands for an element, and the
/// microversion that file holds (when the map says so).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MapEntry {
    pub file: PathBuf,
    /// The microversion the file holds. `None`: the map does not say, so the
    /// linter cannot tell whether the file is the one an import pins.
    pub microversion: Option<String>,
}

/// The key an entry for `path` at the microversion `version` has.
pub fn qualified(path: &str, version: &str) -> String {
    format!("{path}@{version}")
}

/// Where an import's target was found.
#[derive(Debug, Clone)]
pub struct Located {
    /// The file that stands for the element.
    pub file: PathBuf,
    /// The microversion that file holds, when the map says so.
    pub microversion: Option<String>,
    /// The entry is keyed by the microversion the import pins: it is the
    /// exact one the import asked for.
    pub exact: bool,
}

#[derive(Debug, Default, Clone)]
pub struct ImportMap {
    entries: HashMap<String, MapEntry>,
}

impl ImportMap {
    /// Load a map. A value is either the file that stands for the element:
    ///
    /// ```text
    /// { "<element id>": "studio.fs" }
    /// ```
    ///
    /// or an object with the file and the microversion it holds:
    ///
    /// ```text
    /// { "<element id>": { "file": "studio.fs", "microversion": "abc123" } }
    /// ```
    ///
    /// A key may carry the microversion it stands for (`"<element id>@abc123"`),
    /// which is how a map holds several versions of one element.
    pub fn load(path: &Path) -> Result<ImportMap, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let raw: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let object = raw.as_object().ok_or_else(|| format!("{}: the import map is not an object", path.display()))?;
        let base = path.parent().unwrap_or(Path::new("."));
        let mut entries = HashMap::new();
        for (key, value) in object {
            let entry = match value {
                serde_json::Value::String(file) => MapEntry { file: base.join(file), microversion: None },
                serde_json::Value::Object(fields) => {
                    let file = fields
                        .get("file")
                        .and_then(|v| v.as_str())
                        .ok_or_else(|| format!("{}: the entry `{key}` has no `file`", path.display()))?;
                    let microversion = fields.get("microversion").and_then(|v| v.as_str()).map(|s| s.to_string());
                    MapEntry { file: base.join(file), microversion }
                }
                _ => return Err(format!("{}: the entry `{key}` is neither a file name nor an object", path.display())),
            };
            entries.insert(key.clone(), entry);
        }
        Ok(ImportMap { entries })
    }

    pub fn from_entries(entries: HashMap<String, PathBuf>) -> ImportMap {
        ImportMap { entries: entries.into_iter().map(|(k, v)| (k, MapEntry { file: v, microversion: None })).collect() }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The entry for `key`, if the map holds one.
    pub fn entry(&self, key: &str) -> Option<&MapEntry> {
        self.entries.get(key)
    }
}

/// External document (`did/wid/eid`) or same-document element (`eid`).
pub fn is_external(path: &str) -> bool {
    path.contains('/')
}

fn element_id(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

#[derive(Clone, Copy)]
pub struct Resolver<'a> {
    pub map: Option<&'a ImportMap>,
    /// Directory of the importing file.
    pub dir: Option<&'a Path>,
    pub graph: Option<&'a StdGraph>,
    /// Per-run cache of [`Resolver::exports`] results. The `Resolver` (and
    /// the cache behind it) is constructed per `analyze` call, so the cache
    /// dies with the linted file: bounded, and a target edited between two
    /// runs is re-read. A process-wide static here kept one export closure
    /// per resolved import target forever and never noticed edits (M07).
    pub cache: &'a RefCell<HashMap<PathBuf, Arc<Exports>>>,
}

impl Resolver<'_> {
    /// Where the target of `path` is found.
    ///
    /// The microversion the import pins is looked up first: a map may hold
    /// several versions of one element, and the one the import asks for is
    /// the right one. The entry without a version is the fallback.
    pub fn locate(&self, path: &str, version: Option<&str>) -> Option<Located> {
        if let Some(m) = self.map {
            if let Some(v) = version {
                if let Some(e) = m.entry(&qualified(path, v)) {
                    if e.file.is_file() {
                        return Some(Located { file: e.file.clone(), microversion: Some(v.to_string()), exact: true });
                    }
                }
            }
            if let Some(e) = m.entry(path).or_else(|| m.entry(element_id(path))) {
                if e.file.is_file() {
                    return Some(Located { file: e.file.clone(), microversion: e.microversion.clone(), exact: false });
                }
            }
        }
        let dir = self.dir?;
        let p = dir.join(format!("{}.fs", element_id(path)));
        p.is_file().then_some(Located { file: p, microversion: None, exact: false })
    }

    /// Exports seen by a module importing `path`, if it resolves.
    pub fn exports(&self, path: &str, version: Option<&str>) -> Option<Arc<Exports>> {
        let file = self.locate(path, version)?.file;
        let key = file.canonicalize().unwrap_or(file.clone());
        if let Some(e) = self.cache.borrow().get(&key) {
            return Some(e.clone());
        }
        let mut seen = HashSet::new();
        let e = Arc::new(self.collect(&key, &mut seen));
        self.cache.borrow_mut().insert(key, e.clone());
        Some(e)
    }

    fn collect(&self, file: &Path, seen: &mut HashSet<PathBuf>) -> Exports {
        let mut out: Exports = HashMap::new();
        if !seen.insert(file.to_path_buf()) {
            return out;
        }
        let Ok(src) = std::fs::read_to_string(file) else { return out };
        let parsed = fs_syntax::parse_module_recovering(&src);
        let label = format!("{IMPORT_LABEL}{}", file.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default());
        let push = |out: &mut Exports, k: &str, v: &Arc<crate::stdgraph::SymInfo>| {
            let slot = out.entry(k.to_string()).or_default();
            if !slot.iter().any(|x| Arc::ptr_eq(x, v)) {
                slot.push(v.clone());
            }
        };
        for item in &parsed.module.items {
            if let ItemKind::Import(imp) = &item.kind {
                if !item.export || imp.namespace.is_some() {
                    continue;
                }
                let Some(p) = imp.path() else { continue };
                if let Some(f) = std_file(p) {
                    if let Some(e) = self.graph.and_then(|g| g.exports(f)) {
                        for (k, v) in e.iter() {
                            v.iter().for_each(|s| push(&mut out, k, s));
                        }
                    }
                } else {
                    let sub = Resolver { map: self.map, dir: file.parent(), graph: self.graph, cache: self.cache };
                    if let Some(target) = sub.locate(p, imp.version()) {
                        let target = target.file.canonicalize().unwrap_or(target.file);
                        for (k, v) in sub.collect(&target, seen) {
                            v.iter().for_each(|s| push(&mut out, &k, s));
                        }
                    }
                }
                continue;
            }
            if let Some(sym) = sym_of(&label, item) {
                let name = sym.name.clone();
                push(&mut out, &name, &sym);
            }
        }
        out
    }
}

/// Levenshtein distance with adjacent transpositions (optimal string alignment).
///
/// Three rolling rows instead of the full `(n+1) x (m+1)` matrix (the
/// transposition term reads row `i-2`): O(min(n, m)) memory, identical
/// distance values (M08).
pub fn edit_distance(a: &str, b: &str) -> usize {
    let mut a: Vec<char> = a.chars().collect();
    let mut b: Vec<char> = b.chars().collect();
    if b.len() > a.len() {
        std::mem::swap(&mut a, &mut b);
    }
    let (n, m) = (a.len(), b.len());
    if m == 0 {
        return n;
    }
    let width = m.saturating_add(1);
    let mut prev2 = vec![0usize; width];
    let mut prev: Vec<usize> = (0..=m).collect();
    let mut cur = vec![0usize; width];
    for i in 1..=n {
        if let Some(cell) = cur.first_mut() {
            *cell = i;
        }
        for j in 1..=m {
            let c = usize::from(a.get(i.saturating_sub(1)) != b.get(j.saturating_sub(1)));
            let above = prev.get(j).copied().unwrap_or(0);
            let left = cur.get(j.saturating_sub(1)).copied().unwrap_or(0);
            let diagonal = prev.get(j.saturating_sub(1)).copied().unwrap_or(0);
            let mut cell = above.saturating_add(1).min(left.saturating_add(1)).min(diagonal.saturating_add(c));
            if i > 1
                && j > 1
                && a.get(i.saturating_sub(1)) == b.get(j.saturating_sub(2))
                && a.get(i.saturating_sub(2)) == b.get(j.saturating_sub(1))
            {
                cell = cell.min(prev2.get(j.saturating_sub(2)).copied().unwrap_or(0).saturating_add(1));
            }
            if let Some(slot) = cur.get_mut(j) {
                *slot = cell;
            }
        }
        std::mem::swap(&mut prev2, &mut prev);
        std::mem::swap(&mut prev, &mut cur);
    }
    prev.get(m).copied().unwrap_or(n)
}

/// No near-miss hint is computed at all for names longer than this: the
/// distance matrix cost is quadratic in identifier length, and real
/// identifiers are far below 256 characters (M08).
const MAX_NEAR_MISS_LEN: usize = 256;

/// The closest candidate within the near-miss threshold (≤ 2 edits, ≤ 1 for
/// names of up to 6 characters), preferring the smallest distance, then the
/// first in iteration order of a sorted candidate list.
pub fn near_miss<'a, I: IntoIterator<Item = &'a str>>(name: &str, candidates: I) -> Option<&'a str> {
    // At most 2 edits; 1 for names of up to 6 characters (`opRoll` is not a
    // misspelling of `opHole`).
    let name_len = name.chars().count();
    if name_len > MAX_NEAR_MISS_LEN {
        return None;
    }
    let limit = if name_len <= 6 { 1 } else { 2 };
    let mut best: Option<(usize, &str)> = None;
    for c in candidates {
        if c.chars().count() > MAX_NEAR_MISS_LEN || c == name || c.len().abs_diff(name.len()) > limit || deliberate_variant(name, c) {
            continue;
        }
        let d = edit_distance(name, c);
        if d <= limit && best.is_none_or(|(bd, bc)| d < bd || (d == bd && c < bc)) {
            best = Some((d, c));
        }
    }
    best.map(|(_, c)| c)
}

/// Pairs that are usually deliberate names rather than typos: one is a prefix
/// or suffix of the other (`_debug`/`debug`, `offsetPlane`/`offsetPlanes`,
/// `indexOfQ`/`indexOf`), or they differ only in case and underscores
/// (`Reference_type`/`ReferenceType`). Corpus run v4: all such hits on the
/// models were wrapper or imported names.
fn deliberate_variant(a: &str, b: &str) -> bool {
    let norm = |s: &str| s.chars().filter(|c| *c != '_').flat_map(char::to_lowercase).collect::<String>();
    a.starts_with(b) || b.starts_with(a) || a.ends_with(b) || b.ends_with(a) || norm(a) == norm(b)
}

#[cfg(test)]
mod tests {
    #[test]
    fn distances() {
        assert_eq!(super::edit_distance("opExtrude", "opExrtude"), 1);
        assert_eq!(super::edit_distance("qUnion", "qUnoin"), 1);
        assert_eq!(super::edit_distance("abc", "abc"), 0);
        assert_eq!(super::near_miss("opExtrde", ["opExtrude", "opFillet"]), Some("opExtrude"));
        assert_eq!(super::near_miss("foo", ["bar"]), None);
        assert_eq!(super::near_miss("_debug", ["debug"]), None);
        assert_eq!(super::near_miss("offsetPlane", ["offsetPlanes"]), None);
        assert_eq!(super::near_miss("Reference_type", ["ReferenceType"]), None);
        assert_eq!(super::near_miss("opRoll", ["opHole"]), None);
        assert_eq!(super::near_miss("qUnoin", ["qUnion"]), Some("qUnion"));
    }
}
