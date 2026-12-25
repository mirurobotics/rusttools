// standard crates
use std::fs;

// internal crates
use crate::config::*;

#[test]
fn default_config_values() {
    let config = Config::default();
    assert!(config.internal_crates.is_empty());
    assert_eq!(config.labels.standard, "// standard crates");
    assert_eq!(config.labels.internal, "// internal crates");
    assert_eq!(config.labels.external, "// external crates");
}

#[test]
fn from_file_parses_toml() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rusttools.toml");
    fs::write(
        &path,
        r#"
internal_crates = ["my_lib", "other_lib"]
min_coverage = 90

[labels]
standard = "// std"
internal = "// internal"
external = "// external"
"#,
    )
    .unwrap();

    let config = Config::from_file(&path).unwrap();
    assert_eq!(config.internal_crates, vec!["my_lib", "other_lib"]);
    assert_eq!(config.min_coverage, Some(90.0));
    assert_eq!(config.labels.standard, "// std");
    assert_eq!(config.labels.internal, "// internal");
    assert_eq!(config.labels.external, "// external");
}

#[test]
fn from_file_parses_exclude_and_lint_table() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rusttools.toml");
    let source = r#"
exclude = ["funccomment"]

[lint]
path = "app"
assert_paths = ["tests"]
packages = ["app", "core"]
"#;
    fs::write(&path, source).unwrap();
    let expected = (
        vec!["funccomment".to_string()],
        PathBuf::from("app"),
        vec![PathBuf::from("tests")],
        vec!["app".to_string(), "core".to_string()],
    );

    let config = Config::from_file(&path).unwrap();

    let actual = (
        config.exclude,
        config.lint.path,
        config.lint.assert_paths,
        config.lint.packages,
    );
    assert_eq!(expected, actual);
}

#[test]
fn from_file_defaults_lint_path_to_src() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rusttools.toml");
    let cases = [
        ("no lint table", "internal_crates = []\n"),
        ("lint table without path", "[lint]\npackages = [\"app\"]\n"),
    ];
    for (name, source) in cases {
        fs::write(&path, source).unwrap();

        let config = Config::from_file(&path).unwrap();

        assert_eq!(PathBuf::from("src"), config.lint.path, "{name}");
    }
}

#[test]
fn from_file_rejects_unknown_fields() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rusttools.toml");
    for source in ["typo = 1", "[labels]\ntypo = 1", "[lint]\ntypo = 1"] {
        fs::write(&path, source).unwrap();

        let error = Config::from_file(&path).unwrap_err();

        assert!(error.contains("unknown field `typo`"), "{source}");
    }
}

#[test]
fn from_file_missing_returns_read_error() {
    let path = Path::new("/nonexistent/rusttools.toml");
    let error = Config::from_file(path).unwrap_err();
    assert!(error.starts_with("could not read /nonexistent/rusttools.toml"));
}

#[test]
fn from_file_malformed_returns_parse_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rusttools.toml");
    fs::write(&path, "this is not valid toml [[[").unwrap();

    let error = Config::from_file(&path).unwrap_err();
    let expected = format!("could not parse {}", path.display());
    assert!(error.starts_with(&expected));
}

#[test]
fn checked_min_coverage_accepts_80_to_100() {
    let cases = [
        ("", Some(80.0)),
        ("min_coverage = 80", Some(80.0)),
        ("min_coverage = 100", Some(100.0)),
        ("min_coverage = 79.99", None),
        ("min_coverage = 100.01", None),
        ("min_coverage = nan", None),
    ];
    for (content, expected) in cases {
        let config: Config = toml::from_str(content).unwrap();
        assert_eq!(expected, config.checked_min_coverage().ok(), "{content}");
    }
}

#[test]
fn find_from_walks_up() {
    let dir = tempfile::tempdir().unwrap();
    let child = dir.path().join("sub").join("deep");
    fs::create_dir_all(&child).unwrap();
    fs::write(
        dir.path().join("rusttools.toml"),
        r#"internal_crates = ["found_it"]"#,
    )
    .unwrap();

    let file = child.join("mod.rs");
    fs::write(&file, "").unwrap();

    for start in [&child, &file] {
        let config = Config::find_from(start).unwrap();
        assert_eq!(config.internal_crates, vec!["found_it"]);
    }
}

#[test]
fn find_from_malformed_ancestor_returns_parse_error() {
    let dir = tempfile::tempdir().unwrap();
    let child = dir.path().join("sub");
    fs::create_dir_all(&child).unwrap();
    let path = dir.path().join("rusttools.toml");
    fs::write(&path, "this is not valid toml [[[").unwrap();

    let error = Config::find_from(&child).unwrap_err();
    let expected = format!("could not parse {}", path.display());
    assert!(error.starts_with(&expected));
}

#[test]
fn find_from_no_config_returns_default() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::find_from(dir.path()).unwrap();
    assert!(config.internal_crates.is_empty());
    assert_eq!(config.labels.standard, "// standard crates");
}
