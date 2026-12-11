//! Locates the Standard Library copy for the tests that need one. Not a test itself:
//! the std-dependent test files include it, so every crate looks in the same places.
//!
//! ```ignore
//! #[path = "../../../tests/support/std_dir.rs"]
//! mod std_dir;
//! ```
//!
//! Candidate order: `$FS_STD_DIR`, `$FS_STD_CORPUS`, a copy inside the repository
//! (`onshape-std-library-mirror/`), then one beside it (`onshape-std-library-mirror`
//! or `feature_script_std`). A directory counts only if it holds `geometry.fs`.
//! `crates/fs-lint/tests/std_copy.rs` fails when none is found.

use std::path::{Path, PathBuf};

pub fn std_dir() -> Option<PathBuf> {
    let mut c: Vec<PathBuf> = ["FS_STD_DIR", "FS_STD_CORPUS"].iter().filter_map(|v| std::env::var_os(v).map(PathBuf::from)).collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    c.push(root.join("onshape-std-library-mirror"));
    c.push(root.join("../onshape-std-library-mirror"));
    c.push(root.join("../feature_script_std"));
    c.into_iter().find(|d| d.join("geometry.fs").is_file())
}

/// An optional local 3132 snapshot, independent of the default mirror.
/// Set `FS_STD_3132_DIR` to supply it; tests skip only their 3132-specific assertions when absent.
#[allow(dead_code)]
pub fn std_3132_dir() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::env::var_os("FS_STD_3132_DIR")
        .map(PathBuf::from)
        .or_else(|| root.join("corpus/std-3132-snapshot").into())
        .filter(|d| d.join("geometry.fs").is_file())
}
