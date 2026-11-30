// standard crates
use std::fs;

// internal crates
use crate::app::*;

// external crates
use tempfile::tempdir;

const CAPITALIZED: &str = "\
fn run() -> Result<(), String> {
    Err(\"Could not run\".to_string())
}
";

#[test]
fn run_errfmt_check_reports_capitalized_message() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), CAPITALIZED).unwrap();
    let mut cli = Cli::parse_from(["lint-imports"]);
    cli.path = Some(dir.path().to_path_buf());

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run(&cli, &mut stdout, &mut stderr);
    let stdout = String::from_utf8(stdout).unwrap();

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":2: error string `Could not run` is capitalized;"));
    assert!(stdout.contains(" start it lowercase [errfmt]"));
}

#[test]
fn run_errfmt_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("run.rs"), CAPITALIZED).unwrap();
    let mut cli = Cli::parse_from(["lint-imports"]);
    cli.assert_paths = vec![dir.path().to_path_buf()];

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run(&cli, &mut stdout, &mut stderr);

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}
