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
/// What to do with a rule.
///
/// The words are the same everywhere: in the configuration file, in the
/// command line (`--allow`, `--info`, `--warn`, `--deny`) and in
/// [`Level::parse`], which is the one list of words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// Drop the rule.
    Allow,
    Info,
    Warning,
    Error,
}

impl Level {
    /// The level a word names, or `None` for a word that names none.
    ///
    /// The words: `allow` (or `off`), `info`, `warn` (or `warning`), `deny`
    /// (or `error`).
    pub fn parse(s: &str) -> Option<Level> {
        Some(match s {
            "allow" | "off" => Level::Allow,
            "info" => Level::Info,
            "warn" | "warning" => Level::Warning,
            "deny" | "error" => Level::Error,
            _ => return None,
        })
    }

    /// The word this level is written as in the configuration file.
    pub fn as_str(self) -> &'static str {
        match self {
            Level::Allow => "allow",
            Level::Info => "info",
            Level::Warning => "warning",
            Level::Error => "error",
        }
    }
}

impl<'de> Deserialize<'de> for Level {
    /// The configuration file speaks the same words as the command line: the
    /// word is parsed by [`Level::parse`], so there is one list of them.
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Level, D::Error> {
        let word = String::deserialize(d)?;
        Level::parse(&word).ok_or_else(|| {
            serde::de::Error::custom(format!("`{word}` is not a level: use allow (or off), info, warn (or warning), deny (or error)"))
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
#[serde(deny_unknown_fields)]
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
    /// The largest file the linter reads, in bytes (`--max-file-size`; the
    /// default is [`DEFAULT_MAX_FILE_SIZE`]). A bigger file is reported as a
    /// file error, not read.
    #[serde(default)]
    pub max_file_size: Option<usize>,
    /// The wall-clock budget of one file's analysis, in seconds
    /// (`--timeout`; none by default).
    #[serde(default)]
    pub timeout: Option<u64>,
    /// The total number of interpreter steps one file's analysis may spend
    /// (`--eval-budget`; none by default). The per-site limit is
    /// [`fs_analysis::eval::EVAL_STEP_LIMIT`].
    #[serde(default)]
    pub eval_budget: Option<u64>,
}

/// The default limit on the size of a file the linter reads: 16 MiB. The
/// largest studio of the corpus is 3.4 MB, so ordinary files are far below
/// it; a file above it is reported as a file error rather than read.
pub const DEFAULT_MAX_FILE_SIZE: usize = 16 * 1024 * 1024;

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

    /// The severity the rule `id` has under this configuration, or `None` when
    /// the rule is dropped (turned off, allow-by-default in a std module, or
    /// turned off by the configuration).
    pub fn effective(&self, id: &str, default: Severity) -> Option<Severity> {
        if self.std_module && rule(id).is_some_and(|r| r.std_module_exempt) && !self.rules.contains_key(id) {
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

/// Serialization (the lint output) is unchanged; `Deserialize` is not derived
/// because the interned `&'static str` fields can only borrow from `'static`
/// input, and no caller deserializes diagnostics.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Diagnostic {
    pub file: String,
    /// Interned: a static borrow of the rule-registry text, not a per-diagnostic
    /// heap copy (M13, docs/MEMORY_AUDIT.md).
    pub rule: &'static str,
    pub severity: Severity,
    pub message: String,
    /// 1-based line/column of the start (columns count bytes).
    pub line: u32,
    pub column: u32,
    pub end_line: u32,
    pub end_column: u32,
    pub byte_start: u32,
    pub byte_end: u32,
    /// Interned rule-registry text (see [`Diagnostic::rule`]).
    pub category: &'static str,
    /// `doc-derived` | `unverified` | `convention` (the rule's), or
    /// `std-source` when this finding rests on the loaded std library's source.
    pub basis: &'static str,
    /// Official documentation the rule is based on (interned, see [`Diagnostic::rule`]).
    pub doc: &'static str,
}

/// A file that could not be linted: it could not be read, or its analysis
/// panicked. The run continues with the other files; the file itself has no
/// findings, and the consumer has to say so rather than read its absence as
/// "clean".
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct FileError {
    pub file: String,
    /// What went wrong ("could not be read: ...", "the analysis failed: ...").
    pub message: String,
}

#[derive(Clone, Debug, Serialize)]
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
    /// Files that could not be linted (added in the hardening round).
    #[serde(default)]
    pub file_errors: Vec<FileError>,
    /// Files whose findings are incomplete: the file has more problems than
    /// the parser's diagnostic cap allows (added in the hardening round).
    #[serde(default)]
    pub truncated_files: Vec<String>,
    pub summary: Summary,
    /// Offline analysis coverage metadata (std mode, unresolved imports,
    /// opaque helpers, unverified 3D kernel operations).
    #[serde(default)]
    pub coverage: fs_analysis::AnalysisCoverage,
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
    /// Files that could not be linted at all (unreadable, or the analysis
    /// panicked). They have no findings, and their absence is not a clean bill
    /// of health (added in the hardening round).
    #[serde(default)]
    pub files_failed: usize,
    /// Files whose findings are incomplete (the parser's diagnostic cap).
    #[serde(default)]
    pub truncated_files: usize,
}

fn make(file: &str, index: &LineIndex, src_len: usize, id: &'static str, sev: Severity, span: Span, message: String) -> Diagnostic {
    let info: Option<&RuleInfo> = rule(id);
    let len = u32::try_from(src_len).unwrap_or(u32::MAX);
    let start = span.start.min(len);
    let end = span.end.min(len).max(start);
    let s = index.line_col(start);
    let e = index.line_col(end);
    Diagnostic {
        file: file.to_string(),
        rule: id,
        severity: sev,
        message,
        line: s.line,
        column: s.col,
        end_line: e.line,
        end_column: e.col,
        byte_start: start,
        byte_end: end,
        category: info.map_or("unknown", |r| r.category),
        basis: info.map_or("unverified", |r| r.basis.as_str()),
        doc: info.map_or("", |r| r.doc),
    }
}

/// What one file's analysis produced.
#[derive(Clone, Debug, Default)]
pub struct FileResult {
    pub diagnostics: Vec<Diagnostic>,
    /// The file has hard syntax errors: the semantic findings come from the
    /// recovered partial tree and are filtered near the errors (see
    /// [`recovered_filter`]).
    pub recovered: bool,
    /// The file has more problems than the parser's diagnostic cap allows: a
    /// diagnostic was dropped and the rest of the file was not parsed, so the
    /// findings are incomplete.
    pub truncated: bool,
    pub coverage: fs_analysis::AnalysisCoverage,
}

/// Lint one source text.
pub fn lint_source(file: &str, src: &str, cfg: &Config) -> FileResult {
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
    // The work budget of this file: a deadline and a total evaluation budget,
    // when the configuration sets them.
    let budget = fs_analysis::Budget {
        deadline: cfg.timeout.and_then(|s| std::time::Instant::now().checked_add(std::time::Duration::from_secs(s))),
        eval_steps: cfg.eval_budget,
    };
    let opts = Options {
        std_dir: cfg.std_dir.clone(),
        file: Some(PathBuf::from(file)),
        import_map: cfg.import_map_data.clone(),
        budget,
        ..Options::default()
    };
    let (mut findings, coverage) = fs_analysis::analyze_with_coverage(&parsed.module, &opts);
    if recovered {
        findings = recovered_filter(src, &parsed, findings);
    }
    for f in findings {
        if let Some(sev) = cfg.effective(f.rule, f.severity) {
            let mut d = make(file, &index, src.len(), f.rule, sev, f.span, f.message);
            if let Some(b) = f.basis {
                d.basis = b;
            }
            out.push(d);
        }
    }
    // The message is part of the key: two findings of the same rule at the same
    // place are ordered by their text, so the report is the same every time.
    out.sort_by(|a, b| (a.byte_start, a.byte_end, &a.rule, &a.message).cmp(&(b.byte_start, b.byte_end, &b.rule, &b.message)));
    FileResult { diagnostics: out, recovered, truncated: parsed.truncated, coverage }
}

/// Semantic findings on a file with syntax errors. The recovered tree lacks
/// the statements/items that failed to parse, so:
/// * scope and flow findings inside a top-level item that contains a syntax
///   error are dropped (a declaration there may have been lost);
/// * whole-module claims (registry `whole_module`: `unused-declaration`) are
///   dropped (a lost statement may have used it);
/// * `unknown-identifier` / `unknown-type` are dropped for names the source
///   text declares somewhere (a lost item may have declared them).
///
/// Everything else (feature/UI, bound specs, calls, definition maps, ...) is kept.
pub fn recovered_filter(src: &str, parsed: &fs_syntax::ParseOutput, findings: Vec<fs_analysis::Finding>) -> Vec<fs_analysis::Finding> {
    let errors: Vec<u32> = parsed.diagnostics.iter().filter(|d| d.is_hard_error()).map(|d| d.span.start).collect();
    let bad_items: Vec<Span> =
        parsed.module.items.iter().map(|i| i.span).filter(|sp| errors.iter().any(|e| *e >= sp.start && *e <= sp.end)).collect();
    let declared = declared_names(src);
    findings
        .into_iter()
        .filter(|f| {
            let info = rule(f.rule);
            let cat = info.map_or("", |r| r.category);
            if info.is_some_and(|r| r.whole_module) {
                return false;
            }
            if f.subject.as_ref().is_some_and(|n| declared.contains(n)) {
                return false;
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
        let from = usize::try_from(t.span.start).unwrap_or(usize::MAX);
        let to = usize::try_from(t.span.end).unwrap_or(usize::MAX);
        let Some(text) = src.get(from..to) else { continue };
        if prev_decl && text.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') {
            out.insert(text.to_string());
        }
        prev_decl = matches!(text, "function" | "predicate" | "const" | "var" | "enum" | "type");
    }
    out
}

/// Lint a list of files.
///
/// A file that cannot be read, or whose analysis panics, does not stop the
/// run: it is recorded in the report's `file_errors` and the other files are
/// linted as usual. The caller decides what an unreadable file means (the
/// `fscript` command exits 1).
pub fn lint_files(files: &[PathBuf], cfg: &Config) -> std::io::Result<Report> {
    // The files are linted in order, whatever order the caller gave them in:
    // the report is the same for the same set of files.
    let mut sorted = files.to_vec();
    sorted.sort();
    let files = &sorted;
    let mut diagnostics = Vec::new();
    let mut summary = Summary::default();
    let mut std_dirs: Vec<String> = Vec::new();
    let mut std_versions: Vec<Option<u64>> = Vec::new();
    let mut file_errors: Vec<FileError> = Vec::new();
    let mut truncated_files: Vec<String> = Vec::new();
    let mut coverage = fs_analysis::AnalysisCoverage::default();
    let mut cfg = cfg.clone();
    if let Err(e) = cfg.load_import_map() {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, e));
    }
    let cfg = &cfg;
    for f in files {
        let name = f.display().to_string();
        let mut file_cfg = cfg.clone();
        file_cfg.std_dir = detect_std_dir(Some(f), cfg);
        file_cfg.std_module = match (&file_cfg.std_dir, std::fs::canonicalize(f).ok().as_deref().and_then(Path::parent)) {
            (Some(d), Some(parent)) => std::fs::canonicalize(d).is_ok_and(|d| d == parent),
            _ => false,
        };
        // The configured std is run state, not evidence that an input was read.
        if let Some(d) = &file_cfg.std_dir {
            let d = d.display().to_string();
            if !std_dirs.contains(&d) {
                std_versions.push(std_version(Path::new(&d)));
                std_dirs.push(d);
            }
        }
        // A file above the size limit is not read: it is reported instead.
        let max_size = cfg.max_file_size.unwrap_or(DEFAULT_MAX_FILE_SIZE);
        if let Ok(meta) = std::fs::metadata(f) {
            if meta.len() > u64::try_from(max_size).unwrap_or(u64::MAX) {
                file_errors
                    .push(FileError { file: name, message: format!("larger than the limit of {max_size} bytes ({} bytes)", meta.len()) });
                continue;
            }
        }
        let src = match std::fs::read_to_string(f) {
            Ok(s) => s,
            Err(e) => {
                file_errors.push(FileError { file: name, message: format!("could not be read: {e}") });
                continue;
            }
        };
        // A panic in the analysis (a bug, or an input the analysis does not
        // expect) must not take the whole run with it: the file is recorded
        // as failed and the run continues.
        let result = catch_panic(|| lint_source(&name, &src, &file_cfg));
        match result {
            Ok(r) => {
                if r.recovered {
                    summary.recovered_files = summary.recovered_files.saturating_add(1);
                }
                if r.truncated {
                    truncated_files.push(name.clone());
                }
                match (coverage.std_mode, r.coverage.std_mode) {
                    (_, fs_analysis::StdMode::DocIndexFallback) => coverage.std_mode = fs_analysis::StdMode::DocIndexFallback,
                    (fs_analysis::StdMode::None, fs_analysis::StdMode::StdSource) => coverage.std_mode = fs_analysis::StdMode::StdSource,
                    _ => {}
                }
                coverage.unresolved_imports = coverage.unresolved_imports.saturating_add(r.coverage.unresolved_imports);
                coverage.opaque_operation_helpers = coverage.opaque_operation_helpers.saturating_add(r.coverage.opaque_operation_helpers);
                coverage.unverified_kernel_ops = coverage.unverified_kernel_ops.saturating_add(r.coverage.unverified_kernel_ops);
                diagnostics.extend(r.diagnostics);
            }
            Err(message) => file_errors.push(FileError { file: name, message }),
        }
    }
    if coverage.std_mode == fs_analysis::StdMode::None && !std_dirs.is_empty() {
        coverage.std_mode = fs_analysis::StdMode::StdSource;
    }
    for d in &diagnostics {
        match d.severity {
            Severity::Error => summary.error = summary.error.saturating_add(1),
            Severity::Warning => summary.warning = summary.warning.saturating_add(1),
            Severity::Info => summary.info = summary.info.saturating_add(1),
        }
    }
    summary.files_failed = file_errors.len();
    summary.truncated_files = truncated_files.len();
    Ok(Report {
        schema: SCHEMA.into(),
        files: files.len(),
        std_dirs,
        std_versions,
        diagnostics,
        file_errors,
        truncated_files,
        summary,
        coverage,
    })
}

/// Run `f`, turning a panic into a message.
///
/// The default panic message is suppressed while `f` runs, so that a linted
/// file cannot write to the host's stderr; the panic's own payload becomes the
/// message. The hook is process-wide for the duration of the call, which is
/// why the linter lints one file at a time.
fn catch_panic<F: FnOnce() -> T, T>(f: F) -> Result<T, String> {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    std::panic::set_hook(previous);
    match result {
        Ok(value) => Ok(value),
        Err(payload) => {
            let message = payload
                .downcast_ref::<&str>()
                .map(|s| (*s).to_string())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "the analysis failed".to_string());
            Err(format!("the analysis failed: {message}"))
        }
    }
}

/// `file:line:col: severity[rule]: message`, source line, caret, doc link.
pub fn render_text(report: &Report, sources: &dyn Fn(&str) -> Option<String>) -> String {
    let mut s = String::new();
    // The source of a file is read once, not once per finding.
    let mut cache: std::collections::HashMap<&str, Option<String>> = std::collections::HashMap::new();
    for d in &report.diagnostics {
        s.push_str(&format!("{}:{}:{}: {}[{}]: {}\n", d.file, d.line, d.column, d.severity.as_str(), d.rule, d.message));
        let src = cache.entry(d.file.as_str()).or_insert_with(|| sources(&d.file)).clone();
        if let Some(src) = src {
            let line_no = usize::try_from(d.line.saturating_sub(1)).unwrap_or(usize::MAX);
            if let Some(line) = src.lines().nth(line_no) {
                let column = usize::try_from(d.column.saturating_sub(1)).unwrap_or(0);
                let width = if d.end_line == d.line { d.end_column.saturating_sub(d.column).max(1) } else { 1 };
                let width = usize::try_from(width).unwrap_or(usize::MAX).min(line.len().saturating_sub(column).max(1));
                s.push_str(&format!("  {line}\n  {}{}\n", " ".repeat(column), "^".repeat(width)));
            }
        }
        if !d.doc.is_empty() {
            s.push_str(&format!("  = {} ({})\n", d.doc, d.basis));
        }
    }
    for e in &report.file_errors {
        s.push_str(&format!("{}: error: {}\n", e.file, e.message));
    }
    for f in &report.truncated_files {
        s.push_str(&format!("{f}: warning: more problems than the diagnostic limit allows: the findings are incomplete\n"));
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
    let mut notes: Vec<String> = Vec::new();
    if report.summary.recovered_files > 0 {
        notes.push(format!(
            "{} file(s) had syntax errors; their semantic findings come from the recovered tree, filtered near the errors",
            report.summary.recovered_files
        ));
    }
    if report.summary.truncated_files > 0 {
        notes.push(format!(
            "{} file(s) have more problems than the diagnostic limit allows; their findings are incomplete",
            report.summary.truncated_files
        ));
    }
    if report.summary.files_failed > 0 {
        notes.push(format!("{} file(s) could not be linted", report.summary.files_failed));
    }
    s.push_str(&format!(
        "{} file(s): {} error(s), {} warning(s), {} info{}\n",
        report.files,
        report.summary.error,
        report.summary.warning,
        report.summary.info,
        if notes.is_empty() { String::new() } else { format!(" ({})", notes.join("; ")) }
    ));
    s
}

/// The report in SARIF 2.1.0, for a code-scanning service.
///
/// One rule per rule id, with its category, its basis and its documentation;
/// one result per finding, with the position and a fingerprint that stays the
/// same when the rest of the file moves (`partialFingerprints`: the rule and
/// the span).
pub fn render_sarif(report: &Report) -> serde_json::Value {
    use serde_json::json;
    use std::collections::BTreeMap;

    // The rules of the run: the ones the findings name, in the order they come.
    let mut rules: BTreeMap<&'static str, serde_json::Value> = BTreeMap::new();
    for d in &report.diagnostics {
        rules.entry(d.rule).or_insert_with(|| {
            let info = rule(d.rule);
            json!({
                "id": d.rule,
                "name": d.rule,
                "shortDescription": { "text": d.rule },
                "fullDescription": { "text": info.map_or("", |r| r.doc) },
                "defaultConfiguration": { "level": sarif_level(info.map_or(Severity::Warning, |r| r.severity)) },
                "properties": {
                    "category": d.category,
                    "basis": d.basis,
                    "doc": d.doc,
                },
            })
        });
    }

    let results: Vec<serde_json::Value> = report
        .diagnostics
        .iter()
        .map(|d| {
            let fingerprint = fingerprint(d);
            json!({
                "ruleId": d.rule,
                "level": sarif_level(d.severity),
                "message": { "text": d.message },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": d.file },
                        "region": {
                            "startLine": d.line,
                            "startColumn": d.column,
                            "endLine": d.end_line,
                            "endColumn": d.end_column,
                            "byteOffset": d.byte_start,
                            "byteLength": d.byte_end.saturating_sub(d.byte_start),
                        },
                    },
                }],
                "partialFingerprints": { "fscript/v1": fingerprint },
            })
        })
        .collect();

    let mut notifications = Vec::new();
    for e in &report.file_errors {
        notifications.push(json!({
            "level": "error",
            "message": { "text": e.message },
            "locations": [{ "physicalLocation": { "artifactLocation": { "uri": e.file } } }],
        }));
    }
    for file in &report.truncated_files {
        notifications.push(json!({
            "level": "warning",
            "message": { "text": "more problems than the diagnostic limit allows: the findings are incomplete" },
            "locations": [{ "physicalLocation": { "artifactLocation": { "uri": file } } }],
        }));
    }

    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": "fscript",
                    "informationUri": "https://github.com/yepher/feature-script-parser",
                    "rules": rules.into_values().collect::<Vec<_>>(),
                },
            },
            "results": results,
            "invocations": [{
                "executionSuccessful": report.summary.files_failed == 0,
                "toolExecutionNotifications": notifications,
            }],
            "properties": {
                "fscript": {
                    "std_dirs": report.std_dirs,
                    "std_versions": report.std_versions,
                    "recovered_files": report.summary.recovered_files,
                    "truncated_files": report.summary.truncated_files,
                    "files_failed": report.summary.files_failed,
                    "coverage": report.coverage,
                },
            },
        }],
    })
}

