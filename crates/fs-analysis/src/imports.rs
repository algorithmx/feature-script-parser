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

#[derive(Debug, Default, Clone)]
pub struct ImportMap {
    entries: HashMap<String, PathBuf>,
}

impl ImportMap {
    pub fn load(path: &Path) -> Result<ImportMap, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let raw: HashMap<String, String> = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let base = path.parent().unwrap_or(Path::new("."));
        Ok(ImportMap { entries: raw.into_iter().map(|(k, v)| (k, base.join(v))).collect() })
    }

    pub fn from_entries(entries: HashMap<String, PathBuf>) -> ImportMap {
        ImportMap { entries }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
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
    pub fn locate(&self, path: &str) -> Option<PathBuf> {
        if let Some(m) = self.map {
            if let Some(p) = m.entries.get(path).or_else(|| m.entries.get(element_id(path))) {
                return p.is_file().then(|| p.clone());
            }
        }
        let dir = self.dir?;
        let p = dir.join(format!("{}.fs", element_id(path)));
        p.is_file().then_some(p)
    }

    /// Exports seen by a module importing `path`, if it resolves.
    pub fn exports(&self, path: &str) -> Option<Arc<Exports>> {
        let file = self.locate(path)?;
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
                    if let Some(target) = sub.locate(p) {
                        let target = target.canonicalize().unwrap_or(target);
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
