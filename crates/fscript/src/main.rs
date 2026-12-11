//! `fscript` — command-line front end for the FeatureScript parser.
//!
//! ```text
//! fscript check <path>... [--format text|json]   parse files / directories, report the errors
//! fscript lint <path>... [--format text|json] [--config f.json] [--allow r] [--warn r] [--deny r] [--std dir]
//! fscript rules [--markdown | --json]  list lint rules with their doc sources and Onshape evidence
//! fscript dump <file> [--json]     print the AST
//! fscript tokens <file>            print the token stream
//! fscript stats <path>...          summarize declarations across files
//! fscript eval --std <dir> [-m module.fs] <expr>   evaluate an expression against the std library
//! fscript std-check --std <dir> [--verbose]        load the std library, evaluate every constant
//! ```
//!
//! Exit status: 0 when nothing was found, 1 when a command found something
//! (an error-severity diagnostic), 2 for a usage or I/O error.

use fs_syntax::ast::{ItemKind, Module};
use fs_syntax::lexer::Lexer;
use fs_syntax::{parse_module, Severity};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    // Piping into `head` closes stdout early; that is not an error worth a panic.
    #[cfg(unix)]
    unsafe {
        extern "C" {
            fn signal(sig: i32, handler: usize) -> usize;
        }
        signal(13 /* SIGPIPE */, 0 /* SIG_DFL */);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let rest = args.get(1..).unwrap_or_default();
    let result = match cmd.as_str() {
        "check" => check(rest),
        "lint" => lint(rest),
        "rules" => rules(rest),
        "dump" => dump(rest),
        "tokens" => tokens(rest),
        "stats" => stats(rest),
        "eval" => eval(rest),
        "std-check" => std_check(rest),
        "-V" | "--version" => {
            println!("fscript {}", env!("CARGO_PKG_VERSION"));
            Ok(true)
        }
        "-h" | "--help" | "help" => {
            println!("{USAGE}");
            Ok(true)
        }
        other => {
            eprintln!("unknown command `{other}`\n{USAGE}");
            Err(usage(format!("unknown command `{other}`")))
        }
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}

const USAGE: &str = "usage:
  fscript check <path>... [--format text|json] [--config <file.json>]
               [--allow <rule>] [--info <rule>] [--warn <rule>] [--deny <rule>]
               parse files/directories and report the syntax diagnostics (exit 1 if any error)
  fscript lint <path>... [--format text|json|sarif] [--config <file.json>]
               [--allow <rule>] [--info <rule>] [--warn <rule>] [--deny <rule>] [--std <dir> | --no-std]
               [--import-map <map.json>] [--max-warnings <n>]
                                   lint files (exit 1 if any error-severity diagnostic)
  fscript rules [--markdown | --json]
                                   list rule ids, default severity, basis, official doc source and
                                   Onshape evidence (--json adds the behaviour flags of each rule)
  fscript dump <file> [--json]     print the AST (Rust Debug, or JSON with --json)
  fscript tokens <file>            print the token stream
  fscript stats <path>...          count declarations across files
  fscript eval --std <dir> [-m <module.fs>] <expr>
                                   evaluate <expr> in a std-library module's scope (default geometry.fs)
  fscript std-check --std <dir> [--verbose]
                                   load the whole std library and evaluate every top-level constant
  fscript --version                print the version
  fscript <command> --help         what a command does";

/// What `fscript check --format json` prints. The schema is stable: within
/// `fs-check/1`, fields are only ever added, never renamed or removed.
const CHECK_SCHEMA: &str = "fs-check/1";

/// A usage error: the exit status is 2, not 1 (which means "findings").
fn usage(msg: impl Into<String>) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidInput, msg.into())
}

/// A report that could not be written. The exit status is 2: the command did
/// not do its work, so it must not look like a run with no findings.
fn serialization_failed(e: serde_json::Error) -> std::io::Error {
    std::io::Error::other(format!("the report could not be written: {e}"))
}

/// Directory names never walked into: the version control's own directory, the
/// build output, and the dependency trees. They hold no FeatureScript.
const SKIP_DIRS: &[&str] = &[".git", "target", "node_modules", ".cargo", "__pycache__"];

/// How deep a directory tree is walked. A tree deeper than this is a symlink
/// loop or a mistake; the walk stops rather than following it.
const MAX_WALK_DEPTH: usize = 64;

