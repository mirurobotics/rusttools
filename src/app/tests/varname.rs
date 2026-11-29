// standard crates
use std::fs;

// internal crates
use crate::app::*;

// external crates
use tempfile::tempdir;

const SHORT: &str = "\
fn run() {
    let n = 1;
}
";

#[test]
fn run_varname_check_reports_short_name() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("short.rs"), SHORT).unwrap();
    let mut cli = Cli::parse_from(["lint-imports"]);
    cli.path = Some(dir.path().to_path_buf());

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run(&cli, &mut stdout, &mut stderr);
    let stdout = String::from_utf8(stdout).unwrap();

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":2: variable name `n` is shorter than 3 chars;"));
    assert!(stdout.contains(" use a descriptive name [varname]"));
}

#[test]
fn run_varname_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("short.rs"), SHORT).unwrap();
    let mut cli = Cli::parse_from(["lint-imports"]);
    cli.assert_paths = vec![dir.path().to_path_buf()];

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run(&cli, &mut stdout, &mut stderr);

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}
