//! Module-level symbol model: top-level declarations and imports, plus the
//! structural rules that only need that model.

use crate::stdgraph::{std_file, Exports, StdGraph, SymInfo};
use crate::stdlib::{is_standard_type, StdIndex, StdSymbol};
use crate::Finding;
use fs_syntax::ast::*;
use fs_syntax::Span;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GKind {
    Function,
    Predicate,
    Operator,
    Const,
    Var,
    Enum,
    Type,
}

/// What the Standard Library exports under a name, as far as it matters to a
/// declaration of the module that has the same one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Imported {
    /// A value: a constant (a feature definition, or a function held in one),
    /// an enum or a type.
    Value,
    /// Declared functions only: a function of the module may overload them.
    Functions,
    /// Declared predicates only: a predicate of the module may overload them.
    Predicates,
    /// A function and a predicate.
    Callables,
}

#[derive(Clone, Debug)]
pub struct Global<'a> {
    pub kind: GKind,
    pub span: Span,
    pub exported: bool,
    /// Parameter type constraints (subroutines).
    pub params: Vec<Option<String>>,
    pub members: Vec<String>,
    pub decl_ty: Option<String>,
    pub init: Option<&'a Expr>,
    pub item: &'a Item,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NsKind {
    Std,
    Opaque,
    /// The namespace of an import of an element that is no Feature Studio (an uploaded
    /// image, CSV, JSON or TEXT tab): it provides the constant `BLOB_DATA` only. Onshape is
    /// silent on these (the corpus has 42 such element ids), so they are neither reported
    /// nor do they relax the file's unknown-name checks.
    Element,
    /// The namespace of a namespaced import of another Feature Studio that resolves
    /// (through `--import-map`, or `<element id>.fs` beside the file): its exported
    /// names are known, so a member it does not export is reportable (check 46c:
    /// "Variable T46::scratchHidden not found.").
    Local,
}

#[derive(Debug, Default)]
pub struct ModuleModel<'a> {
    pub globals: HashMap<String, Vec<Global<'a>>>,
    /// Some un-namespaced `onshape/std/...` import exists.
    pub std_visible: bool,
    /// Some un-namespaced import of a non-std tab exists: its exports are
    /// unknown, so unknown-identifier checks are suppressed.
    pub opaque_imports: bool,
    pub namespaces: HashMap<String, NsKind>,
    /// With a std-library copy: exactly the std names this module imports
    /// (exports of each imported module, following `export import`).
    pub std_scope: Option<Exports>,
    /// Some std import could not be resolved in the copy (or there is no copy):
    /// fall back to "every documented symbol is visible".
    pub std_fallback: bool,
    /// Un-namespaced `onshape/std/<file>` modules imported by this file.
    pub std_imports: Vec<String>,
    /// Each of those imports with the version it names, as a number
    /// (`"638.0"`: 638): a collision with a library name needs a library that
    /// exported the name at that version.
    pub std_imports_at: Vec<(String, Option<u64>)>,
    /// Per imported name, the versions of the imports whose exports include
    /// it (`None`: an import that names no version number, such as another
    /// tab of the document).
    imports_seeing: HashMap<String, Vec<Option<u64>>>,
    /// Resolved scopes of namespaced std imports.
    pub ns_scopes: HashMap<String, Arc<Exports>>,
    /// Imports of other Feature Studios that could not be resolved
    /// (see [`crate::imports`]).
    pub unresolved_imports: Vec<UnresolvedImport>,
    /// Imports that resolved, but to a file that is not the microversion the
    /// import pins.
    pub mismatched_imports: Vec<MismatchedImport>,
    /// Non-std imports resolved through `--import-map` or the directory.
    pub resolved_imports: usize,
    /// The file's `FeatureScript <n>;` header version, if it is a number.
    pub file_version: Option<u64>,
    /// The loaded std copy (for std-source facts such as definition fields).
    pub graph: Option<Arc<StdGraph>>,
    /// Names this module exports for use by importers: its own `export` items
    /// plus, transitively, everything its `export import`s export (via
    /// [`StdGraph::exports`] / [`crate::imports::Resolver::exports`]). `None`
    /// when the closure is not known — no std copy is loaded, or an `export
    /// import` could not be resolved (`enum-parameter-not-exported` stays
    /// silent then).
    pub export_closure: Option<HashSet<String>>,
}

#[derive(Clone, Debug)]
pub struct UnresolvedImport {
    pub span: Span,
    pub path: String,
    pub external: bool,
    pub namespace: Option<String>,
}

/// An import that resolved, but to a file that is not the microversion the
/// import pins: the text the linter read may not be the text the importer
/// meant.
#[derive(Clone, Debug)]
pub struct MismatchedImport {
    pub span: Span,
    pub path: String,
    /// The microversion the import pins.
    pub pinned: String,
    /// The microversion the resolved file holds, when the import map says.
    pub held: Option<String>,
}

