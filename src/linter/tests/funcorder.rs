// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

const MISPLACED: &str = "\
fn helper() {}

fn run() {
    helper();
}
";

#[test]
fn run_funcorder_check_reports_callee_above_caller() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("order.rs"), MISPLACED).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":1: function `helper` should be below"));
    assert!(stdout.contains(" its last caller `run` [funcorder]"));
}

#[test]
fn run_funcorder_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("order.rs"), MISPLACED).unwrap();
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
