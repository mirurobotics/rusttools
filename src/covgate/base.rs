// standard crates
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

// internal crates
use crate::config::{Config, CONFIG_FILE};
use crate::covgate::policy::required_score;
use crate::llvmcov::{covgate_path, parse_threshold, read_threshold};

pub const COVERAGE_BASE: &str = "COVERAGE_BASE";

pub fn check_not_lowered(
    root: &Path,
    base_ref: &str,
    below_min: &BTreeSet<String>,
) -> Result<(), String> {
    if base_ref.is_empty() || below_min.is_empty() {
        return Ok(());
    }
    let base = Base::read(root, base_ref)?;
    let mut lowered = String::new();
    for module in below_min {
        let Some(score) = read_threshold(&root.join(covgate_path(module)))? else {
            continue;
        };
        let required = base.required_score(module)?;
        if let Some(required) = required.filter(|required| score < *required) {
            lowered += &format!("\n  {module}: {score}% is below the required {required}%");
        }
    }
    if lowered.is_empty() {
        return Ok(());
    }
    Err(format!(
        "modules in coverage_below_min have a lower .covgate than {base_ref} requires:{lowered}"
    ))
}

struct Base<'a> {
    root: &'a Path,
    commit: String,
    config: Config,
}

impl<'a> Base<'a> {
    fn read(root: &'a Path, base_ref: &str) -> Result<Self, String> {
        let commit = resolve_commit(root, base_ref)?;
        let config = read_config(root, &commit)?;
        Ok(Self {
            root,
            commit,
            config,
        })
    }

    fn required_score(&self, module: &str) -> Result<Option<f64>, String> {
        let file = covgate_path(module);
        let threshold = read_file(self.root, &self.commit, &file)?
            .map(|content| parse_threshold(&content, &object_name(&self.commit, &file)))
            .transpose()?;
        Ok(required_score(&self.config, module, threshold))
    }
}

fn resolve_commit(root: &Path, base_ref: &str) -> Result<String, String> {
    let revision = format!("{base_ref}^{{commit}}");
    let args = ["rev-parse", "--verify", "--end-of-options", &revision];
    let commit = run_git(root, &args)
        .map_err(|error| format!("could not resolve {COVERAGE_BASE} {base_ref:?}: {error}"))?;
    Ok(commit.trim().to_string())
}

fn read_config(root: &Path, commit: &str) -> Result<Config, String> {
    for dir in root.ancestors() {
        if let Some(content) = read_file(dir, commit, CONFIG_FILE)? {
            return Config::parse(&content, &object_name(commit, CONFIG_FILE));
        }
        if dir.join(".git").exists() {
            break;
        }
    }
    Ok(Config::default())
}

fn read_file(dir: &Path, commit: &str, file: &str) -> Result<Option<String>, String> {
    if run_git(dir, &["ls-tree", "--name-only", commit, "--", file])?.is_empty() {
        return Ok(None);
    }
    run_git(dir, &["show", &object_name(commit, file)]).map(Some)
}

fn object_name(commit: &str, file: &str) -> String {
    format!("{commit}:./{file}")
}

fn run_git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .map_err(|error| format!("could not run git: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git {} failed: {}", args[0], stderr.trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
#[path = "base_tests.rs"]
mod tests;
