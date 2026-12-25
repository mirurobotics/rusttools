// standard crates
use std::path::{Path, PathBuf};

// external crates
use serde::Deserialize;

const LOWEST_MIN_COVERAGE: f64 = 80.0;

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
    pub fn checked_min_coverage(&self) -> Result<f64, String> {
        let min_coverage = self.min_coverage.unwrap_or(LOWEST_MIN_COVERAGE);
        if !(LOWEST_MIN_COVERAGE..=100.0).contains(&min_coverage) {
            return Err(format!(
                "min_coverage must be between {LOWEST_MIN_COVERAGE} and 100, got {min_coverage}"
            ));
        }
        Ok(min_coverage)
    }

    /// Walk up from `start` looking for `rusttools.toml`.
    pub fn find_from(start: &Path) -> Result<Self, String> {
        let start = if start.is_file() {
            start.parent().map(Path::to_path_buf).unwrap_or_default()
        } else {
            start.to_path_buf()
        };

        let mut dir: Option<PathBuf> = Some(std::fs::canonicalize(&start).unwrap_or(start));
        while let Some(current) = dir {
            let candidate = current.join("rusttools.toml");
            if candidate.is_file() {
                return Self::from_file(&candidate);
            }
            dir = current.parent().map(Path::to_path_buf);
        }
        Ok(Self::default())
    }

    pub fn from_file(path: &Path) -> Result<Self, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|error| format!("could not read {}: {error}", path.display()))?;
        toml::from_str(&content)
            .map_err(|error| format!("could not parse {}: {error}", path.display()))
    }
}

#[cfg(test)]
mod tests;
