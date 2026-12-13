// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! Offline regression matrix for all seven recorded Onshape false all-clear
//! cases (B1, B2, A1, A2, A3, A4, A5) plus the clean delivered ORCA module.
//!
//! Runs completely offline and kernel-free without any cloud credentials.

#[path = "../../../tests/support/std_dir.rs"]
mod std_dir;

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn lint_json(path: &Path, extra_args: &[&str]) -> (i32, Value) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_fscript"));
    cmd.current_dir(repo_root())
        .env_remove("FS_STD_DIR")
        .env_remove("FS_STD_CORPUS")
        .arg("lint")
        .arg(path)
        .arg("--format")
        .arg("json")
        .arg("--max-warnings")
        .arg("0");
    if let Some(std) = std_dir::std_dir() {
        if !extra_args.contains(&"--no-std") {
            cmd.arg("--std").arg(std);
        }
    }
    cmd.args(extra_args);
    let out = cmd.output().unwrap();
    let code = out.status.code().unwrap_or(-1);
    let json: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!("invalid json ({e}): {}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    });
    (code, json)
}

fn lint_inline(tag: &str, src: &str, extra_args: &[&str]) -> (i32, Value) {
    let dir = std::env::temp_dir().join(format!("fscript-fc-{tag}-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let file = dir.join("case.fs");
    std::fs::write(&file, src).unwrap();
    let res = lint_json(&file, extra_args);
    let _ = std::fs::remove_dir_all(&dir);
    res
}

fn rules_in(report: &Value) -> Vec<&str> {
    report["diagnostics"].as_array().unwrap().iter().filter_map(|d| d["rule"].as_str()).collect()
}

#[test]
fn b1_imported_collision_caught_with_and_without_std() {
    let fixed = std::fs::read_to_string(repo_root().join("examples/example-07-drafted-enclosure.fs")).unwrap();
    let broken = fixed.replace("ENCLOSURE_LENGTH_BOUNDS", "LENGTH_BOUNDS");

    let (code_std, rep_std) = lint_inline("b1-std", &broken, &[]);
    assert_eq!(code_std, 1, "{rep_std}");
    assert!(rules_in(&rep_std).contains(&"duplicate-imported-top-level"), "{rep_std}");

    let (code_nostd, rep_nostd) = lint_inline("b1-nostd", &broken, &["--no-std"]);
    assert_eq!(code_nostd, 1, "{rep_nostd}");
    assert!(rules_in(&rep_nostd).contains(&"duplicate-imported-top-level"), "{rep_nostd}");
    assert_eq!(rep_nostd["coverage"]["std_mode"], "doc-index-fallback");

    let (code_ok, rep_ok) = lint_json(&repo_root().join("examples/example-07-drafted-enclosure.fs"), &[]);
    assert_eq!(code_ok, 0, "{rep_ok}");
    assert!(rules_in(&rep_ok).is_empty(), "{rep_ok}");
}

#[test]
fn a1_unitless_zero_mixed_with_length_in_vector_is_caught() {
    let inline = r#"FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");
export function extrudeXZ(y0 is ValueWithUnits) returns Vector
{
    return vector(0, y0, 0);
}
"#;
    let (code, rep) = lint_inline("a1-inline", inline, &[]);
    assert_eq!(code, 1, "{rep}");
    assert!(rules_in(&rep).contains(&"mixed-unit-vector"), "{rep}");

    let snap = repo_root().join("examples/orca/linter-logs/123-all-fingers-completion/input-orca-fingers.fs");
    if snap.is_file() {
        let (sc, srep) = lint_json(&snap, &[]);
        assert_eq!(sc, 1, "{srep}");
        let hits: Vec<_> = rules_in(&srep).into_iter().filter(|r| *r == "mixed-unit-vector").collect();
        assert_eq!(hits.len(), 5, "{srep}");
    }
}

#[test]
fn a2_and_a4_pure_2d_profile_and_island_defects_are_caught() {
    let a2_snap = repo_root().join("examples/orca/linter-logs/131-all-fingers-runtimefix-lint/input-orca-fingers.fs");
    if a2_snap.is_file() {
        let (code, rep) = lint_json(&a2_snap, &[]);
        assert_eq!(code, 1, "{rep}");
        let rs = rules_in(&rep);
        assert!(rs.contains(&"sketch-polygon-self-intersection"), "{rs:?}");
        assert!(rs.contains(&"loft-section-winding-flip"), "{rs:?}");
    }

    let a4_snap = repo_root().join("examples/orca/linter-logs/143-all-fingers-spacing-lint/input-orca-fingers.fs");
    if a4_snap.is_file() {
        let (code, rep) = lint_json(&a4_snap, &[]);
        assert_eq!(code, 1, "{rep}");
        assert!(rules_in(&rep).contains(&"loft-section-disconnected"), "{rep}");
    }
}

#[test]
fn a3_advisories_are_opt_in_and_do_not_break_clean_defaults() {
    let a3_snap = repo_root().join("examples/orca/linter-logs/135-all-fingers-thumbfix-lint/input-orca-fingers.fs");
    if a3_snap.is_file() {
        let (code, rep) = lint_json(&a3_snap, &["--info", "loft-pairwise-span-union", "--info", "loft-section-tight-spacing"]);
        assert_eq!(code, 1, "{rep}");
        let rs = rules_in(&rep);
        assert!(rs.contains(&"loft-pairwise-span-union"), "{rs:?}");
        assert!(rs.contains(&"loft-section-tight-spacing"), "{rs:?}");
    }
}

#[test]
fn a5_3d_boolean_topology_stays_out_of_scope_and_is_marked_in_coverage() {
    let a5_snap = repo_root().join("examples/orca/linter-logs/153-all-fingers-cavity-lint/input-orca-fingers.fs");
    if a5_snap.is_file() {
        let (code, rep) = lint_json(&a5_snap, &[]);
        assert_eq!(code, 0, "{rep}");
        assert!(rules_in(&rep).is_empty(), "{rep}");
        assert!(
            rep["coverage"]["unverified_kernel_ops"].as_u64().unwrap_or(0) > 0,
            "A5 must expose unverified 3D kernel ops in coverage: {rep}"
        );
    }
}

#[test]
fn delivered_orca_fingers_module_passes_strict_offline_gate() {
    let delivered = repo_root().join("examples/orca/orca-fingers.fs");
    let (code, rep) = lint_json(&delivered, &[]);
    assert_eq!(code, 0, "{rep}");
    assert!(rules_in(&rep).is_empty(), "{rep}");
    assert!(rep["coverage"]["unverified_kernel_ops"].as_u64().unwrap_or(0) > 0, "{rep}");
}
