// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

const STRAY: &str = "\
fn run() {}
// the end
";

#[test]
fn run_straycomment_check_reports_comment() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), STRAY).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":2: comment is not attached to code;"));
    assert!(stdout.contains(" move it directly above the code it describes [straycomment]"));
}

#[test]
fn run_straycomment_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), STRAY).unwrap();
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
