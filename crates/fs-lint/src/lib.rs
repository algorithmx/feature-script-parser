//! `fs-lint` — diagnostics, configuration and output for the FeatureScript
//! linter. Combines the recovering parser's syntax/conformance diagnostics
//! (`fs-syntax`) with the analysis passes (`fs-analysis`).
//!
//! JSON output schema (`"schema": "fs-lint/1"`) is documented in
//! `docs/JSON_SCHEMA.md` and is stable: fields are only ever added.

use fs_analysis::rules::{rule, RuleInfo};
use fs_analysis::Options;
use fs_syntax::{LineIndex, Severity, Span};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const SCHEMA: &str = "fs-lint/1";

/// What to do with a rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// Drop the rule.
    Allow,
    Info,
    Warning,
    Error,
}

impl Level {
    pub fn parse(s: &str) -> Option<Level> {
        Some(match s {
            "allow" | "off" => Level::Allow,
            "info" => Level::Info,
            "warn" | "warning" => Level::Warning,
            "deny" | "error" => Level::Error,
            _ => return None,
        })
    }
}

/// Linter configuration. Loaded from a JSON file (`.fslint.json`):
///
/// ```json
/// { "rules": { "unused-variable": "allow", "missing-version-header": "error" },
///   "std_dir": "../onshape-std-library" }
/// ```
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub rules: BTreeMap<String, Level>,
    #[serde(default)]
    pub std_dir: Option<PathBuf>,
    /// Disable std-library auto-detection (`--no-std`).
    #[serde(default)]
    pub no_std: bool,
    /// Set per file by [`lint_files`]: the file is a module of the std-library copy.
    #[serde(skip)]
    pub std_module: bool,
    /// JSON file mapping import paths or element ids to local files
    /// (`--import-map`, relative paths resolve against the map's directory):
    /// `{ "<did>/<wid>/<eid>": "lib.fs", "<eid>": "other.fs" }`.
    #[serde(default)]
    pub import_map: Option<PathBuf>,
    /// The loaded `import_map` (set by [`lint_files`] / [`Config::load_import_map`]).
    #[serde(skip)]
    pub import_map_data: Option<std::sync::Arc<fs_analysis::imports::ImportMap>>,
}

/// Rules not applied to modules of the Standard Library itself: the library is
/// the runtime's own code (`@` builtins are reserved for it, tokens.html), the
/// mirror's `✨` version placeholder is an artifact of the copy, and the
/// documentation-coverage rules flag the library's own undocumented internals
/// (fields, annotation keys), which is expected rather than an error.
pub const STD_MODULE_EXEMPT: &[&str] = &[
    "builtin-identifier",
    "version-placeholder",
    // The mirror imports with the "✨" placeholder version (an export artifact).
    "invalid-import-version",
    // instantiator.fs / sectionpart.fs declare variables in function
    // preconditions; Onshape 3132 rejects that in user code (onshape-cases 04),
    // so the std copy is either compiled differently or predates the check
    // (GRAMMAR_AUDIT.md D19).
    "predicate-declaration",
    "predicate-side-effect",
    // Non-exported defineFeature constants of the library modules (transformCopy.fs).
    "unused-declaration",
    "unknown-definition-field",
    "unknown-parameter-annotation-key",
    "unknown-feature-annotation-key",
];

/// Directory names searched for a local std-library copy, in each ancestor of
/// the linted file and of the current directory.
pub const STD_DIR_NAMES: &[&str] = &["onshape-std-library-mirror", "feature_script_std", "onshape-std-library"];

/// Candidate std copies directly inside `anc`: the [`STD_DIR_NAMES`] and any
/// `std-*` directory (e.g. a `std-3132-snapshot`).
fn std_candidates(anc: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = STD_DIR_NAMES.iter().map(|n| anc.join(n)).filter(|d| is_std_dir(d)).collect();
    if let Ok(rd) = std::fs::read_dir(anc) {
        let mut extra: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("std-")) && is_std_dir(p))
            .collect();
        extra.sort();
        v.extend(extra);
    }
    v
}

/// FeatureScript version of a std copy (highest numeric module header, else
/// the highest `FeatureScriptVersionNumber` member), when it can be read.
pub fn std_version(dir: &Path) -> Option<u64> {
    fs_analysis::stdgraph::StdGraph::load(dir).and_then(|g| g.version)
}

fn is_std_dir(d: &Path) -> bool {
    d.join("geometry.fs").is_file() && d.join("common.fs").is_file()
}

