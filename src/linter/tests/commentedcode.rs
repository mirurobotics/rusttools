// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

const COMMENTED_CODE: &str = "\
// let x = 1;
fn run() {}
";

#[test]
fn run_commentedcode_check_reports_commented_code() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), COMMENTED_CODE).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":1: commented-out code; delete it instead [commentedcode]"));
}

#[test]
fn run_commentedcode_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), COMMENTED_CODE).unwrap();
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
