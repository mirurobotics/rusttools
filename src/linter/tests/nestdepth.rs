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
fn threshold_flag_parses_into_limits() {
    let opts = linter_options(&["--nestdepth-threshold", "5"]);
    assert_eq!(opts.limits.nestdepth, 5);
}

#[test]
fn threshold_flag_defaults_to_limits_default() {
    let parsed = linter_options(&[]).limits;
    assert_eq!((parsed.nestdepth, Limits::default().nestdepth), (2, 2));
}

#[test]
fn run_nestdepth_check_reports_over_default_limit() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("deep.rs"), DEEP).unwrap();

    let (exit_code, stdout, _) = run_linter(Some(dir.path()), false, &linter_options(&[]));

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":4: nesting depth is 3 (limit 2)"));
    assert!(stdout.contains("or extracting a helper [nestdepth]"));
}

#[test]
fn run_nestdepth_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("deep.rs"), DEEP).unwrap();
    let mut opts = linter_options(&[]);
    opts.assert_paths = vec![dir.path().to_path_buf()];

    let (exit_code, stdout, _) = run_linter(None, false, &opts);

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}
