// standard crates
use std::fs;

// internal crates
use crate::app::*;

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
    let mut cli = Cli::parse_from(["lint-imports"]);
    cli.path = Some(dir.path().to_path_buf());

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run(&cli, &mut stdout, &mut stderr);
    let stdout = String::from_utf8(stdout).unwrap();

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":1: function `helper` should be below"));
    assert!(stdout.contains(" its last caller `run` [funcorder]"));
}

#[test]
fn run_funcorder_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("order.rs"), MISPLACED).unwrap();
    let mut cli = Cli::parse_from(["lint-imports"]);
    cli.assert_paths = vec![dir.path().to_path_buf()];

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run(&cli, &mut stdout, &mut stderr);

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}
