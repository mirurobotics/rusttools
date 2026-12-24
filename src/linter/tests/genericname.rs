// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

const GENERIC_MODULE: &str = "\
mod utils;
";

#[test]
fn run_genericname_check_reports_module() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), GENERIC_MODULE).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("run.rs:1: module name `utils` is generic;"));
    assert!(stdout.contains(" name it for what it holds [genericname]"));
}

#[test]
fn run_genericname_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), GENERIC_MODULE).unwrap();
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