/// Expand files and directories into a sorted list of `.fs` files.
fn collect_files(paths: &[String]) -> std::io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for p in paths {
        let path = Path::new(p);
        if path.is_dir() {
            walk_dir(path, 0, &mut seen, &mut out)?;
        } else {
            out.push(path.to_path_buf());
        }
    }
    out.sort();
    Ok(out)
}

/// Walk a directory tree for `.fs` files.
///
/// A symbolic link to a directory is followed (a tree of links is a normal
/// way to keep a corpus in one place), but a directory that was already
/// walked is skipped: a link that points at an ancestor of itself would
/// otherwise make the walk never end, and a file that is reachable twice is
/// linted once.
fn walk_dir(dir: &Path, depth: usize, seen: &mut std::collections::HashSet<PathBuf>, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    if depth >= MAX_WALK_DEPTH {
        eprintln!("fscript: {} is deeper than {MAX_WALK_DEPTH} levels; not walked", dir.display());
        return Ok(());
    }
    let canonical = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    if !seen.insert(canonical) {
        return Ok(());
    }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            if !SKIP_DIRS.contains(&entry.file_name().to_string_lossy().as_ref()) {
                walk_dir(&path, depth.saturating_add(1), seen, out)?;
            }
        } else if path.extension().is_some_and(|e| e == "fs") {
            out.push(path);
        }
    }
    Ok(())
}

fn read(path: &Path) -> std::io::Result<String> {
    std::fs::read_to_string(path)
}

/// One error-severity syntax diagnostic, in the shape `fscript check
/// --format json` prints.
#[derive(serde::Serialize)]
struct CheckDiagnostic {
    file: String,
    rule: &'static str,
    severity: &'static str,
    message: String,
    line: u32,
    column: u32,
    end_line: u32,
    end_column: u32,
    byte_start: u32,
    byte_end: u32,
}

/// The report `fscript check --format json` prints.
#[derive(serde::Serialize)]
struct CheckReport {
    schema: &'static str,
    files: usize,
    diagnostics: Vec<CheckDiagnostic>,
    /// Files that could not be read: they have no findings, and their absence
    /// is not a clean bill of health.
    file_errors: Vec<CheckFileError>,
    /// Files whose findings are incomplete (more problems than the parser's
    /// diagnostic cap allows).
    truncated_files: Vec<String>,
    summary: CheckSummary,
}

/// A file that could not be checked.
#[derive(serde::Serialize)]
struct CheckFileError {
    file: String,
    message: String,
}

#[derive(serde::Serialize)]
struct CheckSummary {
    error: usize,
    warning: usize,
    info: usize,
    files_with_errors: usize,
    files_failed: usize,
    truncated_files: usize,
}

