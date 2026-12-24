// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

const SHORT: &str = "\
fn run() {
    let n = 1;
}
";

#[test]
fn run_varname_check_reports_short_name() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("short.rs"), SHORT).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":2: variable name `n` is shorter than 3 chars;"));
    assert!(stdout.contains(" use a descriptive name [varname]"));
}

#[test]
fn run_varname_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("short.rs"), SHORT).unwrap();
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
