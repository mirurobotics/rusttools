// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

const PRIVATE_DOC: &str = "\
/// Runs.
fn run() {}
";

#[test]
fn run_privdoc_check_reports_private_doc() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), PRIVATE_DOC).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":1: doc comment on an item"));
    assert!(stdout.contains(" outside the exported (`pub`) API [privdoc]"));
}

#[test]
fn run_privdoc_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), PRIVATE_DOC).unwrap();
    let opts = LinterOptions {
        assert_paths: vec![dir.path().to_path_buf()],
        ..LinterOptions::default()
    };

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(None, false, &opts);

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}