/// Parse the files and report the syntax diagnostics: the hard parse errors and
/// the conformance errors (a missing header, the `✨` version placeholder, an
/// undocumented escape, a reserved word, a bare `throw`, a `@name` without a
/// call, a `new` of something else than a box, a parenthesized assignment
/// target, an operator that cannot be overloaded).
///
/// The rules are configured the way `lint` configures them (`--config`,
/// `--allow`, `--info`, `--warn`, `--deny`): a rule that is turned off is not
/// reported, and a rule that is turned down is reported at the level it was
/// given. The exit status is 1 when there is an error.
fn check(args: &[String]) -> std::io::Result<bool> {
    use fs_lint::{Config, Level};
    let mut json = false;
    let mut paths = Vec::new();
    let mut cfg = Config::default();
    let mut overrides: Vec<(String, Level)> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = args.get(i).map(String::as_str).unwrap_or_default();
        let mut value = || {
            i = i.saturating_add(1);
            args.get(i).cloned()
        };
        match a {
            "--format" => {
                let Some(value) = value() else { return Err(usage("check: --format needs a value")) };
                match value.as_str() {
                    "json" => json = true,
                    "text" => json = false,
                    other => return Err(usage(format!("check: --format expects text|json, got {other:?}"))),
                }
            }
            "--json" => json = true,
            "--config" => {
                let Some(p) = value() else { return Err(usage("check: --config needs a file")) };
                cfg = Config::load(Path::new(&p)).map_err(usage)?;
            }
            "--allow" | "--info" | "--warn" | "--deny" => {
                let level = match a {
                    "--allow" => Level::Allow,
                    "--info" => Level::Info,
                    "--warn" => Level::Warning,
                    _ => Level::Error,
                };
                let Some(r) = value() else { return Err(usage(format!("check: {a} needs a rule id"))) };
                overrides.push((r, level));
            }
            "-h" | "--help" => {
                println!("{}", CHECK_USAGE);
                return Ok(true);
            }
            _ if a.starts_with('-') => return Err(usage(format!("check: unknown option {a}"))),
            _ => paths.push(a.to_string()),
        }
        i = i.saturating_add(1);
    }
    if paths.is_empty() {
        return Err(usage("check: no paths given"));
    }
    for (r, level) in overrides {
        cfg.set(&r, level).map_err(usage)?;
    }
    let files = collect_files(&paths)?;
    let mut report = CheckReport {
        schema: CHECK_SCHEMA,
        files: files.len(),
        diagnostics: Vec::new(),
        file_errors: Vec::new(),
        truncated_files: Vec::new(),
        summary: CheckSummary { error: 0, warning: 0, info: 0, files_with_errors: 0, files_failed: 0, truncated_files: 0 },
    };
    let mut bytes = 0usize;
    let mut failed = 0usize;
    for file in &files {
        let name = file.display().to_string();
        // A file that cannot be read does not stop the run: it is reported and
        // the other files are checked.
        let src = match read(file) {
            Ok(s) => s,
            Err(e) => {
                report.file_errors.push(CheckFileError { file: name, message: format!("could not be read: {e}") });
                continue;
            }
        };
        bytes = bytes.saturating_add(src.len());
        // Recovering parse: every syntax error in the file is reported.
        let out = fs_syntax::parse_module_recovering(&src);
        if out.truncated {
            report.truncated_files.push(name.clone());
        }
        let index = fs_syntax::LineIndex::new(&src);
        // The rules are configured as `lint` configures them: a rule that is
        // turned off is not reported, and the severity of the rest is the one
        // the configuration gives.
        let found: Vec<_> = out.diagnostics.iter().filter_map(|d| cfg.effective(d.code, d.severity).map(|sev| (d, sev))).collect();
        if found.is_empty() {
            continue;
        }
        let has_error = found.iter().any(|(_, sev)| *sev == Severity::Error);
        if has_error {
            failed = failed.saturating_add(1);
            report.summary.files_with_errors = report.summary.files_with_errors.saturating_add(1);
        }
        for (d, sev) in found {
            if !json {
                println!("{}", d.render(&name, &src));
            }
            let start_pos = index.line_col(d.span.start);
            let end_pos = index.line_col(d.span.end);
            report.diagnostics.push(CheckDiagnostic {
                file: name.clone(),
                rule: d.code,
                severity: sev.as_str(),
                message: d.message.clone(),
                line: start_pos.line,
                column: start_pos.col,
                end_line: end_pos.line,
                end_column: end_pos.col,
                byte_start: d.span.start,
                byte_end: d.span.end,
            });
            match sev {
                Severity::Error => report.summary.error = report.summary.error.saturating_add(1),
                Severity::Warning => report.summary.warning = report.summary.warning.saturating_add(1),
                Severity::Info => report.summary.info = report.summary.info.saturating_add(1),
            }
        }
    }
    report.summary.files_failed = report.file_errors.len();
    report.summary.truncated_files = report.truncated_files.len();
    if json {
        println!("{}", serde_json::to_string_pretty(&report).map_err(serialization_failed)?);
    } else {
        // The findings go to stderr (the report to stdout is the JSON one), so
        // the summary goes to stdout as well: a pipe gets the report only.
        for e in &report.file_errors {
            eprintln!("{}: error: {}", e.file, e.message);
        }
        for f in &report.truncated_files {
            eprintln!("{f}: warning: more problems than the diagnostic limit allows: the findings are incomplete");
        }
        println!(
            "{} files, {} ok, {} failed",
            files.len(),
            files.len().saturating_sub(failed.saturating_add(report.file_errors.len())),
            failed.saturating_add(report.file_errors.len())
        );
    }
    Ok(failed == 0 && report.file_errors.is_empty())
}

const CHECK_USAGE: &str = "usage: fscript check <path>... [--format text|json] [--config <file.json>]
               [--allow <rule>] [--info <rule>] [--warn <rule>] [--deny <rule>]
               parse files/directories and report the syntax diagnostics (exit 1 if any error)";

