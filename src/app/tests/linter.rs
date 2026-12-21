// standard crates
use std::fs;

// internal crates
use crate::app::*;
use crate::rules::Limits;

// external crates
use tempfile::tempdir;

#[test]
fn threshold_flags_parse_into_limits() {
    let flags = [
        "--assert-threshold",
        "7",
        "--funclen-threshold",
        "9",
        "--filelen-threshold",
        "11",
    ];
    let limits = linter_options(&flags).limits;
    assert_eq!(
        (limits.field_assert, limits.funclen, limits.filelen),
        (7, 9, 11)
    );
}

#[test]
fn threshold_flags_default_to_limits_default() {
    let parsed = linter_options(&[]).limits;
    let defaults = Limits::default();
    assert_eq!(
        (parsed.field_assert, parsed.funclen, parsed.filelen),
        (4, 30, 300)
    );
    assert_eq!(
        (defaults.field_assert, defaults.funclen, defaults.filelen),
        (4, 30, 300)
    );
}

#[test]
fn nestdepth_flag_parses_into_limits() {
    let opts = linter_options(&["--nestdepth-threshold", "5"]);
    assert_eq!(opts.limits.nestdepth, 5);
}

#[test]
fn nestdepth_flag_defaults_to_limits_default() {
    let parsed = linter_options(&[]).limits;
    assert_eq!((parsed.nestdepth, Limits::default().nestdepth), (2, 2));
}

#[test]
fn doclen_flags_parse_into_limits() {
    let opts = linter_options(&["--doclen-threshold", "3", "--doclen-module-threshold", "7"]);
    assert_eq!((opts.limits.doclen, opts.limits.doclen_module), (3, 7));
}

#[test]
fn doclen_flags_default_to_limits_default() {
    let parsed = linter_options(&[]).limits;
    let defaults = Limits::default();
    assert_eq!((parsed.doclen, defaults.doclen), (1, 1));
    assert_eq!((parsed.doclen_module, defaults.doclen_module), (20, 20));
}

fn linter_options(flags: &[&str]) -> LinterOptions {
    let args = [["lint-imports"].as_slice(), flags].concat();
    Cli::parse_from(args).linter
}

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

#[test]
fn run_without_subcommand_applies_linter_flags() {
    let dir = tempdir().unwrap();
    let source = "fn total() -> u32 {\n    let first = 1;\n    first + 1\n}\n";
    fs::write(dir.path().join("total.rs"), source).unwrap();
    let path = dir.path().to_str().unwrap();
    let cli = Cli::parse_from(["lint-imports", "--path", path, "--funclen-threshold=1"]);

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run(&cli, &mut stdout, &mut stderr);
    let stdout = String::from_utf8(stdout).unwrap();

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("[funclen]"));
}

#[test]
fn run_without_subcommand_fix_rewrites_file() {
    let dir = tempdir().unwrap();
    let config = dir.path().join(".lint-imports.toml");
    fs::write(&config, "internal_crates = []\n").unwrap();
    let file = dir.path().join("fix.rs");
    let source = "use crate::filesys::dir::Dir;\nuse crate::filesys::Overwrite;\n";
    fs::write(&file, source).unwrap();
    let path = dir.path().to_str().unwrap();
    let config_path = config.to_str().unwrap();
    let cli = Cli::parse_from([
        "lint-imports",
        "--path",
        path,
        "--config",
        config_path,
        "--fix",
    ]);

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run(&cli, &mut stdout, &mut stderr);
    let fixed = fs::read_to_string(&file).unwrap();

    assert_eq!(exit_code, 0);
    assert!(fixed.contains("use crate::filesys::{Overwrite, dir::Dir};"));
}

#[test]
fn run_without_subcommand_warns_and_uses_default_config_when_malformed() {
    let dir = tempdir().unwrap();
    let config = dir.path().join(".lint-imports.toml");
    fs::write(&config, "this is not valid toml [[[").unwrap();
    let source = "// internal crates\nuse crate::x::Y;\n";
    fs::write(dir.path().join("labeled.rs"), source).unwrap();
    fs::write(dir.path().join("unlabeled.rs"), "use crate::x::Y;\n").unwrap();
    let path = dir.path().to_str().unwrap();
    let config_path = config.to_str().unwrap();
    let cli = Cli::parse_from(["lint-imports", "--path", path, "--config", config_path]);

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run(&cli, &mut stdout, &mut stderr);
    let stdout = String::from_utf8(stdout).unwrap();
    let stderr = String::from_utf8(stderr).unwrap();

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("unlabeled.rs:"));
    assert!(stdout.contains("[missing-header]"));
    assert!(stdout.contains("\n1 violation(s) found."));
    let expected = format!("warning: could not parse {}", config.display());
    assert!(stderr.starts_with(&expected));
}
