// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

const TUPLE_FN: &str = "\
fn split() -> (u8, u8) {}
";

#[test]
fn run_retvals_check_reports_function() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), TUPLE_FN).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("run.rs:1: function `split` returns a tuple;"));
    assert!(stdout.contains(" return a named type for several values [retvals]"));
}

#[test]
fn run_retvals_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), TUPLE_FN).unwrap();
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
