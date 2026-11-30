// standard crates
use std::fs;

// internal crates
use crate::app::*;

// external crates
use tempfile::tempdir;

#[test]
fn run_without_subcommand_runs_custom_linter() {
    let dir = tempdir().unwrap();
    let source = "// TODO: fix\nfn f() {}\n";
    fs::write(dir.path().join("todo.rs"), source).unwrap();
    let mut cli = Cli::parse_from(["lint-imports"]);
    cli.path = Some(dir.path().to_path_buf());

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run(&cli, &mut stdout, &mut stderr);
    let stdout = String::from_utf8(stdout).unwrap();

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("[todoissue]"));
}