fn sig_types(params: &[Param]) -> Vec<Option<String>> {
    params.iter().map(|p| p.ty.as_ref().map(|t| t.name.clone())).collect()
}

pub fn is_std_path(p: &str) -> bool {
    p.starts_with("onshape/std/")
}

impl<'a> ModuleModel<'a> {
    /// Std imports are resolved from the documentation index alone (no
    /// std-library source): the index lists only documented symbols, while the
    /// real library exports many more (ErrorStringEnum, TOLERANCE, makeQuery, ...),
    /// so unresolved names are not reliable evidence of an error.
    pub fn std_index_only(&self) -> bool {
        self.std_visible && self.std_fallback
    }

    pub fn build(module: &'a Module) -> ModuleModel<'a> {
        Self::build_with(module, None)
    }

    pub fn build_with(module: &'a Module, graph: Option<&StdGraph>) -> ModuleModel<'a> {
        Self::build_full(module, graph, None)
    }

    pub fn build_full(module: &'a Module, graph: Option<&StdGraph>, resolver: Option<crate::imports::Resolver>) -> ModuleModel<'a> {
        let mut m = ModuleModel::default();
        if let Some(fs_syntax::ast::Version::Number(v)) = module.header.as_ref().map(|h| &h.version) {
            m.file_version = Some(*v);
        }
        // The module's export closure. Only meaningful with a std copy: without
        // one an `export import` of a std module cannot be resolved, so the
        // rule that consumes the closure stays silent (None).
        let mut export_closure = graph.map(|_| HashSet::new());
        let uses = crate::ast_util::ns_uses(module);
        for item in &module.items {
            let (name, g) = match &item.kind {
                ItemKind::Import(imp) => {
                    // A re-exported import widens the closure by everything the
                    // imported module exports; one that cannot be resolved makes
                    // the closure incomplete (None).
                    if item.export && imp.namespace.is_none() && export_closure.is_some() {
                        let re = match imp.path().filter(|p| !p.is_empty()).and_then(std_file) {
                            Some(f) => graph.and_then(|g| g.exports(f)).map(|e| e.keys().cloned().collect::<Vec<_>>()),
                            None => imp
                                .path()
                                .and_then(|p| resolver.and_then(|r| r.exports(p, imp.version())))
                                .map(|e| e.keys().cloned().collect::<Vec<_>>()),
                        };
                        match re {
                            Some(names) => {
                                if let Some(closure) = export_closure.as_mut() {
                                    closure.extend(names);
                                }
                            }
                            None => export_closure = None,
                        }
                    }
                    let std = imp.path().is_some_and(is_std_path);
                    let resolved = graph.zip(imp.path().and_then(std_file)).and_then(|(g, f)| g.exports(f));
                    let path = imp.path().unwrap_or("").to_string();
                    // A namespaced non-std import that does not resolve to a Feature Studio and is
                    // used as an uploaded tab is (its `BLOB_DATA`, or the namespace as a value) is
                    // an element that is no Feature Studio: an image, CSV, JSON or TEXT tab
                    // (imports.html, "Importing external data").
                    let element = !std
                        && imp.namespace.as_ref().is_some_and(|ns| uses.is_uploaded_tab(&ns.name))
                        && (path.is_empty() || resolver.and_then(|r| r.locate(&path, imp.version())).is_none());
                    match &imp.namespace {
                        Some(ns) => {
                            // A namespaced import of another Feature Studio that resolves:
                            // its exported names are known (check 46c).
                            let local = if std { None } else { resolver.zip(imp.path()).and_then(|(r, p)| r.exports(p, imp.version())) };
                            m.namespaces.insert(
                                ns.name.clone(),
                                if std {
                                    NsKind::Std
                                } else if element {
                                    NsKind::Element
                                } else if local.is_some() {
                                    NsKind::Local
                                } else {
                                    NsKind::Opaque
                                },
                            );
                            if let Some(e) = resolved {
                                m.ns_scopes.insert(ns.name.clone(), e);
                            }
                            if let Some(e) = local {
                                m.ns_scopes.insert(ns.name.clone(), e);
                            }
                        }
                        None if std => {
                            m.std_visible = true;
                            if let Some(f) = imp.path().and_then(std_file) {
                                let at = (f.to_string(), version_number(imp.version()));
                                if !m.std_imports.contains(&at.0) {
                                    m.std_imports.push(at.0.clone());
                                }
                                m.std_imports_at.push(at);
                            }
                            match resolved {
                                Some(e) => {
                                    let scope = m.std_scope.get_or_insert_with(HashMap::new);
                                    for (k, v) in e.iter() {
                                        let version = version_number(imp.version());
                                        m.imports_seeing.entry(k.clone()).or_default().push(version);
                                        let slot = scope.entry(k.clone()).or_default();
                                        for s in v {
                                            if !slot.iter().any(|x| Arc::ptr_eq(x, s)) {
                                                slot.push(s.clone());
                                            }
                                        }
                                    }
                                }
                                None => m.std_fallback = true,
                            }
                        }
                        None => {
                            let local = resolver.zip(imp.path()).and_then(|(r, p)| r.exports(p, imp.version()));
                            match local {
                                Some(e) => {
                                    m.resolved_imports = m.resolved_imports.saturating_add(1);
                                    let scope = m.std_scope.get_or_insert_with(HashMap::new);
                                    for (k, v) in e.iter() {
                                        m.imports_seeing.entry(k.clone()).or_default().push(None);
                                        let slot = scope.entry(k.clone()).or_default();
                                        for s in v {
                                            if !slot.iter().any(|x| Arc::ptr_eq(x, s)) {
                                                slot.push(s.clone());
                                            }
                                        }
                                    }
                                }
                                None => m.opaque_imports = true,
                            }
                        }
                    }
                    if !std && !element {
                        // An empty path is the docs' placeholder (imports.html, "Importing a
                        // Part Studio"): Onshape fills it in; nothing to resolve or report.
                        let located = resolver.and_then(|r| r.locate(&path, imp.version()));
                        if !path.is_empty() && located.is_none() {
                            m.unresolved_imports.push(UnresolvedImport {
                                span: item.span,
                                external: crate::imports::is_external(&path),
                                path,
                                namespace: imp.namespace.as_ref().map(|n| n.name.clone()),
                            });
                        } else if let (Some(loc), Some(pinned)) = (located, imp.version()) {
                            // The import resolved, but to a file that is not the
                            // microversion it pins: the text the linter read may
                            // not be the text the importer meant. A map that says
                            // nothing about the microversion cannot tell: then the
                            // linter stays silent rather than report every import.
                            let mismatch = !loc.exact && loc.microversion.as_deref().is_some_and(|held| held != pinned);
                            if mismatch {
                                m.mismatched_imports.push(MismatchedImport {
                                    span: item.span,
                                    path: path.clone(),
                                    pinned: pinned.to_string(),
                                    held: loc.microversion.clone(),
                                });
                            }
                        }
                    }
                    continue;
                }
                ItemKind::Function(f) => {
                    (f.name.name.clone(), (GKind::Function, f.name.span, sig_types(&f.sig.params), vec![], None, None))
                }
                ItemKind::Predicate(p) => (p.name.name.clone(), (GKind::Predicate, p.name.span, sig_types(&p.params), vec![], None, None)),
                ItemKind::Operator(o) => {
                    (format!("operator{}", o.op), (GKind::Operator, o.span, sig_types(&o.sig.params), vec![], None, None))
                }
                ItemKind::Type(t) => (t.name.name.clone(), (GKind::Type, t.name.span, vec![], vec![], None, None)),
                ItemKind::Enum(e) => (
                    e.name.name.clone(),
                    (GKind::Enum, e.name.span, vec![], e.members.iter().map(|m| m.name.name.clone()).collect(), None, None),
                ),
                ItemKind::Const(v) => (
                    v.name.name.clone(),
                    (GKind::Const, v.name.span, vec![], vec![], v.ty.as_ref().map(|t| t.name.clone()), v.init.as_ref()),
                ),
                ItemKind::Var(v) => {
                    (v.name.name.clone(), (GKind::Var, v.name.span, vec![], vec![], v.ty.as_ref().map(|t| t.name.clone()), v.init.as_ref()))
                }
            };
            let (kind, span, params, members, decl_ty, init) = g;
            if item.export {
                if let Some(c) = export_closure.as_mut() {
                    c.insert(name.clone());
                }
            }
            m.globals.entry(name).or_default().push(Global { kind, span, exported: item.export, params, members, decl_ty, init, item });
        }
        m.export_closure = export_closure;
        m
    }

    /// `name` is the namespace of an import of an element that is no Feature Studio (an
    /// uploaded tab), used as a value.
    pub fn is_element_import(&self, name: &str) -> bool {
        self.namespaces.get(name) == Some(&NsKind::Element)
    }

    /// Some import of another Feature Studio is unresolved.
    pub fn any_unresolved(&self) -> bool {
        !self.unresolved_imports.is_empty()
    }

    /// A name this module neither declares nor imports visibly may still come
    /// from a source that is not available: an unresolved import, or the
    /// Standard Library without its source (the documentation index lists only
    /// documented symbols). A rule that needs to know what the name declares
    /// stays silent then.
    pub fn unseen_source(&self) -> bool {
        self.opaque_imports || self.std_index_only()
    }

    /// A Standard Library name that is not declared here existed at the file's
    /// version: a version search recorded that the library lost it later
    /// (`SecondDirectionBoundingType`, `BoundingType.SYMMETRIC`: checks 20c,
    /// 20d; as a parameter type, check 20g).
    /// The std exported `name` at the file's version and the std copy in use does
    /// not have it, so what the name is -- a predicate, a spec -- is not known
    /// here: a copy older than the file (the public mirror stops at 2960; the std
    /// gained `SMApplicationType` by 3132, check 20h) or a name the std lost since
    /// (check 11b).
    pub fn std_name_missed_by_copy(&self, name: &str) -> bool {
        match self.file_version {
            Some(fv) => !self.std_has(name) && crate::history::presence(name, fv) == crate::history::Presence::Existed,
            None => false,
        }
    }

    pub fn std_name_existed(&self, name: &str) -> bool {
        match self.file_version {
            // The std's history (data/std_name_history.json) comes first: it covers every
            // name the std ever exported; a version search's cutoff stands for itself.
            Some(fv) => {
                crate::history::presence(name, fv) == crate::history::Presence::Existed
                    || crate::facts::OnshapeFacts::get().removed_std_version(name).is_some_and(|since| fv < since)
            }
            None => false,
        }
    }

    pub fn global(&self, name: &str) -> Option<&Global<'a>> {
        self.globals.get(name).and_then(|v| v.first())
    }

    /// The declaration whose value is effective at runtime: the last one.
    /// Declaration and overload analysis uses [`Self::global`] instead.
    pub fn effective_global(&self, name: &str) -> Option<&Global<'a>> {
        self.globals.get(name).and_then(|v| v.last())
    }

    pub fn global_kind(&self, name: &str) -> Option<GKind> {
        self.effective_global(name).map(|g| g.kind)
    }

    // ---- Standard Library visibility -------------------------------------
    //
    // Visibility comes from the import graph of a local std copy when one is
    // available (`std_scope`), else from the documentation index (every
    // documented symbol visible once any std module is imported). Facts about a
    // symbol (signature, enum members, doc type) come from the documentation
    // whenever it documents the symbol.

    fn scope_syms(&self, name: &str) -> &[Arc<SymInfo>] {
        self.std_scope.as_ref().and_then(|s| s.get(name)).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// Is `name` a std symbol visible in this module?
    pub fn std_has(&self, name: &str) -> bool {
        !self.scope_syms(name).is_empty() || (self.std_fallback && StdIndex::get().contains(name))
    }

    /// The Standard Library symbol named `name` that the module's imports make
    /// visible, where an import names a version at which the library exported
    /// it: a file may import an old library that lacked the name, and Onshape
    /// reports no collision there whatever the file's own header says (checks
    /// 54e-54h). An import without a version number is read as today's.
    /// `None`: no collision.
    pub(crate) fn imported_collision(&self, name: &str) -> Option<Imported> {
        let index = StdIndex::get();
        // The versions of the imports that make the name visible: each one's
        // exports, following `export import`.
        let versions: Vec<Option<u64>> = if let Some(seen) = self.imports_seeing.get(name) {
            seen.clone()
        } else if self.std_fallback {
            self.std_imports_at
                .iter()
                .filter(|(file, _)| index.lookup(name).iter().any(|s| index.reexported(std::slice::from_ref(file), &s.module)))
                .map(|(_, version)| *version)
                .collect()
        } else {
            Vec::new()
        };
        // An import whose library exported the name: one that names no version
        // number is read as today's.
        if !versions.iter().any(|version| match version {
            None => true,
            Some(v) => crate::history::presence(name, *v) == crate::history::Presence::Existed,
        }) {
            return None;
        }
        // What the library declares under the name, from its source where that is at hand.
        let (mut function, mut predicate) = (false, false);
        for sym in self.scope_syms(name) {
            match sym.kind {
                GKind::Function => function = true,
                GKind::Predicate => predicate = true,
                _ => return Some(Imported::Value),
            }
        }
        if !function && !predicate {
            // Else from the documentation index, which lists as a function also
            // a value that holds one: the library's source tells them apart.
            for s in index.lookup(name) {
                match s.kind.as_str() {
                    "function" if !index.is_callable_value(name) => function = true,
                    "predicate" if !index.is_callable_value(name) => predicate = true,
                    _ => return Some(Imported::Value),
                }
            }
        }
        match (function, predicate) {
            (true, true) => Some(Imported::Callables),
            (true, false) => Some(Imported::Functions),
            (false, true) => Some(Imported::Predicates),
            (false, false) => None,
        }
    }

    /// Does a declaration of `kind` named `name` duplicate an imported symbol,
    /// as opposed to overloading one? Onshape reports the duplicate, and reads
    /// every reference of the name as the import's: to it the declaration is
    /// unused, and the members of an enum are the import's (checks 54a, 54c,
    /// 54j, 54l).
    pub(crate) fn duplicates_import(&self, kind: GKind, name: &str) -> bool {
        self.imported_collision(name).is_some_and(|imported| match (kind, imported) {
            // Operators overload by design.
            (GKind::Var | GKind::Operator, _) => false,
            (GKind::Const | GKind::Enum | GKind::Type, _) | (_, Imported::Value) => true,
            (GKind::Function, Imported::Predicates) | (GKind::Predicate, Imported::Functions) => true,
            (GKind::Function, Imported::Functions) | (GKind::Predicate, Imported::Predicates) | (_, Imported::Callables) => false,
        })
    }

    /// Under `--no-std` (`std_fallback`), would `name` collide with a
    /// documented std export that the module's imports make visible? A symbol
    /// is visible when its module is imported, or re-exported by one that is,
    /// and so on: an umbrella imports what it re-exports, not the whole library.
    pub fn std_fallback_collides(&self, name: &str) -> bool {
        if !self.std_fallback {
            return false;
        }
        let index = StdIndex::get();
        index.lookup(name).iter().any(|s| index.reexported(&self.std_imports, &s.module))
    }

    /// Documented std symbols named `name` that this module can see.
    pub fn std_documented(&self, name: &str) -> Vec<&'static StdSymbol> {
        let all = StdIndex::get().lookup(name);
        if self.std_fallback {
            return all.iter().collect();
        }
        Self::filter_documented(all, self.scope_syms(name))
    }

    fn filter_documented(all: &'static [StdSymbol], syms: &[Arc<SymInfo>]) -> Vec<&'static StdSymbol> {
        if syms.is_empty() {
            return vec![];
        }
        let by_module: Vec<_> = all.iter().filter(|d| syms.iter().any(|s| s.module == d.module)).collect();
        if by_module.is_empty() {
            all.iter().collect()
        } else {
            by_module
        }
    }

    /// Members of the effective local enum named `name`, else the visible std enum: documented
    /// members if the docs list them, else those of the visible declaration).
    /// A qualified name `NS::Enum` is an enum of a namespaced import: of a
    /// resolved tab of the document (check 46e), or of the standard library.
    pub fn enum_members(&self, name: &str) -> Option<Vec<String>> {
        if let Some((ns, inner)) = name.split_once("::") {
            return self.ns_enum_members(ns, inner);
        }
        if let Some(g) = self.effective_global(name) {
            // A local enum beside an imported symbol of the same name: Onshape
            // reads the import (check 54l).
            if !self.duplicates_import(g.kind, name) {
                return (g.kind == GKind::Enum).then(|| g.members.clone());
            }
        }
        Self::std_enum_members(self.std_documented(name), self.scope_syms(name))
    }

    /// Members of the enum `inner` of the namespace `ns`, when that namespace
    /// is a namespaced import of another Feature Studio that resolves. The
    /// standard library's namespaces are not read here: their enums are
    /// documented, and a qualified name of the standard library is not a
    /// parameter kind Onshape accepts (no evidence either way).
    pub fn ns_enum_members(&self, ns: &str, inner: &str) -> Option<Vec<String>> {
        if self.namespaces.get(ns) != Some(&NsKind::Local) {
            return None;
        }
        self.ns_scopes.get(ns)?.get(inner).and_then(|syms| syms.iter().find(|s| s.kind == GKind::Enum).map(|s| s.members.clone()))
    }

    fn std_enum_members(doc: Vec<&StdSymbol>, syms: &[Arc<SymInfo>]) -> Option<Vec<String>> {
        if let Some(m) = doc.iter().find(|s| s.kind == "enum").and_then(|s| s.members.clone()) {
            // The docs may omit undocumented/hidden members that exist in source.
            let mut m = m;
            for s in syms.iter().filter(|s| s.kind == GKind::Enum) {
                for x in &s.members {
                    if !m.contains(x) {
                        m.push(x.clone());
                    }
                }
            }
            return Some(m);
        }
        syms.iter().find(|s| s.kind == GKind::Enum).map(|s| s.members.clone())
    }

    /// `name` is visible through a resolved non-std import (`--import-map` or
    /// `<element id>.fs`), not through the std library.
    pub fn from_local_import(&self, name: &str) -> bool {
        self.std_scope
            .as_ref()
            .and_then(|s| s.get(name))
            .is_some_and(|v| v.iter().any(|s| s.module.starts_with(crate::imports::IMPORT_LABEL)))
    }

    /// `name` comes from the Standard Library (not this module or a local import).
    pub fn is_std_symbol(&self, name: &str) -> bool {
        !self.globals.contains_key(name) && !self.from_local_import(name)
    }

    pub fn is_enum(&self, name: &str) -> bool {
        self.enum_members(name).is_some()
    }

    pub fn is_custom_type(&self, name: &str) -> bool {
        if let Some(g) = self.globals.get(name) {
            return g.iter().any(|g| matches!(g.kind, GKind::Type | GKind::Enum));
        }
        self.scope_syms(name).iter().any(|s| matches!(s.kind, GKind::Type | GKind::Enum))
            || self.std_documented(name).iter().any(|s| s.kind == "type" || s.kind == "enum")
    }

    /// Is `name` usable after `is` / `as` / `returns`?
    pub fn type_known(&self, name: &str) -> TypeStatus {
        if is_standard_type(name) || self.is_custom_type(name) {
            return TypeStatus::Known;
        }
        if let Some((ns, inner)) = name.split_once("::") {
            return match self.namespaces.get(ns) {
                Some(NsKind::Std) if self.ns_has(ns, inner) => TypeStatus::Known,
                Some(NsKind::Std) => TypeStatus::Unknown,
                // A resolved tab of the document: a type it declares is known.
                Some(NsKind::Local) if self.ns_has(ns, inner) => TypeStatus::Known,
                Some(NsKind::Local) => TypeStatus::Unknown,
                Some(NsKind::Opaque) => TypeStatus::Opaque,
                Some(NsKind::Element) => TypeStatus::UnknownNamespace,
                None => TypeStatus::UnknownNamespace,
            };
        }
        if self.opaque_imports {
            TypeStatus::Opaque
        } else {
            TypeStatus::Unknown
        }
    }

    /// `NS::name` for a namespaced import.
    pub fn ns_has(&self, ns: &str, name: &str) -> bool {
        match self.namespaces.get(ns) {
            // A resolved tab of the document: only what it exports exists.
            Some(NsKind::Local) => self.ns_scopes.get(ns).is_some_and(|scope| scope.contains_key(name)),
            _ => match self.ns_scopes.get(ns) {
                Some(scope) => scope.contains_key(name),
                None => StdIndex::get().contains(name),
            },
        }
    }

    pub fn ns_overloads(&self, ns: &str, name: &str) -> (Vec<&'static StdSymbol>, Vec<Arc<SymInfo>>) {
        match self.ns_scopes.get(ns) {
            Some(scope) => {
                let syms = scope.get(name).cloned().unwrap_or_default();
                // A resolved tab of the document: the documentation index knows
                // nothing about it, so only its own declarations are checked.
                if self.namespaces.get(ns) == Some(&NsKind::Local) {
                    return (vec![], syms.into_iter().filter(|s| matches!(s.kind, GKind::Function | GKind::Predicate)).collect());
                }
                let doc = Self::filter_documented(StdIndex::get().lookup(name), &syms).into_iter().filter(|s| s.is_callable()).collect();
                (doc, syms.into_iter().filter(|s| matches!(s.kind, GKind::Function | GKind::Predicate)).collect())
            }
            None => (StdIndex::get().callables(name), vec![]),
        }
    }

    /// Callable overloads by name: local subroutines and (when visible) std.
    pub fn local_overloads(&self, name: &str) -> Vec<&Global<'a>> {
        self.globals
            .get(name)
            .map(|v| v.iter().filter(|g| matches!(g.kind, GKind::Function | GKind::Predicate)).collect())
            .unwrap_or_default()
    }

    /// Documented signatures of visible std callables.
    pub fn std_overloads(&self, name: &str) -> Vec<&'static StdSymbol> {
        self.std_documented(name).into_iter().filter(|s| s.is_callable()).collect()
    }