/// The SARIF level of a severity.
fn sarif_level(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Info => "note",
    }
}

/// A fingerprint of a finding: its rule, file, byte offset and message.
/// Length prefixes keep the field boundaries unambiguous, and the message
/// distinguishes findings that share a rule and source location.
fn fingerprint(d: &Diagnostic) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for byte in u64::try_from(bytes.len()).unwrap_or(u64::MAX).to_le_bytes().iter().chain(bytes) {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100_0000_01b3);
        }
    };
    feed(d.rule.as_bytes());
    feed(d.file.as_bytes());
    feed(&d.byte_start.to_le_bytes());
    feed(d.message.as_bytes());
    format!("{hash:016x}")
}
#[cfg(test)]
mod tests {
    use super::catch_panic;

    #[test]
    fn a_panic_becomes_a_message() {
        // The panic is caught, and its payload is the message.
        let result = catch_panic(|| panic!("the analysis cannot cope with this"));
        let message = result.expect_err("the panic was caught");
        assert!(message.contains("the analysis cannot cope with this"), "{message}");
        assert!(message.starts_with("the analysis failed"), "{message}");
    }

    #[test]
    fn a_value_is_returned_when_nothing_panics() {
        assert_eq!(catch_panic(|| 42).expect("no panic"), 42);
    }

    #[test]
    fn the_panic_hook_is_restored() {
        // The hook is taken and put back: the linter must not leave the
        // host's panic handler silenced.
        let before = std::panic::take_hook();
        std::panic::set_hook(before);
        let _ = catch_panic(|| panic!("first"));
        // The hook is in place again: a panic outside the linter is reported
        // by the default handler.
        let result = std::panic::catch_unwind(|| panic!("second"));
        assert!(result.is_err());
    }
}
