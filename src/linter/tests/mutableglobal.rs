// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

const GLOBAL: &str = "\
static COUNTER: u8 = 0;
";

#[test]
fn run_mutableglobal_check_reports_static() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), GLOBAL).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":1: static `COUNTER` is a global variable;"));
    assert!(stdout.contains(" use a const or a function instead [mutableglobal]"));
}

#[test]
fn run_mutableglobal_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), GLOBAL).unwrap();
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
