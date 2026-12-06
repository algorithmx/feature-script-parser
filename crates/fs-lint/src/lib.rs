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

    pub fn set(&mut self, id: &str, level: Level) -> Result<(), String> {
        if rule(id).is_none() {
            return Err(format!("unknown rule id `{id}` (see `fscript rules`)"));
        }
        self.rules.insert(id.to_string(), level);
        Ok(())
    }

    fn effective(&self, id: &str, default: Severity) -> Option<Severity> {
        match self.rules.get(id) {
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
    /// `doc-derived` | `unverified` | `convention`
    pub basis: String,
    /// Official documentation the rule is based on.
    pub doc: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    pub schema: String,
    pub files: usize,
    pub diagnostics: Vec<Diagnostic>,
    pub summary: Summary,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Summary {
    pub error: usize,
    pub warning: usize,
    pub info: usize,
    /// Files whose analysis was limited to syntax because of hard syntax errors.
    pub syntax_only_files: usize,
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

/// Lint one source text. Returns the diagnostics and whether analysis was
/// limited to syntax (hard syntax errors make the partial tree unreliable
/// for scope analysis).
pub fn lint_source(file: &str, src: &str, cfg: &Config) -> (Vec<Diagnostic>, bool) {
    let index = LineIndex::new(src);
    let parsed = fs_syntax::parse_module_recovering(src);
    let mut out = Vec::new();
    for d in &parsed.diagnostics {
        if let Some(sev) = cfg.effective(d.code, d.severity) {
            out.push(make(file, &index, src.len(), d.code, sev, d.span, d.message.clone()));
        }
    }
    let syntax_only = parsed.has_hard_errors();
    if !syntax_only {
        let opts = Options {
            std_dir: cfg.std_dir.clone(),
        };
        for f in fs_analysis::analyze(&parsed.module, &opts) {
            if let Some(sev) = cfg.effective(f.rule, f.severity) {
                out.push(make(file, &index, src.len(), f.rule, sev, f.span, f.message));
            }
        }
    }
    out.sort_by(|a, b| (a.byte_start, a.byte_end, &a.rule).cmp(&(b.byte_start, b.byte_end, &b.rule)));
    (out, syntax_only)
}

pub fn lint_files(files: &[PathBuf], cfg: &Config) -> std::io::Result<Report> {
    let mut diagnostics = Vec::new();
    let mut summary = Summary::default();
    for f in files {
        let src = std::fs::read_to_string(f)?;
        let (d, syntax_only) = lint_source(&f.display().to_string(), &src, cfg);
        if syntax_only {
            summary.syntax_only_files += 1;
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
    s.push_str(&format!(
        "{} file(s): {} error(s), {} warning(s), {} info{}\n",
        report.files,
        report.summary.error,
        report.summary.warning,
        report.summary.info,
        if report.summary.syntax_only_files > 0 {
            format!(" ({} file(s) had syntax errors; semantic analysis skipped for them)", report.summary.syntax_only_files)
        } else {
            String::new()
        }
    ));
    s
}