const LINT_USAGE: &str = "usage: fscript lint <path>... [--format text|json|sarif] [--config <file.json>]
               [--allow <rule>] [--info <rule>] [--warn <rule>] [--deny <rule>] [--std <dir> | --no-std]
               [--import-map <map.json>] [--max-warnings <n>]
               lint files (exit 1 if any error-severity diagnostic)";

fn lint(args: &[String]) -> std::io::Result<bool> {
    use fs_lint::{Config, Level};
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{}", LINT_USAGE);
        return Ok(true);
    }
    let mut cfg = Config::default();
    let mut json = false;
    let mut sarif = false;
    let mut max_warnings: Option<usize> = None;
    let mut paths = Vec::new();
    let mut overrides: Vec<(String, Level)> = Vec::new();
    let mut i = 0;
    // A usage error: the exit status is 2, not 1 (which means "findings").
    let bad = |m: String| -> std::io::Result<bool> { Err(usage(format!("lint: {m}"))) };
    while i < args.len() {
        let a = args.get(i).map(String::as_str).unwrap_or_default();
        let mut value = || {
            i = i.saturating_add(1);
            args.get(i).cloned()
        };
        match a {
            "--format" => match value().as_deref() {
                Some("json") => json = true,
                Some("text") => json = false,
                Some("sarif") => sarif = true,
                other => return bad(format!("--format expects text|json|sarif, got {other:?}")),
            },
            "--max-warnings" => {
                let Some(v) = value() else { return bad("--max-warnings needs a number".into()) };
                let n = v.parse::<usize>().map_err(|_| usage(format!("--max-warnings expects a number, got {v:?}")))?;
                max_warnings = Some(n);
            }
            "--config" => {
                let Some(p) = value() else { return bad("--config needs a file".into()) };
                match Config::load(Path::new(&p)) {
                    Ok(c) => cfg = c,
                    Err(e) => return bad(e),
                }
            }
            "--std" => {
                let Some(v) = value() else { return bad("--std needs a directory".into()) };
                cfg.std_dir = Some(PathBuf::from(v));
            }
            "--no-std" => cfg.no_std = true,
            "--max-file-size" => {
                let Some(v) = value() else { return bad("--max-file-size needs a number of bytes".into()) };
                let n = v.parse::<usize>().map_err(|_| usage(format!("--max-file-size expects a number, got {v:?}")))?;
                if n == 0 {
                    return bad("--max-file-size must be greater than zero".into());
                }
                cfg.max_file_size = Some(n);
            }
            "--timeout" => {
                let Some(v) = value() else { return bad("--timeout needs a number of seconds".into()) };
                let n = v.parse::<u64>().map_err(|_| usage(format!("--timeout expects a number of seconds, got {v:?}")))?;
                if n == 0 {
                    return bad("--timeout must be greater than zero".into());
                }
                cfg.timeout = Some(n);
            }
            "--eval-budget" => {
                let Some(v) = value() else { return bad("--eval-budget needs a number of steps".into()) };
                let n = v.parse::<u64>().map_err(|_| usage(format!("--eval-budget expects a number of steps, got {v:?}")))?;
                if n == 0 {
                    return bad("--eval-budget must be greater than zero".into());
                }
                cfg.eval_budget = Some(n);
            }
            "--import-map" => {
                let Some(p) = value() else { return bad("--import-map needs a JSON file".into()) };
                cfg.import_map = Some(PathBuf::from(p));
                cfg.import_map_data = None;
                if let Err(e) = cfg.load_import_map() {
                    return bad(e);
                }
            }
            "--allow" | "--info" | "--warn" | "--deny" => {
                let level = match a {
                    "--allow" => Level::Allow,
                    "--info" => Level::Info,
                    "--warn" => Level::Warning,
                    _ => Level::Error,
                };
                let Some(r) = value() else { return bad(format!("{a} needs a rule id")) };
                overrides.push((r, level));
            }
            _ if a.starts_with("--") => return bad(format!("unknown option {a}")),
            _ => paths.push(a.to_string()),
        }
        i = i.saturating_add(1);
    }
    for (r, l) in overrides {
        if let Err(e) = cfg.set(&r, l) {
            return bad(e);
        }
    }
    if paths.is_empty() {
        return bad("no paths given".into());
    }
    let files = collect_files(&paths)?;
    let report = fs_lint::lint_files(&files, &cfg)?;
    if sarif {
        println!("{}", serde_json::to_string_pretty(&fs_lint::render_sarif(&report)).map_err(serialization_failed)?);
    } else if json {
        println!("{}", serde_json::to_string_pretty(&report).map_err(serialization_failed)?);
    } else {
        print!("{}", fs_lint::render_text(&report, &|f| std::fs::read_to_string(f).ok()));
    }
    // A file that could not be linted is a failure of the run, not a clean
    // file: the exit status says so.
    if report.summary.error > 0 || report.summary.files_failed > 0 {
        return Ok(false);
    }
    if let Some(limit) = max_warnings {
        if report.summary.warning > limit {
            eprintln!("fscript: {} warning(s), above the limit of {limit}", report.summary.warning);
            return Ok(false);
        }
    }
    Ok(true)
}

