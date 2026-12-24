// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

const LONG: &str = "\
fn run() {
    let local_name_over_limit = 1;
}
";

#[test]
fn run_namelen_check_reports_long_name() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("long.rs"), LONG).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":2: name `local_name_over_limit` is 21 chars (limit 20);"));
    assert!(stdout.contains(" use a shorter name [namelen]"));
}

#[test]
fn run_namelen_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("long.rs"), LONG).unwrap();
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
