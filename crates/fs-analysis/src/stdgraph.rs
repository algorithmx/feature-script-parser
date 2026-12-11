//! Import graph of a local Standard Library copy (`--std <dir>`).
//!
//! Role: **symbol visibility only**. Given the `import` statements of a module,
//! which names does it actually see? Answered by following the std sources'
//! `export` declarations and `export import` re-exports
//! (<https://cad.onshape.com/FsDoc/imports.html>, top-level.html (section "Imports")).
//! Symbol existence/signatures for diagnostics still cite the documentation
//! ([`crate::stdlib::StdIndex`]); signatures read here are used only so that an
//! undocumented overload that really exists is not reported as an arity error.
//! Grammar is never derived from this source.
//!
//! **Std-source facts** (basis `std-source`, never grammar): the library's own
//! version (highest `FeatureScript N;` header or `FeatureScriptVersionNumber`
//! member), signatures of undocumented exported functions, and per-function
//! definition-map field lists ([`FieldFacts`]). Diagnostics that rely on them say
//! "std-source" and name the module; documented facts still cite library.html.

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

/// Definition-map fields of one std function, from its source: the `@field`
/// lines of its doc comment, `param.field` reads in its precondition and body,
/// and the literal keys std code itself passes to it (e.g. `skConstraint`'s
/// `localFirst` / `localSecond`, sketch.fs).
#[derive(Debug, Default, Clone)]
pub struct FieldFacts {
    pub module: String,
    pub known: HashSet<String>,
    /// Fields the precondition requires unconditionally (`value.f is T;` or a
    /// predicate call on `value.f` as a top-level precondition statement), and
    /// not marked `@optional` / `@requiredif` in the doc comment.
    pub required: HashSet<String>,
    /// `@optional` / `@requiredif` fields of the doc comment.
    pub optional: HashSet<String>,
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
    /// FeatureScript version of the copy: the highest numeric module header, or
    /// (for copies whose headers are the `✨` placeholder) the highest
    /// `FeatureScriptVersionNumber.V<N>_...` member.
    pub version: Option<u64>,
    modules: HashMap<String, ModInfo>,
    fields: HashMap<String, FieldFacts>,
    cache: Mutex<HashMap<String, Arc<Exports>>>,
}

/// `onshape/std/geometry.fs` -> `geometry.fs`
pub fn std_file(path: &str) -> Option<&str> {
    path.strip_prefix("onshape/std/")
}

fn sig(params: &[Param]) -> Vec<Option<String>> {
    params.iter().map(|p| p.ty.as_ref().map(|t| t.name.clone())).collect()
}

/// The exported symbol an item declares (`None` for imports and non-exported items).
pub(crate) fn sym_of(file: &str, item: &Item) -> Option<Arc<SymInfo>> {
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
    if !item.export {
        return None;
    }
    Some(match &item.kind {
        ItemKind::Import(_) => return None,
        ItemKind::Function(f) => mk(&f.name.name, GKind::Function, sig(&f.sig.params), f.sig.returns.as_ref(), vec![], None),
        ItemKind::Predicate(p) => mk(&p.name.name, GKind::Predicate, sig(&p.params), None, vec![], None),
        ItemKind::Operator(o) => {
            mk(&format!("operator{}", o.op), GKind::Operator, sig(&o.sig.params), o.sig.returns.as_ref(), vec![], None)
        }
        ItemKind::Type(t) => mk(&t.name.name, GKind::Type, vec![], None, vec![], None),
        ItemKind::Enum(e) => mk(&e.name.name, GKind::Enum, vec![], None, e.members.iter().map(|m| m.name.name.clone()).collect(), None),
        ItemKind::Const(v) => mk(&v.name.name, GKind::Const, vec![], None, vec![], v.ty.as_ref()),
        ItemKind::Var(v) => mk(&v.name.name, GKind::Var, vec![], None, vec![], v.ty.as_ref()),
    })
}

impl StdGraph {
    /// Load (once per directory per process) every `*.fs` file in `dir`.
    pub fn load(dir: &Path) -> Option<Arc<StdGraph>> {
        static GRAPHS: OnceLock<Mutex<HashMap<PathBuf, Option<Arc<StdGraph>>>>> = OnceLock::new();
        let key = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
        let mut map = GRAPHS.get_or_init(Default::default).lock().ok()?;
        if let Some(g) = map.get(&key) {
            return g.clone();
        }
        let g = Self::build(&key).map(Arc::new);
        map.insert(key, g.clone());
        g
    }

