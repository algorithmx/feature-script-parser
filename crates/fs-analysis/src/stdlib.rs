//! The documented Onshape Standard Library, as a queryable schema.
//!
//! Source of truth: <https://cad.onshape.com/FsDoc/library.html>, extracted by
//! `tools/extract_std_index.py` into `data/std_index.json`. Nothing here is
//! taken from the std-library source code.

use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

pub const LIBRARY_URL: &str = "https://cad.onshape.com/FsDoc/library.html";

#[derive(Debug, Clone, Deserialize)]
pub struct StdParam {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StdField {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: Option<String>,
    /// `required`, `optional`, `conditional` ("Required if ..."), `deprecated`, `annotated`.
    pub requirement: String,
    /// For `conditional` fields: the documented sentence and, when it has the
    /// simple form "Required if `f` is \[not] `V1`, `V2` or `V3` [and ...]", its clauses.
    #[serde(default)]
    pub condition: Option<StdCondition>,
    /// Nested map fields, preserved from the documentation's nested name cells.
    #[serde(default)]
    pub fields: Vec<StdField>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StdCondition {
    pub text: String,
    /// Conjunction of clauses; absent when the sentence is not machine-readable.
    #[serde(default)]
    pub all: Option<Vec<StdClause>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StdClause {
    pub field: String,
    pub negated: bool,
    /// Enum member names (`BLIND`, possibly `BoundingType.BLIND`) or `true` / `false`.
    pub values: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StdSymbol {
    pub name: String,
    /// `function`, `predicate`, `const`, `enum`, `type`, `operator`.
    pub kind: String,
    pub anchor: String,
    #[serde(default)]
    pub params: Option<Vec<StdParam>>,
    #[serde(default)]
    pub returns: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub typecheck_for: Option<String>,
    #[serde(default)]
    pub doc_type: Option<String>,
    #[serde(default)]
    pub members: Option<Vec<String>>,
    #[serde(default)]
    pub fields: Option<BTreeMap<String, Vec<StdField>>>,
    #[serde(skip)]
    pub module: String,
}

impl StdSymbol {
    pub fn url(&self) -> String {
        format!("{LIBRARY_URL}#{}", self.anchor)
    }
    pub fn arity(&self) -> Option<usize> {
        self.params.as_ref().map(|p| p.len())
    }
    pub fn is_callable(&self) -> bool {
        matches!(self.kind.as_str(), "function" | "predicate")
    }
}

#[derive(Deserialize, Default)]
struct RawIndex {
    source: String,
    fetched: String,
    modules: BTreeMap<String, Vec<StdSymbol>>,
    /// What the library's source tells that its documentation does not: what
    /// each module re-exports, and every module of the source.
    #[serde(default)]
    reexports: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    source_modules: Vec<String>,
    /// Documented functions and predicates the library exports as constants.
    #[serde(default)]
    callable_values: Vec<String>,
}

#[derive(Debug)]
pub struct StdIndex {
    pub source: String,
    pub fetched: String,
    pub modules: HashSet<String>,
    by_name: HashMap<String, Vec<StdSymbol>>,
    typecheck_of: HashMap<String, String>,
    reexports: BTreeMap<String, Vec<String>>,
    source_modules: HashSet<String>,
    callable_values: HashSet<String>,
}

impl StdIndex {
    pub fn get() -> &'static StdIndex {
        static INDEX: OnceLock<StdIndex> = OnceLock::new();
        INDEX.get_or_init(|| {
            let raw: RawIndex = serde_json::from_str(include_str!("../data/std_index.json")).unwrap_or_default();
            let RawIndex { source, fetched, modules: documented, reexports, source_modules, callable_values } = raw;
            let mut by_name: HashMap<String, Vec<StdSymbol>> = HashMap::new();
            let mut typecheck_of = HashMap::new();
            let mut modules = HashSet::new();
            for (module, syms) in documented {
                modules.insert(module.clone());
                for mut s in syms {
                    s.module = module.clone();
                    if let Some(t) = &s.typecheck_for {
                        typecheck_of.insert(t.clone(), s.name.clone());
                    }
                    if !s.name.is_empty() {
                        by_name.entry(s.name.clone()).or_default().push(s);
                    }
                }
            }
            StdIndex {
                source,
                fetched,
                modules,
                by_name,
                typecheck_of,
                reexports,
                source_modules: source_modules.into_iter().collect(),
                callable_values: callable_values.into_iter().collect(),
            }
        })
    }

    pub fn lookup(&self, name: &str) -> &[StdSymbol] {
        self.by_name.get(name).map(|v| v.as_slice()).unwrap_or(&[])
    }
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.by_name.keys().map(|k| k.as_str())
    }
    pub fn contains(&self, name: &str) -> bool {
        self.by_name.contains_key(name)
    }
    pub fn enum_members(&self, name: &str) -> Option<&[String]> {
        self.lookup(name).iter().find(|s| s.kind == "enum").and_then(|s| s.members.as_deref())
    }
    pub fn is_enum(&self, name: &str) -> bool {
        self.lookup(name).iter().any(|s| s.kind == "enum")
    }
    pub fn is_type(&self, name: &str) -> bool {
        self.lookup(name).iter().any(|s| s.kind == "type" || s.kind == "enum")
    }
    pub fn callables(&self, name: &str) -> Vec<&StdSymbol> {
        self.lookup(name).iter().filter(|s| s.is_callable()).collect()
    }
    pub fn const_doc_type(&self, name: &str) -> Option<&str> {
        self.lookup(name).iter().find(|s| s.kind == "const").and_then(|s| s.doc_type.as_deref())
    }
    pub fn is_const(&self, name: &str) -> bool {
        self.lookup(name).iter().any(|s| s.kind == "const")
    }
    /// The documented typecheck predicate of a std type ("Typecheck for X").
    pub fn typecheck_predicate(&self, ty: &str) -> Option<&str> {
        self.typecheck_of.get(ty).map(|s| s.as_str())
    }
    pub fn module_documented(&self, module_file: &str) -> bool {
        self.modules.contains(module_file)
    }

    /// Does the library export `name` as a constant, though the documentation
    /// lists it as a function or a predicate (an operation it holds in one,
    /// `fCuboid`, a feature definition)? A function of a module overloads an
    /// imported function; beside such a constant it is a duplicate (check 54c).
    pub fn is_callable_value(&self, name: &str) -> bool {
        self.callable_values.contains(name)
    }

    /// Is `module` among the modules of the library's source, as recorded?
    pub fn module_in_source(&self, module: &str) -> bool {
        self.source_modules.contains(module)
    }

    /// Is `module` reached from `imports`: imported itself, or re-exported by
    /// a module that is, and so on? An umbrella imports what it re-exports.
    pub fn reexported(&self, imports: &[String], module: &str) -> bool {
        let mut seen: HashSet<&str> = HashSet::new();
        let mut queue: Vec<&str> = imports.iter().map(String::as_str).collect();
        while let Some(current) = queue.pop() {
            if current == module {
                return true;
            }
            if !seen.insert(current) {
                continue;
            }
            if let Some(targets) = self.reexports.get(current) {
                queue.extend(targets.iter().map(String::as_str));
            }
        }
        false
    }
}

/// Standard types, <https://cad.onshape.com/FsDoc/type-tags.html>
pub const STANDARD_TYPES: &[&str] = &["undefined", "boolean", "number", "string", "array", "map", "box", "builtin", "function"];

pub fn is_standard_type(t: &str) -> bool {
    STANDARD_TYPES.contains(&t)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn index_loads() {
        let i = StdIndex::get();
        assert!(i.modules.len() > 200);
        assert_eq!(i.enum_members("EntityType").unwrap(), ["VERTEX", "EDGE", "FACE", "BODY"]);
        assert_eq!(i.const_doc_type("LENGTH_BOUNDS"), Some("LengthBoundSpec"));
        assert_eq!(i.typecheck_predicate("LengthBoundSpec"), Some("canBeLengthBoundSpec"));
        let ext = i.callables("opExtrude");
        assert_eq!(ext[0].arity(), Some(3));
        assert!(ext[0].fields.as_ref().unwrap()["definition"].iter().any(|f| f.name == "entities"));
    }
}
