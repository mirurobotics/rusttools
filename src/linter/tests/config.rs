// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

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
fn load_config_reads_found_or_given_config_from_base_dir() {
    let dir = tempdir().unwrap();
    let found = "exclude = [\"todoissue\"]\n";
    fs::write(dir.path().join(".lint-imports.toml"), found).unwrap();
    fs::write(dir.path().join("custom.toml"), "exclude = [\"varname\"]\n").unwrap();
    let cases = [
        ("found", None, "todoissue"),
        ("given", Some(Path::new("custom.toml")), "varname"),
    ];
    for (name, config, expected) in cases {
        let loaded = load_config(dir.path(), config).unwrap();

        assert_eq!(vec![expected.to_string()], loaded.exclude, "{name}");
    }
}
