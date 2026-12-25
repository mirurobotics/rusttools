// standard crates
use std::collections::BTreeSet;
use std::path::Path;
use std::process::{Command, Stdio};

// internal crates
use crate::config::{Config, CONFIG_FILE};
use crate::covgate::policy::required_score;
use crate::llvmcov::{covgate_path, parse_threshold, read_threshold};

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
        let object = object_name(&self.commit, &covgate_path(module));
        let threshold = show(self.root, &object)
            .map(|content| parse_threshold(&content, &object))
            .transpose()?;
        Ok(required_score(&self.config, module, threshold))
    }
}

fn resolve_commit(root: &Path, base_ref: &str) -> Result<String, String> {
    let revision = format!("{base_ref}^{{commit}}");
    let args = ["rev-parse", "--verify", "--quiet", "--end-of-options"];
    git_stdout(
        root,
        &[args.as_slice(), &[&revision]].concat(),
        Stdio::inherit(),
    )?
    .map(|commit| commit.trim().to_string())
    .ok_or_else(|| format!("COVERAGE_BASE {base_ref:?} is not a commit in this repository"))
}

fn read_config(root: &Path, commit: &str) -> Result<Config, String> {
    let config_file = Config::find_file(root);
    let config_dir = config_file.as_deref().and_then(Path::parent);
    let object = object_name(commit, CONFIG_FILE);
    let content = show(config_dir.unwrap_or(root), &object);
    Config::parse(&content.unwrap_or_default(), &object)
}

fn object_name(commit: &str, file: &str) -> String {
    format!("{commit}:./{file}")
}

fn show(dir: &Path, object: &str) -> Option<String> {
    git_stdout(dir, &["show", object], Stdio::null())
        .ok()
        .flatten()
}

fn git_stdout(dir: &Path, args: &[&str], stderr: Stdio) -> Result<Option<String>, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .stderr(stderr)
        .output()
        .map_err(|error| format!("could not run git: {error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok(output.status.success().then_some(stdout))
}

#[cfg(test)]
#[path = "base_tests.rs"]
mod tests;
