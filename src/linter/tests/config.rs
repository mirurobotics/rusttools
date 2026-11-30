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