    /// Signatures of visible std callables as declared in the std copy (used
    /// only so that existing-but-undocumented overloads are not flagged).
    pub fn std_source_overloads(&self, name: &str) -> Vec<Arc<SymInfo>> {
        self.scope_syms(name).iter().filter(|s| matches!(s.kind, GKind::Function | GKind::Predicate)).cloned().collect()
    }

    /// Type of a visible std constant: documented ("A `T` ...") or declared.
    pub fn std_const_type(&self, name: &str) -> Option<String> {
        if let Some(t) = self.std_documented(name).iter().find(|s| s.kind == "const").and_then(|s| s.doc_type.clone()) {
            return Some(t);
        }
        self.scope_syms(name).iter().find(|s| s.kind == GKind::Const).and_then(|s| s.decl_ty.clone())
    }

    /// Is a std predicate named `name` visible (documented or declared)?
    pub fn std_kinds(&self, name: &str) -> Vec<String> {
        let mut k: Vec<String> = self.std_documented(name).iter().map(|s| s.kind.clone()).collect();
        for s in self.scope_syms(name) {
            k.push(
                match s.kind {
                    GKind::Function => "function",
                    GKind::Predicate => "predicate",
                    GKind::Operator => "operator",
                    GKind::Const | GKind::Var => "const",
                    GKind::Enum => "enum",
                    GKind::Type => "type",
                }
                .to_string(),
            );
        }
        k
    }

