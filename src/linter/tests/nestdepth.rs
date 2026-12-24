// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

const DEEP: &str = "\
fn f() {
    loop {
        loop {
            loop {}
        }
    }
}
";

#[test]
fn run_nestdepth_check_reports_over_default_limit() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("deep.rs"), DEEP).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":4: nesting depth is 3 (limit 2)"));
    assert!(stdout.contains("or extracting a helper [nestdepth]"));
}

#[test]
fn run_nestdepth_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("deep.rs"), DEEP).unwrap();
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