/// Find the std-library copy to use for `file`: explicit config, then
/// `$FS_STD_DIR` / `$FS_STD_CORPUS`, then the file's own directory when the file
/// is part of a std copy, then a std copy next to the nearest ancestor of the
/// file (then of the current directory) that has one: a directory named in
/// [`STD_DIR_NAMES`] or `std-*`. When one ancestor has several, the one with the
/// highest FeatureScript version wins (ties: [`STD_DIR_NAMES`] order).
pub fn detect_std_dir(file: Option<&Path>, cfg: &Config) -> Option<PathBuf> {
    if cfg.no_std {
        return None;
    }
    if let Some(d) = &cfg.std_dir {
        return Some(d.clone());
    }
    for var in ["FS_STD_DIR", "FS_STD_CORPUS"] {
        if let Some(v) = std::env::var_os(var) {
            let d = PathBuf::from(v);
            if is_std_dir(&d) {
                return Some(d);
            }
        }
    }
    let mut starts = Vec::new();
    if let Some(f) = file {
        let abs = std::fs::canonicalize(f).unwrap_or_else(|_| f.to_path_buf());
        if let Some(dir) = abs.parent() {
            if is_std_dir(dir) {
                return Some(dir.to_path_buf());
            }
            starts.push(dir.to_path_buf());
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        starts.push(cwd);
    }
    for start in starts {
        for anc in start.ancestors() {
            let c = std_candidates(anc);
            if c.len() > 1 {
                let best = c.iter().enumerate().max_by_key(|(i, d)| (std_version(d), std::cmp::Reverse(*i))).map(|(_, d)| d.clone());
                return best;
            }
            if let Some(d) = c.into_iter().next() {
                return Some(d);
            }
        }
    }
    None
}

impl Config {
    pub fn load(path: &Path) -> Result<Config, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let cfg: Config = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        for k in cfg.rules.keys() {
            if rule(k).is_none() {
                return Err(format!("{}: unknown rule id `{k}`", path.display()));
            }
        }
        Ok(cfg)
    }

    /// Load [`Config::import_map`] into [`Config::import_map_data`].
    pub fn load_import_map(&mut self) -> Result<(), String> {
        if let (Some(p), None) = (&self.import_map, &self.import_map_data) {
            self.import_map_data = Some(std::sync::Arc::new(fs_analysis::imports::ImportMap::load(p)?));
        }
        Ok(())
    }

    pub fn set(&mut self, id: &str, level: Level) -> Result<(), String> {
        if rule(id).is_none() {
            return Err(format!("unknown rule id `{id}` (see `fscript rules`)"));
        }
        self.rules.insert(id.to_string(), level);
        Ok(())
    }

    fn effective(&self, id: &str, default: Severity) -> Option<Severity> {
        if self.std_module && STD_MODULE_EXEMPT.contains(&id) && !self.rules.contains_key(id) {
            return None;
        }
        match self.rules.get(id) {
            None if fs_analysis::rules::allowed_by_default(id) => None,
            None => Some(default),
            Some(Level::Allow) => None,
            Some(Level::Info) => Some(Severity::Info),
            Some(Level::Warning) => Some(Severity::Warning),
            Some(Level::Error) => Some(Severity::Error),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Diagnostic {
    pub file: String,
    pub rule: String,
    pub severity: Severity,
    pub message: String,
    /// 1-based line/column of the start (columns count bytes).
    pub line: u32,
    pub column: u32,
    pub end_line: u32,
    pub end_column: u32,
    pub byte_start: u32,
    pub byte_end: u32,
    pub category: String,
    /// `doc-derived` | `unverified` | `convention` (the rule's), or
    /// `std-source` when this finding rests on the loaded std library's source.
    pub basis: String,
    /// Official documentation the rule is based on.
    pub doc: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    pub schema: String,
    pub files: usize,
    /// Std-library copies used for import resolution and `--std` checks.
    #[serde(default)]
    pub std_dirs: Vec<String>,
    /// FeatureScript version of each entry of `std_dirs` (null when unknown).
    #[serde(default)]
    pub std_versions: Vec<Option<u64>>,
    pub diagnostics: Vec<Diagnostic>,
    pub summary: Summary,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Summary {
    pub error: usize,
    pub warning: usize,
    pub info: usize,
    /// Deprecated (always 0 since semantic analysis runs on recovered trees);
    /// kept for schema stability.
    pub syntax_only_files: usize,
    /// Files with hard syntax errors whose semantic findings come from the
    /// recovered partial tree (filtered: see `recovered_filter`).
    #[serde(default)]
    pub recovered_files: usize,
}

fn make(file: &str, index: &LineIndex, src_len: usize, id: &str, sev: Severity, span: Span, message: String) -> Diagnostic {
    let info: Option<&RuleInfo> = rule(id);
    let start = span.start.min(src_len as u32);
    let end = span.end.min(src_len as u32).max(start);
    let s = index.line_col(start);
    let e = index.line_col(end);
    Diagnostic {
        file: file.to_string(),
        rule: id.to_string(),
        severity: sev,
        message,
        line: s.line,
        column: s.col,
        end_line: e.line,
        end_column: e.col,
        byte_start: start,
        byte_end: end,
        category: info.map_or("unknown", |r| r.category).to_string(),
        basis: info.map_or("unverified", |r| r.basis.as_str()).to_string(),
        doc: info.map_or("", |r| r.doc).to_string(),
    }
}

/// Lint one source text. Returns the diagnostics and whether the file had
/// hard syntax errors (in which case semantic findings come from the
/// recovered partial tree and are filtered, see [`recovered_filter`]).
pub fn lint_source(file: &str, src: &str, cfg: &Config) -> (Vec<Diagnostic>, bool) {
    let mut loaded;
    let cfg = if cfg.import_map.is_some() && cfg.import_map_data.is_none() {
        loaded = cfg.clone();
        if let Err(e) = loaded.load_import_map() {
            eprintln!("lint: {e}");
        }
        &loaded
    } else {
        cfg
    };
    let index = LineIndex::new(src);
    let parsed = fs_syntax::parse_module_recovering(src);
    let mut out = Vec::new();
    for d in &parsed.diagnostics {
        if let Some(sev) = cfg.effective(d.code, d.severity) {
            out.push(make(file, &index, src.len(), d.code, sev, d.span, d.message.clone()));
        }
    }
    let recovered = parsed.has_hard_errors();
    let opts = Options {
        std_dir: cfg.std_dir.clone(),
        file: Some(PathBuf::from(file)),
        import_map: cfg.import_map_data.clone(),
        ..Options::default()
    };
    let mut findings = fs_analysis::analyze(&parsed.module, &opts);
    if recovered {
        findings = recovered_filter(src, &parsed, findings);
    }
    for f in findings {
        if let Some(sev) = cfg.effective(f.rule, f.severity) {
            let mut d = make(file, &index, src.len(), f.rule, sev, f.span, f.message);
            if let Some(b) = f.basis {
                d.basis = b.to_string();
            }
            out.push(d);
        }
    }
    out.sort_by(|a, b| (a.byte_start, a.byte_end, &a.rule).cmp(&(b.byte_start, b.byte_end, &b.rule)));
    (out, recovered)
}

/// Semantic findings on a file with syntax errors. The recovered tree lacks
/// the statements/items that failed to parse, so:
/// * scope and flow findings inside a top-level item that contains a syntax
///   error are dropped (a declaration there may have been lost);
/// * `unused-private-symbol` is dropped (a lost statement may have used it);
/// * `unknown-identifier` / `unknown-type` are dropped for names the source
///   text declares somewhere (a lost item may have declared them).
/// Everything else (feature/UI, bound specs, calls, definition maps, ...) is kept.
pub fn recovered_filter(src: &str, parsed: &fs_syntax::ParseOutput, findings: Vec<fs_analysis::Finding>) -> Vec<fs_analysis::Finding> {
    let errors: Vec<u32> = parsed.diagnostics.iter().filter(|d| d.is_hard_error()).map(|d| d.span.start).collect();
    let bad_items: Vec<Span> = parsed
        .module
        .items
        .iter()
        .map(|i| i.span)
        .filter(|sp| errors.iter().any(|e| *e >= sp.start && *e <= sp.end))
        .collect();
    let declared = declared_names(src);
    findings
        .into_iter()
        .filter(|f| {
            let cat = rule(f.rule).map_or("", |r| r.category);
            if matches!(f.rule, "unused-private-symbol" | "unused-declaration") {
                return false;
            }
            if matches!(f.rule, "unknown-identifier" | "unknown-type") {
                // "Variable NAME not found." (Onshape wording) or "unknown type `NAME`".
                let name = match f.message.strip_prefix("Variable ") {
                    Some(rest) => rest.split(' ').next().unwrap_or(""),
                    None => f.message.split('`').nth(1).unwrap_or(""),
                };
                if declared.contains(name) {
                    return false;
                }
            }
            let in_bad = bad_items.iter().any(|sp| f.span.start >= sp.start && f.span.end <= sp.end);
            !(in_bad && matches!(cat, "scope" | "flow"))
        })
        .collect()
}

/// Names following a declaring keyword anywhere in the text (token-level scan).
fn declared_names(src: &str) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    let (tokens, _) = fs_syntax::lexer::Lexer::new(src).tokenize_with_diagnostics();
    let mut prev_decl = false;
    for t in tokens {
        let Some(text) = src.get(t.span.start as usize..t.span.end as usize) else { continue };
        if prev_decl && text.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') {
            out.insert(text.to_string());
        }
        prev_decl = matches!(text, "function" | "predicate" | "const" | "var" | "enum" | "type");
    }
    out
}

pub fn lint_files(files: &[PathBuf], cfg: &Config) -> std::io::Result<Report> {
    let mut diagnostics = Vec::new();
    let mut summary = Summary::default();
    let mut std_dirs: Vec<String> = Vec::new();
    let mut std_versions: Vec<Option<u64>> = Vec::new();
    let mut cfg = cfg.clone();
    if let Err(e) = cfg.load_import_map() {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, e));
    }
    let cfg = &cfg;
    for f in files {
        let src = std::fs::read_to_string(f)?;
        let mut file_cfg = cfg.clone();
        file_cfg.std_dir = detect_std_dir(Some(f), cfg);
        file_cfg.std_module = match (&file_cfg.std_dir, std::fs::canonicalize(f).ok().as_deref().and_then(Path::parent)) {
            (Some(d), Some(parent)) => std::fs::canonicalize(d).is_ok_and(|d| d == parent),
            _ => false,
        };
        if let Some(d) = &file_cfg.std_dir {
            let d = d.display().to_string();
            if !std_dirs.contains(&d) {
                std_versions.push(std_version(Path::new(&d)));
                std_dirs.push(d);
            }
        }
        let (d, recovered) = lint_source(&f.display().to_string(), &src, &file_cfg);
        if recovered {
            summary.recovered_files += 1;
        }
        diagnostics.extend(d);
    }
    for d in &diagnostics {
        match d.severity {
            Severity::Error => summary.error += 1,
            Severity::Warning => summary.warning += 1,
            Severity::Info => summary.info += 1,
        }
    }
    Ok(Report {
        schema: SCHEMA.into(),
        files: files.len(),
        std_dirs,
        std_versions,
        diagnostics,
        summary,
    })
}

