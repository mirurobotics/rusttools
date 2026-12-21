// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

#[test]
fn run_warns_and_uses_default_config_when_malformed() {
    let dir = tempdir().unwrap();
    let config = dir.path().join(".lint-imports.toml");
    fs::write(&config, "this is not valid toml [[[").unwrap();
    fs::write(
        dir.path().join("labeled.rs"),
        "// internal crates\nuse crate::x::Y;\n",
    )
    .unwrap();
    fs::write(dir.path().join("unlabeled.rs"), "use crate::x::Y;\n").unwrap();
    let opts = LinterOptions {
        config: Some(config.clone()),
        ..LinterOptions::default()
    };

    let (exit_code, stdout, stderr) = run_linter(Some(dir.path()), false, &opts);

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("unlabeled.rs:"));
    assert!(stdout.contains("[missing-header]"));
    assert!(stdout.contains("\n1 violation(s) found."));
    let expected = format!("warning: could not parse {}", config.display());
    assert!(stderr.starts_with(&expected));
}

#[test]
fn run_skips_excluded_rules() {
    let dir = tempdir().unwrap();
    let config = dir.path().join(".lint-imports.toml");
    let exclude = "exclude = [\"todoissue\", \"field-by-field-assert\"]\n";
    fs::write(&config, exclude).unwrap();
    let source = "// TODO: fix\nfn f() {}\n";
    fs::write(dir.path().join("todo.rs"), source).unwrap();
    let opts = LinterOptions {
        config: Some(config),
        ..LinterOptions::default()
    };

    let (exit_code, stdout, _) = run_linter(Some(dir.path()), false, &opts);

    assert_eq!(0, exit_code);
    assert_eq!("", stdout);
}

#[test]
fn run_fails_on_unknown_excluded_rule() {
    let dir = tempdir().unwrap();
    let config = dir.path().join(".lint-imports.toml");
    fs::write(&config, "exclude = [\"nosuchrule\"]\n").unwrap();
    let opts = LinterOptions {
        config: Some(config),
        ..LinterOptions::default()
    };

    let (exit_code, stdout, stderr) = run_linter(Some(dir.path()), false, &opts);

    assert_eq!(1, exit_code);
    assert_eq!("", stdout);
    assert_eq!("error: unknown lint rule: \"nosuchrule\"\n", stderr);
}

#[test]
fn run_finds_config_from_base_dir_not_path() {
    let dir = tempdir().unwrap();
    let base_dir = dir.path().join("base");
    let src = dir.path().join("src");
    fs::create_dir(&base_dir).unwrap();
    fs::create_dir(&src).unwrap();
    let config = base_dir.join(".lint-imports.toml");
    fs::write(config, "exclude = [\"todoissue\"]\n").unwrap();
    fs::write(src.join("todo.rs"), "// TODO: fix\nfn f() {}\n").unwrap();
    let opts = LinterOptions::default();
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    let exit_code = run(
        &base_dir,
        Some(src.as_path()),
        false,
        &opts,
        &mut stdout,
        &mut stderr,
    );

    assert_eq!(0, exit_code);
    assert!(stdout.is_empty());
}
