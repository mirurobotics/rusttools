// standard crates
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::path::{Path, PathBuf};

// external crates
use serde::Deserialize;

pub const CONFIG_FILE: &str = "rusttools.toml";

#[derive(Debug, Default, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub internal_crates: Vec<String>,

    #[serde(default)]
    pub exclude: Vec<String>,

    #[serde(default)]
    pub min_coverage: Option<f64>,

    #[serde(default)]
    pub coverage_exempt: BTreeMap<String, String>,

    #[serde(default)]
    pub coverage_below_min: BTreeSet<String>,

    #[serde(default)]
    pub labels: Labels,

    #[serde(default)]
    pub lint: LintConfig,
}

#[derive(Debug, Deserialize)]
pub struct Labels {
    #[serde(default = "default_standard_label")]
    pub standard: String,
    #[serde(default = "default_internal_label")]
    pub internal: String,
    #[serde(default = "default_external_label")]
    pub external: String,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            standard: default_standard_label(),
            internal: default_internal_label(),
            external: default_external_label(),
        }
    }
}

fn default_standard_label() -> String {
    "// standard crates".to_string()
}
fn default_internal_label() -> String {
    "// internal crates".to_string()
}
fn default_external_label() -> String {
    "// external crates".to_string()
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LintConfig {
    #[serde(default = "default_lint_path")]
    pub path: PathBuf,
    #[serde(default)]
    pub assert_paths: Vec<PathBuf>,
    #[serde(default)]
    pub packages: Vec<String>,
}

impl Default for LintConfig {
    fn default() -> Self {
        Self {
            path: default_lint_path(),
            assert_paths: Vec::new(),
            packages: Vec::new(),
        }
    }
}

fn default_lint_path() -> PathBuf {
    PathBuf::from("src")
}

impl Config {
    /// Walk up from `start` looking for `rusttools.toml`.
    pub fn find_from(start: &Path) -> Result<Self, String> {
        match Self::find_file(start) {
            Some(file) => Self::from_file(&file),
            None => Ok(Self::default()),
        }
    }

    pub fn find_file(start: &Path) -> Option<PathBuf> {
        let start = if start.is_file() {
            start.parent().map(Path::to_path_buf).unwrap_or_default()
        } else {
            start.to_path_buf()
        };

        let mut dir: Option<PathBuf> = Some(std::fs::canonicalize(&start).unwrap_or(start));
        while let Some(current) = dir {
            let candidate = current.join(CONFIG_FILE);
            if candidate.is_file() {
                return Some(candidate);
            }
            dir = current.parent().map(Path::to_path_buf);
        }
        None
    }

    pub fn from_file(path: &Path) -> Result<Self, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|error| format!("could not read {}: {error}", path.display()))?;
        Self::parse(&content, &path.display())
    }

    pub fn parse(content: &str, source: &impl Display) -> Result<Self, String> {
        toml::from_str(content).map_err(|error| format!("could not parse {source}: {error}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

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
coverage_exempt = { "rules/docs" = "generated" }
coverage_below_min = ["rules/filelen"]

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
        assert_eq!(config.coverage_exempt["rules/docs"], "generated");
        assert!(config.coverage_below_min.contains("rules/filelen"));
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
    fn from_file_rejects_unknown_lint_field() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("rusttools.toml");
        fs::write(&path, "[lint]\nassert-paths = [\"tests\"]\n").unwrap();

        let error = Config::from_file(&path).unwrap_err();

        assert!(error.contains("unknown field `assert-paths`"));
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
    fn find_from_walks_up() {
        let dir = tempfile::tempdir().unwrap();
        let child = dir.path().join("sub").join("deep");
        fs::create_dir_all(&child).unwrap();
        fs::write(
            dir.path().join("rusttools.toml"),
            r#"internal_crates = ["found_it"]"#,
        )
        .unwrap();

        let config = Config::find_from(&child).unwrap();
        assert_eq!(config.internal_crates, vec!["found_it"]);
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
}