    fn build(dir: &Path) -> Option<StdGraph> {
        let mut modules = HashMap::new();
        let mut fields: HashMap<String, FieldFacts> = HashMap::new();
        let mut callers: Vec<(String, HashSet<String>)> = Vec::new();
        let mut version: Option<u64> = None;
        let mut fsvn: Option<u64> = None;
        for e in std::fs::read_dir(dir).ok()? {
            let p = e.ok()?.path();
            if p.extension().is_none_or(|x| x != "fs") {
                continue;
            }
            let file = p.file_name()?.to_string_lossy().to_string();
            let Ok(src) = std::fs::read_to_string(&p) else { continue };
            let parsed = fs_syntax::parse_module_recovering(&src);
            if let Some(Version::Number(n)) = parsed.module.header.as_ref().map(|h| &h.version) {
                version = version.max(Some(*n));
            }
            facts::collect(&file, &parsed.module, &mut fields, &mut callers, &mut fsvn);
            modules.insert(file.clone(), Self::mod_info(&file, &parsed.module));
        }
        for (f, keys) in callers {
            if let Some(ff) = fields.get_mut(&f) {
                ff.known.extend(keys);
            }
        }
        if !modules.contains_key("geometry.fs") && !modules.contains_key("common.fs") {
            return None; // not a std-library directory
        }
        Some(StdGraph { dir: dir.to_path_buf(), version: version.or(fsvn), modules, fields, cache: Mutex::new(HashMap::new()) })
    }

    fn mod_info(file: &str, m: &Module) -> ModInfo {
        let mut info = ModInfo::default();
        for item in &m.items {
            if let ItemKind::Import(imp) = &item.kind {
                if imp.namespace.is_none() {
                    if let Some(f) = imp.path().and_then(std_file) {
                        info.imports.push((f.to_string(), item.export));
                    }
                }
                continue;
            }
            if let Some(sym) = sym_of(file, item) {
                info.exported.push(sym);
            }
        }
        info
    }

    /// Std-source definition-map field facts of the exported function `name`.
    pub fn field_facts(&self, name: &str) -> Option<&FieldFacts> {
        self.fields.get(name)
    }

    pub fn has_module(&self, file: &str) -> bool {
        self.modules.contains_key(file)
    }

    /// Everything a module importing `file` sees: its exports plus, transitively,
    /// the exports of modules it `export import`s.
    pub fn exports(&self, file: &str) -> Option<Arc<Exports>> {
        if let Some(e) = self.cache.lock().ok().and_then(|cache| cache.get(file).cloned()) {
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
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(file.to_string(), out.clone());
        }
        Some(out)
    }
}

mod facts {
    use super::FieldFacts;
    use fs_syntax::ast::*;
    use fs_syntax::visit::{walk_expr, Visitor};
    use std::collections::{HashMap, HashSet};

    fn key(e: &Expr) -> Option<String> {
        match &e.kind {
            ExprKind::Str(s) => Some(s.clone()),
            ExprKind::Ident(n) => Some(n.clone()),
            _ => None,
        }
    }

    /// `@field name {T} : ... @optional` lines of a doc comment.
    fn doc_fields(doc: &str) -> Vec<(String, bool)> {
        let mut out = Vec::new();
        for line in doc.lines() {
            if let Some(i) = line.find("@field ") {
                let rest = line.get(i.saturating_add(7)..).unwrap_or("");
                let name: String = rest.trim_start().chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                if !name.is_empty() {
                    let opt = rest.contains("@optional") || rest.contains("@requiredif");
                    out.push((name, opt));
                }
            }
        }
        out
    }

