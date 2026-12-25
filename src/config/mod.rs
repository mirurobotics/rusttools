// standard crates
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::path::{Path, PathBuf};

// external crates
use serde::Deserialize;

pub const CONFIG_FILE: &str = "rusttools.toml";

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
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
mod tests;
