// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

const GENERIC_MODULE: &str = "\
mod utils;
";

#[test]
fn run_genericname_check_reports_module() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), GENERIC_MODULE).unwrap();

    let (exit_code, stdout, _) = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("run.rs:1: module name `utils` is generic;"));
    assert!(stdout.contains(" name it for what it holds [genericname]"));
}

#[test]
fn run_genericname_check_reports_package_once() {
    let dir = tempdir().unwrap();
    let manifest = "[package]\nname = \"common\"\n";
    fs::write(dir.path().join("Cargo.toml"), manifest).unwrap();
    fs::create_dir(dir.path().join("src")).unwrap();
    fs::write(dir.path().join("src/lib.rs"), "").unwrap();
    fs::write(dir.path().join("src/main.rs"), "fn main() {}\n").unwrap();

    let (exit_code, stdout, _) = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("lib.rs:1: package name `common` is generic;"));
    assert!(stdout.contains("\n1 violation(s) found."));
}

#[test]
fn run_genericname_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), GENERIC_MODULE).unwrap();
    let opts = LinterOptions {
        assert_paths: vec![dir.path().to_path_buf()],
        ..LinterOptions::default()
    };

    let (exit_code, stdout, _) = run_linter(None, false, &opts);

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}
