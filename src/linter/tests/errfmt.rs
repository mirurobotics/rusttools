// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

const CAPITALIZED: &str = "\
fn run() -> Result<(), String> {
    Err(\"Could not run\".to_string())
}
";

#[test]
fn run_errfmt_check_reports_capitalized_message() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), CAPITALIZED).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":2: error string `Could not run` is capitalized;"));
    assert!(stdout.contains(" start it lowercase [errfmt]"));
}

#[test]
fn run_errfmt_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), CAPITALIZED).unwrap();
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
