//! Golden diagnostics from Onshape FeatureScript 3132 (`tests/onshape/checks`, results in
//! `tests/onshape/checks/RESULTS.md`). For every check file, the warnings and errors the
//! linter reports must be exactly the Onshape-observed ones listed here: rule, severity,
//! line, the column where Onshape's marker starts at the same place, and a message that
//! starts with Onshape's text. Yellow markers whose feature Onshape hides are errors here
//! (the feature-hiding policy); runtime-only failures are warnings. Checks Onshape showed
//! clean must have no warning or error. Needs the std copy (skipped without it).

use fs_lint::{lint_source, Config};
use fs_syntax::Severity::{self, Error, Warning};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn std_dir() -> Option<PathBuf> {
    let mut c: Vec<PathBuf> = ["FS_STD_DIR", "FS_STD_CORPUS"].iter().filter_map(|v| std::env::var_os(v).map(PathBuf::from)).collect();
    c.push(root().join("../onshape-std-library-mirror"));
    c.into_iter().find(|d| d.join("geometry.fs").is_file())
}

/// (line, Onshape column if ours starts at the same place, severity, rule, Onshape's text)
type Golden = (u32, Option<u32>, Severity, &'static str, &'static str);

const CHECKS: &[(&str, &[Golden])] = &[
    ("01-setattribute-name-optional.fs", &[]),
    (
        "02-feature-precondition-var-assign.fs",
        &[
            (11, Some(14), Error, "precondition-analysis-failed", "Nonconforming feature function 'chk02a': precondition analysis failed"),
            (14, Some(9), Error, "precondition-unexpected-statement", "Unexpected statement type (variable declaration)"),
            (22, Some(14), Error, "precondition-analysis-failed", "Nonconforming feature function 'chk02b': precondition analysis failed"),
            (25, Some(9), Error, "precondition-unexpected-statement", "Unexpected statement type (assignment)"),
        ],
    ),
    ("03-function-precondition-const-and-cfor.fs", &[]),
    (
        "04-return-undefined-typed.fs",
        &[
            (12, Some(38), Warning, "return-type-mismatch", "Function with a return type returned undefined."),
            (13, Some(37), Warning, "return-type-mismatch", "Function with a return type returned undefined."),
            (14, Some(36), Warning, "return-type-mismatch", "Function with a return type returned undefined."),
            (16, Some(41), Warning, "return-type-mismatch", "Function with a return type returned undefined."),
        ],
    ),
    (
        "05-std-call-overload-mismatch.fs",
        &[
            (31, None, Warning, "call-argument-type", "No matching function for regenError("),
            (33, None, Warning, "call-argument-type", "Call connectedComponents("),
            (34, None, Warning, "call-argument-type", "Call transpose(map) does not match transpose(Matrix)"),
        ],
    ),
    ("06-version-gated-undeclared-parameter.fs", &[]),
    ("07-unexported-unannotated-feature-and-dead-code.fs", &[]),
    (
        "08-std-symbols-and-undocumented-arity.fs",
        &[(37, Some(47), Warning, "call-arity", "Function getCurrentVersion with 2 argument(s) not found")],
    ),
    (
        "09-legacy-minmax-bound-spec.fs",
        &[
            (
                26,
                None,
                Error,
                "bound-spec-legacy-minmax",
                "definition.count: min and max no longer allowed (see valueBounds.fs documentation)",
            ),
            (30, Some(14), Error, "precondition-analysis-failed", "Nonconforming feature function 'chk09': precondition analysis failed"),
        ],
    ),
    ("09b-legacy-minmax-bound-spec-v347.fs", &[]),
    ("10-enum-trailing-comma.fs", &[]),
    (
        "11-removed-std-api-current-version.fs",
        &[
            (29, Some(36), Warning, "unknown-enum-member", "Invalid enum access: BoundingType.SYMMETRIC"),
            (36, Some(53), Warning, "unknown-enum-member", "Invalid enum access: BoundingType.SYMMETRIC"),
            (37, Some(54), Warning, "unknown-identifier", "Variable SecondDirectionBoundingType not found."),
            (38, None, Warning, "call-arity", "Function setProperty with 4 argument(s) not found"),
            (39, Some(69), Warning, "call-arity", "Function clusterVertexQueries with 3 argument(s) not found"),
            (
                40,
                Some(41),
                Error,
                "map-key-shadows-variable",
                "Cannot use flip as map key because there is a variable or constant with that name.  Use (flip) or 'flip' to disambiguate.",
            ),
        ],
    ),
    (
        "11b-removed-std-api-v1420.fs",
        &[
            (26, None, Warning, "call-arity", "Function setProperty with 4 argument(s) not found"),
            (27, None, Warning, "call-arity", "Function clusterVertexQueries with 3 argument(s) not found"),
        ],
    ),
    ("12-precondition-condition-forms.fs", &[]),
    ("13-at-builtins-in-user-code.fs", &[]),
    ("14-skconstraint-undocumented-fields.fs", &[]),
    (
        "15-lowercase-type-and-plane-of-plane.fs",
        &[
            (24, None, Warning, "call-argument-type", "Call plane(Plane) does not match plane(CoordSystem)"),
            (33, Some(57), Warning, "expected-type-declaration", "Expected type declaration vector."),
        ],
    ),
];

#[test]
fn onshape_checks_match_onshape_markers() {
    let Some(std) = std_dir() else { return eprintln!("std copy not found; skipped") };
    let cfg = Config { std_dir: Some(std), ..Config::default() };
    let dir = root().join("tests/onshape/checks");
    let mut on_disk: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
        .filter(|n| n.ends_with(".fs"))
        .collect();
    on_disk.sort();
    let mut listed: Vec<String> = CHECKS.iter().map(|(f, _)| f.to_string()).collect();
    listed.sort();
    assert_eq!(on_disk, listed, "every check file needs a golden entry");
    let mut failures = Vec::new();
    for (file, golden) in CHECKS {
        let path = dir.join(file);
        let src = std::fs::read_to_string(&path).unwrap();
        let (diags, _) = lint_source(path.to_str().unwrap(), &src, &cfg);
        let got: Vec<_> = diags.iter().filter(|d| matches!(d.severity, Error | Warning)).collect();
        if got.len() != golden.len() {
            failures.push(format!(
                "{file}: {} warning/error diagnostics, expected {}: {:#?}",
                got.len(),
                golden.len(),
                got.iter().map(|d| (d.line, d.column, d.rule.as_str(), d.message.as_str())).collect::<Vec<_>>()
            ));
            continue;
        }
        for (d, (line, col, sev, rule, text)) in got.iter().zip(golden.iter()) {
            let ok = d.line == *line
                && col.is_none_or(|c| d.column == c)
                && d.severity == *sev
                && d.rule == *rule
                && d.message.starts_with(text);
            if !ok {
                failures.push(format!(
                    "{file}: got {}:{} {:?} {} \"{}\", expected {line}:{col:?} {sev:?} {rule} \"{text}...\"",
                    d.line, d.column, d.severity, d.rule, d.message
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