    struct Reads<'a> {
        params: &'a [String],
        out: HashSet<String>,
    }
    impl Visitor<'_> for Reads<'_> {
        fn visit_expr(&mut self, e: &Expr) {
            if let ExprKind::Member { object, name, .. } = &e.kind {
                if matches!(&object.kind, ExprKind::Ident(o) if self.params.contains(o)) {
                    self.out.insert(name.name.clone());
                }
            }
            walk_expr(self, e);
        }
    }

    struct Calls<'a> {
        out: &'a mut Vec<(String, HashSet<String>)>,
    }
    impl Visitor<'_> for Calls<'_> {
        fn visit_expr(&mut self, e: &Expr) {
            let call = match &e.kind {
                ExprKind::Call { callee, args } => Some((callee, args)),
                ExprKind::Pipe { call, .. } => match &call.kind {
                    ExprKind::Call { callee, args } => Some((callee, args)),
                    _ => None,
                },
                _ => None,
            };
            if let Some((callee, args)) = call {
                if let ExprKind::Ident(f) = &callee.kind {
                    let mut keys = HashSet::new();
                    for a in args {
                        if let ExprKind::Map(entries) = &a.kind {
                            keys.extend(entries.iter().filter_map(|en| key(&en.key)));
                        }
                    }
                    if !keys.is_empty() {
                        self.out.push((f.clone(), keys));
                    }
                }
            }
            walk_expr(self, e);
        }
    }

    /// `p.f` the precondition requires: top-level statements `p.f is T;` or
    /// `pred(p.f, ...);` (not inside `if`, not combined with `||`).
    fn required(pre: &Block, params: &[String]) -> HashSet<String> {
        let mut out = HashSet::new();
        let field_of = |e: &Expr| -> Option<String> {
            match &e.kind {
                ExprKind::Member { object, name, .. } if matches!(&object.kind, ExprKind::Ident(o) if params.contains(o)) => {
                    Some(name.name.clone())
                }
                _ => None,
            }
        };
        for st in &pre.stmts {
            let StmtKind::Expr(e) = &st.kind else { continue };
            match &e.kind {
                ExprKind::Is { expr, .. } => out.extend(field_of(expr)),
                ExprKind::Call { args, .. } => out.extend(args.first().and_then(field_of)),
                _ => {}
            }
        }
        out
    }

    fn collect_function(
        file: &str,
        name: &str,
        exported: bool,
        sig: &FunctionSig,
        doc: Option<&String>,
        fields: &mut HashMap<String, FieldFacts>,
        callers: &mut Vec<(String, HashSet<String>)>,
    ) {
        let mut c = Calls { out: callers };
        c.visit_block(&sig.body);
        if let Some(p) = &sig.precondition {
            c.visit_block(p);
        }
        if !exported {
            return;
        }
        let params: Vec<String> =
            sig.params.iter().filter(|p| p.ty.as_ref().is_none_or(|t| t.name == "map")).map(|p| p.name.name.clone()).collect();
        if params.is_empty() {
            return;
        }
        let ff = fields.entry(name.to_string()).or_insert_with(|| FieldFacts { module: file.to_string(), ..Default::default() });
        let mut r = Reads { params: &params, out: HashSet::new() };
        r.visit_block(&sig.body);
        if let Some(p) = &sig.precondition {
            r.visit_block(p);
            ff.required.extend(required(p, &params));
        }
        ff.known.extend(r.out);
        if let Some(doc) = doc {
            for (n, opt) in doc_fields(doc) {
                if opt {
                    ff.optional.insert(n.clone());
                }
                ff.known.insert(n);
            }
        }
        let opt = ff.optional.clone();
        ff.required.retain(|f| !opt.contains(f));
    }

    pub fn collect(
        file: &str,
        m: &Module,
        fields: &mut HashMap<String, FieldFacts>,
        callers: &mut Vec<(String, HashSet<String>)>,
        fsvn: &mut Option<u64>,
    ) {
        for item in &m.items {
            match &item.kind {
                ItemKind::Function(f) => collect_function(file, &f.name.name, item.export, &f.sig, item.doc.as_ref(), fields, callers),
                ItemKind::Enum(e) if e.name.name == "FeatureScriptVersionNumber" => {
                    for mem in &e.members {
                        let n: String = mem.name.name.trim_start_matches('V').chars().take_while(|c| c.is_ascii_digit()).collect();
                        if let Ok(v) = n.parse::<u64>() {
                            *fsvn = (*fsvn).max(Some(v));
                        }
                    }
                }
                ItemKind::Const(v) | ItemKind::Var(v) => {
                    if let Some(init) = &v.init {
                        match &init.kind {
                            ExprKind::Function(sig) => {
                                collect_function(file, &v.name.name, item.export, sig, item.doc.as_ref(), fields, callers)
                            }
                            _ => Calls { out: callers }.visit_expr(init),
                        }
                    }
                }
                _ => {}
            }
        }
    }
}