    pub fn name_visible_globally(&self, name: &str) -> bool {
        self.globals.contains_key(name) || self.std_has(name)
    }

    /// Is the std module `file` known: documented, a module of the library's
    /// source as recorded, or present in the std copy?
    pub fn std_module_known(file: &str, graph: Option<&StdGraph>) -> bool {
        let index = StdIndex::get();
        index.module_documented(file) || index.module_in_source(file) || graph.is_some_and(|g| g.has_module(file))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum TypeStatus {
    Known,
    Unknown,
    UnknownNamespace,
    Opaque,
}

fn contains_new(e: &Expr) -> Option<Span> {
    struct V(Option<Span>);
    impl fs_syntax::visit::Visitor<'_> for V {
        fn visit_expr(&mut self, e: &Expr) {
            if self.0.is_some() {
                return;
            }
            match &e.kind {
                // Lambdas are values; a box created inside one is not stored in the constant.
                ExprKind::Function(_) | ExprKind::Lambda { .. } => {}
                ExprKind::New(_) => self.0 = Some(e.span),
                _ => fs_syntax::visit::walk_expr(self, e),
            }
        }
    }
    let mut v = V(None);
    fs_syntax::visit::Visitor::visit_expr(&mut v, e);
    v.0
}

/// The version an import names, as a number (`"638.0"`: 638); `None` for
/// another form (a microversion id, the mirror's placeholder).
fn version_number(version: Option<&str>) -> Option<u64> {
    let digits = version?.split('.').next()?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// A version string Onshape accepts in an import: digits with an optional
/// `.digits` suffix (e.g. "3132.0"). "✨" and "" are rejected (onshape-cases 02, 25).
/// Version strings of std imports (`onshape/...`) are version numbers ("2960.0").
/// Imports of other document elements carry an editor-generated microversion id
/// (hex, imports.html "Importing a Part Studio"); their only checked property is
/// that the id is alphanumeric (the doc example's `""` placeholder is accepted:
/// unverified against Onshape, which was only probed with std paths).
fn valid_import_version_for(path: &str, v: &str) -> bool {
    if path.starts_with("onshape/") {
        valid_import_version(v)
    } else {
        v.bytes().all(|b| b.is_ascii_alphanumeric())
    }
}

fn valid_import_version(v: &str) -> bool {
    let mut parts = v.split('.');
    let ok = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    match (parts.next(), parts.next(), parts.next()) {
        (Some(a), None, None) => ok(a),
        (Some(a), Some(b), None) => ok(a) && ok(b),
        _ => false,
    }
}

/// Structural rules on top-level declarations.
pub fn check_structure(module: &Module, model: &ModuleModel, graph: Option<&StdGraph>, out: &mut Vec<Finding>) {
    for item in &module.items {
        match &item.kind {
            ItemKind::Var(v) => out.push(Finding::new(
                "top-level-var",
                v.name.span,
                // Onshape 3132 wording (onshape-cases 25 [D]); top-level.html lists the top-level constructs.
                "extraneous input 'var' expecting {<EOF>, 'annotation', 'export', 'import', 'enum', 'type', 'function', 'predicate', 'operator', 'typeconvert', 'const', TOP_SEMI, ID}",
            )),
            ItemKind::Const(v) => {
                if let Some(sp) = v.init.as_ref().and_then(contains_new) {
                    out.push(Finding::new("top-level-box", sp, format!("top-level constant `{}` may not contain a box", v.name.name)));
                }
            }
            ItemKind::Import(imp) => {
                let names: Vec<&str> = imp.args.iter().map(|a| a.name.name.as_str()).collect();
                let well_formed = names.len() == 2
                    && names.contains(&"path")
                    && names.contains(&"version")
                    && imp.args.iter().all(|a| matches!(a.value.kind, ExprKind::Str(_)));
                if !well_formed {
                    // Onshape 3132 (onshape-cases 25 [A], path only): "mismatched input ')' expecting {'import', ID}".
                    let msg = if names == ["path"] {
                        "mismatched input ')' expecting {'import', ID} (import needs `path` and `version`)".to_string()
                    } else {
                        "import must be `import(path : \"...\", version : \"...\");` with two string arguments".to_string()
                    };
                    out.push(Finding::new("import-form", imp.span, msg));
                }
                // Onshape 3132 (onshape-cases 02, 25 [C]): red "Invalid version in import: <path>@<version>"
                // for a version string that is not a version number ("✨", "").
                let version = imp.args.iter().find(|a| a.name.name == "version").and_then(|a| match &a.value.kind {
                    ExprKind::Str(v) => Some(v.as_str()),
                    _ => None,
                });
                if let (Some(p), Some(v)) = (imp.path(), version) {
                    if !valid_import_version_for(p, v) {
                        out.push(Finding::new("invalid-import-version", imp.span, format!("Invalid version in import: {p}@{v}")));
                    }
                }
                if let Some(p) = imp.path() {
                    if let Some(file) = p.strip_prefix("onshape/std/") {
                        if !ModuleModel::std_module_known(file, graph) {
                            // Onshape 3132 wording (onshape-cases 25 [B]).
                            out.push(Finding::new("unknown-std-module", imp.span, format!("Module not found for import: (path : \"{p}\", version : \"{}\")", version.unwrap_or(""))).version_sensitive());
                        }
                    }
                }
            }
            ItemKind::Type(t) => match &t.typecheck {
                // Onshape 3132: parse error "mismatched input ';' expecting {'[', 'typecheck'}" (onshape-cases 29 [I]).
                None => out.push(Finding::new("type-without-typecheck", t.name.span, format!("mismatched input ';' expecting {{'[', 'typecheck'}} (type `{}` needs a typecheck)", t.name.name))),
                Some(tc) => {
                    let local = model.globals.get(&tc.name);
                    if let Some(gs) = local {
                        if !gs.iter().any(|g| g.kind == GKind::Predicate) {
                            out.push(Finding::new("typecheck-not-predicate", tc.span, format!("typecheck `{}` must be a predicate", tc.name)));
                        }
                    } else if model.std_visible {
                        let syms = model.std_kinds(&tc.name);
                        if !syms.is_empty() && !syms.iter().any(|s| s == "predicate") {
                            out.push(Finding::new("typecheck-not-predicate", tc.span, format!("typecheck `{}` must be a predicate", tc.name)));
                        } else if syms.is_empty() && !model.opaque_imports {
                            out.push(Finding::new("unknown-identifier", tc.span, format!("unknown typecheck predicate `{}`", tc.name)).about(&tc.name));
                        }
                    } else if !model.opaque_imports {
                        out.push(Finding::new("unknown-identifier", tc.span, format!("unknown typecheck predicate `{}`", tc.name)).about(&tc.name));
                    }
                }
            },
            ItemKind::Operator(o) => {
                let n = o.sig.params.len();
                if !(n == 2 || (n == 1 && o.op == "-")) {
                    out.push(Finding::new("operator-arity", o.span, format!("operator{} must take two arguments{}", o.op, if o.op == "-" { " (or one, for negation)" } else { "" })));
                }
                let custom = o.sig.params.iter().any(|p| {
                    p.ty.as_ref().is_some_and(|t| !is_standard_type(&t.name))
                });
                if !custom {
                    out.push(Finding::new("operator-needs-custom-type", o.span, format!("operator{}: at least one argument needs a custom type or enum constraint", o.op)));
                }
                if o.op == "<" && o.sig.returns.as_ref().map(|t| t.name.as_str()) != Some("boolean") {
                    out.push(Finding::new("operator-lt-returns-boolean", o.span, "operator< must be declared `returns boolean`"));
                }
            }
            ItemKind::Enum(e) => {
                let mut seen: HashMap<&str, Span> = HashMap::new();
                for m in &e.members {
                    if seen.insert(&m.name.name, m.name.span).is_some() {
                        out.push(Finding::new("duplicate-enum-member", m.name.span, format!("Duplicate enumeration {}", m.name.name)));
                    }
                }
            }
            _ => {}
        }
    }
    // Name-level rules.
    let mut names: Vec<_> = model.globals.keys().collect();
    names.sort();
    for name in names {
        let Some(gs) = model.globals.get(name) else { continue };
        let has_fn = gs.iter().any(|g| g.kind == GKind::Function);
        let has_pred = gs.iter().any(|g| g.kind == GKind::Predicate);
        if has_fn && has_pred {
            let Some(sp) = gs.iter().find(|g| g.kind == GKind::Predicate).map(|g| g.span) else { continue };
            out.push(Finding::new("predicate-function-name-clash", sp, format!("predicate `{name}` has the same name as a function")));
        }
        // Beside a symbol the imports make visible: every value declaration of
        // the module, a feature definition included, and a function or a
        // predicate beside an imported value. A function overloads functions and
        // a predicate predicates; a function and a predicate share no name.
        for g in gs {
            if !model.duplicates_import(g.kind, name) {
                continue;
            }
            let duplicate =
                matches!(g.kind, GKind::Const | GKind::Enum | GKind::Type) || model.imported_collision(name) == Some(Imported::Value);
            let message = if duplicate {
                format!("Duplicate top level symbol name '{name}'")
            } else {
                format!("Function '{name}' cannot share name with any other toplevel")
            };
            out.push(Finding::new("duplicate-imported-top-level", g.span, message));
        }
        let singles: Vec<_> = gs.iter().filter(|g| matches!(g.kind, GKind::Const | GKind::Var | GKind::Enum | GKind::Type)).collect();
        if singles.len() > 1 || (!singles.is_empty() && singles.len() != gs.len()) {
            for (previous, g) in gs.iter().zip(gs.iter().skip(1)) {
                let finding = Finding::new("duplicate-top-level", g.span, format!("`{name}` is declared more than once at top level"));
                let equivalent = previous.kind == g.kind
                    && match (previous.init, g.init) {
                        (Some(a), Some(b)) => fs_syntax::print_expr(a) == fs_syntax::print_expr(b),
                        (None, None) => true,
                        _ => false,
                    };
                out.push(if equivalent { finding } else { finding.with_severity(fs_syntax::Severity::Warning) });
            }
        }
        let subs: Vec<_> = gs.iter().filter(|g| matches!(g.kind, GKind::Function | GKind::Predicate | GKind::Operator)).collect();
        for (i, a) in subs.iter().enumerate() {
            for b in subs.get(i.saturating_add(1)..).unwrap_or_default() {
                if a.params == b.params {
                    out.push(Finding::new(
                        "ambiguous-overload",
                        b.span,
                        format!("`{name}` overload with the same argument count and constraints as an earlier one"),
                    ));
                }
            }
        }
    }
}