fn rules(args: &[String]) -> std::io::Result<bool> {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("usage: fscript rules [--markdown | --json]\n               list the rule ids, their default severity, basis, doc source and Onshape evidence");
        return Ok(true);
    }
    if args.iter().any(|a| a == "--json") {
        // Machine-readable form of the registry, with the Onshape evidence and
        // the behaviour flags (the mutation harness reads the default severities
        // from it, so its expectations cannot drift).
        println!("{}", serde_json::to_string_pretty(&fs_analysis::rules::json_rows())?);
    } else if args.iter().any(|a| a == "--markdown") {
        print!("{}", fs_analysis::rules::markdown_table());
    } else {
        for r in fs_analysis::rules::RULES {
            println!("{:<44} {:<8} {:<10} {:<12} {}", r.id, r.severity.as_str(), r.category, r.basis.as_str(), r.doc);
        }
    }
    Ok(true)
}

fn dump(args: &[String]) -> std::io::Result<bool> {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("usage: fscript dump <file> [--json]\n               print the AST (Rust Debug, or JSON with --json)");
        return Ok(true);
    }
    let json = args.iter().any(|a| a == "--json");
    let Some(file) = args.iter().find(|a| !a.starts_with("--")) else {
        return Err(usage("dump: expected a file"));
    };
    let src = read(Path::new(file))?;
    match parse_module(&src) {
        Ok(module) => {
            if json {
                println!("{}", serde_json::to_string_pretty(&module).map_err(serialization_failed)?);
            } else {
                println!("{module:#?}");
            }
            Ok(true)
        }
        Err(e) => {
            eprintln!("{}", e.render(file, &src));
            Ok(false)
        }
    }
}

fn tokens(args: &[String]) -> std::io::Result<bool> {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("usage: fscript tokens <file>\n               print the token stream");
        return Ok(true);
    }
    let Some(file) = args.first() else {
        return Err(usage("tokens: expected a file"));
    };
    let src = read(Path::new(file))?;
    let index = fs_syntax::LineIndex::new(&src);
    match Lexer::new(&src).tokenize() {
        Ok(toks) => {
            for t in toks {
                println!("{:>6}  {:?}", index.line_col(t.span.start).to_string(), t.kind);
            }
            Ok(true)
        }
        Err(e) => {
            eprintln!("{}", e.render(file, &src));
            Ok(false)
        }
    }
}

fn stats(paths: &[String]) -> std::io::Result<bool> {
    if paths.is_empty() {
        return Err(usage("stats: no paths given"));
    }
    let files = collect_files(paths)?;
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut exported = 0usize;
    let mut failed = 0usize;
    let mut imports: BTreeMap<String, usize> = BTreeMap::new();
    for file in &files {
        let src = read(file)?;
        let module: Module = match parse_module(&src) {
            Ok(m) => m,
            Err(_) => {
                failed = failed.saturating_add(1);
                continue;
            }
        };
        for item in &module.items {
            let key = match &item.kind {
                ItemKind::Import(i) => {
                    if let Some(p) = i.path() {
                        let count = imports.entry(p.to_string()).or_default();
                        *count = count.saturating_add(1);
                    }
                    "import"
                }
                ItemKind::Function(_) => "function",
                ItemKind::Predicate(_) => "predicate",
                ItemKind::Operator(_) => "operator",
                ItemKind::Type(_) => "type",
                ItemKind::Enum(_) => "enum",
                ItemKind::Const(_) => "const",
                ItemKind::Var(_) => "var",
            };
            let count = counts.entry(key).or_default();
            *count = count.saturating_add(1);
            if item.export {
                exported = exported.saturating_add(1);
            }
        }
    }
    println!("files: {} ({} failed to parse)", files.len(), failed);
    for (k, n) in &counts {
        println!("{k:>10}: {n}");
    }
    println!("  exported: {exported}");
    let mut top: Vec<_> = imports.into_iter().collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    println!("most imported modules:");
    for (p, n) in top.iter().take(10) {
        println!("{n:>6}  {p}");
    }
    Ok(failed == 0)
}

