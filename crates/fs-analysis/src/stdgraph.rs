//! Import graph of a local Standard Library copy (`--std <dir>`).
//!
//! Role: **symbol visibility only**. Given the `import` statements of a module,
//! which names does it actually see? Answered by following the std sources'
//! `export` declarations and `export import` re-exports
//! (https://cad.onshape.com/FsDoc/imports.html, top-level.html (section "Imports")).
//! Symbol existence/signatures for diagnostics still cite the documentation
//! ([`crate::stdlib::StdIndex`]); signatures read here are used only so that an
//! undocumented overload that really exists is not reported as an arity error.
//! Grammar is never derived from this source.

use crate::model::GKind;
use fs_syntax::ast::*;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Debug, Clone)]
pub struct SymInfo {
    pub name: String,
    pub kind: GKind,
    /// Defining module file, e.g. `geometry.fs`.
    pub module: String,
    pub params: Vec<Option<String>>,
    pub returns: Option<String>,
    pub members: Vec<String>,
    pub decl_ty: Option<String>,
}

#[derive(Debug, Default)]
struct ModInfo {
    exported: Vec<Arc<SymInfo>>,
    /// (target module file, re-exported?)
    imports: Vec<(String, bool)>,
}

pub type Exports = HashMap<String, Vec<Arc<SymInfo>>>;

#[derive(Debug)]
pub struct StdGraph {
    pub dir: PathBuf,
    modules: HashMap<String, ModInfo>,
    cache: Mutex<HashMap<String, Arc<Exports>>>,
}

/// `onshape/std/geometry.fs` -> `geometry.fs`
pub fn std_file(path: &str) -> Option<&str> {
    path.strip_prefix("onshape/std/")
}

fn sig(params: &[Param]) -> Vec<Option<String>> {
    params.iter().map(|p| p.ty.as_ref().map(|t| t.name.clone())).collect()
}

impl StdGraph {
    /// Load (once per directory per process) every `*.fs` file in `dir`.
    pub fn load(dir: &Path) -> Option<Arc<StdGraph>> {
        static GRAPHS: OnceLock<Mutex<HashMap<PathBuf, Option<Arc<StdGraph>>>>> = OnceLock::new();
        let key = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
        let mut map = GRAPHS.get_or_init(Default::default).lock().unwrap();
        if let Some(g) = map.get(&key) {
            return g.clone();
        }
        let g = Self::build(&key).map(Arc::new);
        map.insert(key, g.clone());
        g
    }

    fn build(dir: &Path) -> Option<StdGraph> {
        let mut modules = HashMap::new();
        for e in std::fs::read_dir(dir).ok()? {
            let p = e.ok()?.path();
            if p.extension().is_none_or(|x| x != "fs") {
                continue;
            }
            let file = p.file_name()?.to_string_lossy().to_string();
            let Ok(src) = std::fs::read_to_string(&p) else { continue };
            let parsed = fs_syntax::parse_module_recovering(&src);
            modules.insert(file.clone(), Self::mod_info(&file, &parsed.module));
        }
        if !modules.contains_key("geometry.fs") && !modules.contains_key("common.fs") {
            return None; // not a std-library directory
        }
        Some(StdGraph {
            dir: dir.to_path_buf(),
            modules,
            cache: Mutex::new(HashMap::new()),
        })
    }

    fn mod_info(file: &str, m: &Module) -> ModInfo {
        let mut info = ModInfo::default();
        for item in &m.items {
            let mk = |name: &str, kind, params, returns: Option<&TypeRef>, members, decl_ty: Option<&TypeRef>| {
                Arc::new(SymInfo {
                    name: name.to_string(),
                    kind,
                    module: file.to_string(),
                    params,
                    returns: returns.map(|t| t.name.clone()),
                    members,
                    decl_ty: decl_ty.map(|t| t.name.clone()),
                })
            };
            let sym = match &item.kind {
                ItemKind::Import(imp) => {
                    if imp.namespace.is_none() {
                        if let Some(f) = imp.path().and_then(std_file) {
                            info.imports.push((f.to_string(), item.export));
                        }
                    }
                    continue;
                }
                _ if !item.export => continue,
                ItemKind::Function(f) => mk(&f.name.name, GKind::Function, sig(&f.sig.params), f.sig.returns.as_ref(), vec![], None),
                ItemKind::Predicate(p) => mk(&p.name.name, GKind::Predicate, sig(&p.params), None, vec![], None),
                ItemKind::Operator(o) => mk(&format!("operator{}", o.op), GKind::Operator, sig(&o.sig.params), o.sig.returns.as_ref(), vec![], None),
                ItemKind::Type(t) => mk(&t.name.name, GKind::Type, vec![], None, vec![], None),
                ItemKind::Enum(e) => mk(&e.name.name, GKind::Enum, vec![], None, e.members.iter().map(|m| m.name.name.clone()).collect(), None),
                ItemKind::Const(v) => mk(&v.name.name, GKind::Const, vec![], None, vec![], v.ty.as_ref()),
                ItemKind::Var(v) => mk(&v.name.name, GKind::Var, vec![], None, vec![], v.ty.as_ref()),
            };
            info.exported.push(sym);
        }
        info
    }

    pub fn has_module(&self, file: &str) -> bool {
        self.modules.contains_key(file)
    }

    /// Everything a module importing `file` sees: its exports plus, transitively,
    /// the exports of modules it `export import`s.
    pub fn exports(&self, file: &str) -> Option<Arc<Exports>> {
        if let Some(e) = self.cache.lock().unwrap().get(file) {
            return Some(e.clone());
        }
        self.modules.get(file)?;
        let mut out: Exports = HashMap::new();
        let mut seen = HashSet::new();
        let mut stack = vec![file.to_string()];
        while let Some(f) = stack.pop() {
            if !seen.insert(f.clone()) {
                continue;
            }
            let Some(info) = self.modules.get(&f) else { continue };
            for s in &info.exported {
                out.entry(s.name.clone()).or_default().push(s.clone());
            }
            for (t, re) in &info.imports {
                if *re {
                    stack.push(t.clone());
                }
            }
        }
        let out = Arc::new(out);
        self.cache.lock().unwrap().insert(file.to_string(), out.clone());
        Some(out)
    }
}
