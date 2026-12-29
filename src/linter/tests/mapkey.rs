// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

const KEYED_MAP: &str = "\
type Names = HashMap<String, u8>;
";

#[test]
fn run_mapkey_check_reports_map() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), KEYED_MAP).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(1, exit_code);
    assert!(stdout.contains("run.rs:1: `HashMap` is keyed by a plain `String`;"));
    assert!(stdout.contains(" name the key type, such as `type DeviceID = String` [mapkey]"));
}

#[test]
fn run_mapkey_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), KEYED_MAP).unwrap();
    let opts = LinterOptions {
        assert_paths: vec![dir.path().to_path_buf()],
        ..LinterOptions::default()
    };

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(None, false, &opts);

    assert_eq!(0, exit_code);
    assert!(stdout.is_empty());
}