/// `--std <dir>` plus remaining positional arguments.
fn std_args(args: &[String]) -> Result<(String, Vec<String>, Vec<String>), String> {
    let mut std = None;
    let mut positional = Vec::new();
    let mut flags = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args.get(i).map(String::as_str).unwrap_or_default() {
            "--std" => {
                let Some(v) = args.get(i.saturating_add(1)).cloned() else { return Err("--std needs a directory".into()) };
                std = Some(v);
                i = i.saturating_add(2);
            }
            f if f.starts_with('-') && f != "-m" => {
                flags.push(f.to_string());
                i = i.saturating_add(1);
            }
            "-m" => {
                flags.push(format!("-m={}", args.get(i.saturating_add(1)).cloned().unwrap_or_default()));
                i = i.saturating_add(2);
            }
            other => {
                positional.push(other.to_string());
                i = i.saturating_add(1);
            }
        }
    }
    let std = std.ok_or("missing --std <dir> (a checkout of the Onshape std library)")?;
    Ok((std, positional, flags))
}

fn eval(args: &[String]) -> std::io::Result<bool> {
    let (std, positional, flags) = std_args(args).map_err(|e| usage(format!("eval: {e}")))?;
    let module = flags
        .iter()
        .find_map(|f| f.strip_prefix("-m="))
        .map(|m| if m.contains('/') { m.to_string() } else { format!("onshape/std/{m}") })
        .unwrap_or_else(|| "onshape/std/geometry.fs".to_string());
    let expr = positional.join(" ");
    let mut interp = fs_interp::Interp::with_std_dir(&std);
    let m = match interp.load_module(&module) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("load failed: {e}");
            return Ok(false);
        }
    };
    match interp.eval_in(&m, &expr) {
        Ok(v) => {
            println!("{v}");
            Ok(true)
        }
        Err(e) => {
            eprintln!("error: {e}");
            Ok(false)
        }
    }
}

fn std_check(args: &[String]) -> std::io::Result<bool> {
    let (std, _, flags) = std_args(args).map_err(|e| usage(format!("std-check: {e}")))?;
    let verbose = flags.iter().any(|f| f == "--verbose" || f == "-v");
    let mut interp = fs_interp::Interp::with_std_dir(&std);
    let start = std::time::Instant::now();
    if let Err(e) = interp.load_module("onshape/std/geometry.fs") {
        eprintln!("load failed: {e}");
        return Ok(false);
    }
    let modules = interp.modules();
    let load_time = start.elapsed();
    let mut total = 0usize;
    let mut by_kind: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for m in &modules {
        total = total.saturating_add(m.globals.borrow().values().filter(|s| s.lazy.is_some()).count());
        for (name, err) in interp.force_all_globals(m) {
            let kind = match &err.kind {
                fs_interp::ErrorKind::Unimplemented(b) => format!("unimplemented {b}"),
                fs_interp::ErrorKind::Thrown(_) => "thrown".to_string(),
                fs_interp::ErrorKind::Precondition(_) => "precondition".to_string(),
                fs_interp::ErrorKind::Type(_) => "type".to_string(),
                fs_interp::ErrorKind::Name(_) => "name".to_string(),
                fs_interp::ErrorKind::Load(_) => "load".to_string(),
                fs_interp::ErrorKind::Runtime(_) => "runtime".to_string(),
            };
            let short = m.path.trim_start_matches("onshape/std/");
            by_kind.entry(kind).or_default().push(if verbose { format!("{short}:{name}: {err}") } else { format!("{short}:{name}") });
        }
    }
    let failed: usize = by_kind.values().map(|v| v.len()).sum();
    println!(
        "{} modules loaded in {:.0} ms; {} constants, {} evaluated, {} failed",
        modules.len(),
        load_time.as_secs_f64() * 1000.0,
        total,
        total.saturating_sub(failed),
        failed
    );
    for (kind, names) in &by_kind {
        println!("\n[{kind}] ({})", names.len());
        for n in names {
            println!("  {n}");
        }
    }
    Ok(true)
}
