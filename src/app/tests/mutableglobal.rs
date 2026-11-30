// standard crates
use std::fs;

// internal crates
use crate::app::*;

// external crates
use tempfile::tempdir;

const GLOBAL: &str = "\
static COUNTER: u8 = 0;
";

#[test]
fn run_mutableglobal_check_reports_static() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), GLOBAL).unwrap();
    let mut cli = Cli::parse_from(["lint-imports"]);
    cli.path = Some(dir.path().to_path_buf());

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run(&cli, &mut stdout, &mut stderr);
    let stdout = String::from_utf8(stdout).unwrap();

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":1: static `COUNTER` is a global variable;"));
    assert!(stdout.contains(" use a const or a function instead [mutableglobal]"));
}

#[test]
fn run_mutableglobal_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), GLOBAL).unwrap();
    let mut cli = Cli::parse_from(["lint-imports"]);
    cli.assert_paths = vec![dir.path().to_path_buf()];

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run(&cli, &mut stdout, &mut stderr);

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}