/// `file:line:col: severity[rule]: message`, source line, caret, doc link.
pub fn render_text(report: &Report, sources: &dyn Fn(&str) -> Option<String>) -> String {
    let mut s = String::new();
    for d in &report.diagnostics {
        s.push_str(&format!("{}:{}:{}: {}[{}]: {}\n", d.file, d.line, d.column, d.severity.as_str(), d.rule, d.message));
        if let Some(src) = sources(&d.file) {
            if let Some(line) = src.lines().nth(d.line as usize - 1) {
                let width = if d.end_line == d.line { (d.end_column.saturating_sub(d.column)).max(1) } else { 1 } as usize;
                let width = width.min(line.len().saturating_sub(d.column as usize - 1).max(1));
                s.push_str(&format!("  {line}\n  {}{}\n", " ".repeat(d.column as usize - 1), "^".repeat(width)));
            }
        }
        if !d.doc.is_empty() {
            s.push_str(&format!("  = {} ({})\n", d.doc, d.basis));
        }
    }
    if report.std_dirs.is_empty() {
        s.push_str("std library: none found (imports resolved from the documentation index; interpreter typechecks off)\n");
    } else {
        let libs: Vec<String> = report
            .std_dirs
            .iter()
            .enumerate()
            .map(|(i, d)| match report.std_versions.get(i).copied().flatten() {
                Some(v) => format!("{d} (FeatureScript {v})"),
                None => d.clone(),
            })
            .collect();
        s.push_str(&format!("std library: {}\n", libs.join(", ")));
    }
    s.push_str(&format!(
        "{} file(s): {} error(s), {} warning(s), {} info{}\n",
        report.files,
        report.summary.error,
        report.summary.warning,
        report.summary.info,
        if report.summary.recovered_files > 0 {
            format!(" ({} file(s) had syntax errors; their semantic findings come from the recovered tree, filtered near the errors)", report.summary.recovered_files)
        } else {
            String::new()
        }
    ));
    s
}
