// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! The Standard Library copy must be present. Without it the std-dependent tests skip
//! and still report `ok`, so a green run would say nothing about them; this test turns
//! that case into a failure.

#[path = "../../../tests/support/std_dir.rs"]
mod std_dir;

#[test]
fn std_copy_is_available() {
    assert!(
        std_dir::std_dir().is_some(),
        "no Standard Library copy found: clone https://github.com/javawizard/onshape-std-library-mirror \
         into the repository root, or set FS_STD_DIR / FS_STD_CORPUS"
    );
}
