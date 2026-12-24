// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

const COMMENTED: &str = "\
fn run() {
    // explain
}
";

#[test]
fn run_funccomment_check_reports_comment() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), COMMENTED).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":2: comment inside a function body;"));
    assert!(stdout.contains(" make the code clear instead [funccomment]"));
}

#[test]
fn run_funccomment_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), COMMENTED).unwrap();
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
