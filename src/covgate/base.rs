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
mod tests {
    // standard crates
    use std::fs;

    // internal crates
    use super::*;

    // external crates
    use tempfile::{tempdir, TempDir};

    #[test]
    fn check_not_lowered_compares_with_base_requirement() {
        let exempt = "coverage_exempt = { app = 'x' }";
        let cases = [
            ("exempt", Some(exempt), Some("70"), 0.0, None),
            ("covgate", None, Some("70"), 70.0, None),
            ("under covgate", None, Some("70"), 69.99, Some(70.0)),
            ("covgate over min", None, Some("95"), 79.0, Some(80.0)),
            ("default min", Some(""), None, 79.99, Some(80.0)),
            (
                "base min",
                Some("min_coverage = 90"),
                None,
                89.99,
                Some(90.0),
            ),
            ("at base min", Some("min_coverage = 90"), None, 90.0, None),
            ("floor", Some("min_coverage = 50"), None, 79.99, Some(80.0)),
        ];
        for (name, config, covgate, score, required) in cases {
            let repo = commit_base(config, covgate);
            let expected = required.map(|required| {
                format!(
                    "modules in coverage_below_min have a lower .covgate than HEAD requires:\n  \
                     app: {score}% is below the required {required}%"
                )
            });

            let actual = check(repo.path(), "HEAD", &[("app", score)]).err();

            assert_eq!(expected, actual, "{name}");
        }
    }

    #[test]
    fn check_not_lowered_names_every_lowered_module() {
        let repo = commit_base(None, None);
        let scores = [("app", 70.0), ("new/module", 60.0), ("src", 0.0)];

        let error = check(repo.path(), "HEAD", &scores).unwrap_err();

        assert!(error.contains("app: 70% is below the required 80%"));
        assert!(error.contains("new/module: 60% is below the required 80%"));
        assert!(!error.contains("src:"));
    }

    #[test]
    fn check_not_lowered_reads_config_above_root() {
        let repo = commit_base(Some("coverage_exempt = { app = 'x' }"), None);
        let root = repo.path().join("src");

        assert_eq!(Ok(()), check(&root, "HEAD", &[("app", 60.0)]));
    }

    #[test]
    fn check_not_lowered_skips_git_without_ref_or_scores() {
        let dir = tempdir().unwrap();
        let cases = [
            ("no ref", "", [("app", 0.0)].as_slice()),
            ("no scores", "missing", &[]),
        ];
        for (name, base_ref, scores) in cases {
            assert_eq!(Ok(()), check(dir.path(), base_ref, scores), "{name}");
        }
    }

    #[test]
    fn check_not_lowered_skips_module_without_covgate() {
        let repo = commit_base(None, None);
        let below_min = BTreeSet::from(["app".to_string()]);

        assert_eq!(Ok(()), check_not_lowered(repo.path(), "HEAD", &below_min));
    }

    #[test]
    fn check_not_lowered_fails_on_unresolved_ref() {
        let repo = commit_base(None, None);
        for base_ref in ["missing", "--all", "HEAD:src"] {
            let error = check(repo.path(), base_ref, &[("app", 90.0)]).unwrap_err();
            assert!(error.starts_with("COVERAGE_BASE"), "{base_ref}");
        }
    }

    #[test]
    fn check_not_lowered_fails_on_unreadable_base() {
        let cases = [
            ("config", Some("[[["), None),
            ("covgate", None, Some("abc")),
        ];
        for (name, config, covgate) in cases {
            let repo = commit_base(config, covgate);
            let error = check(repo.path(), "HEAD", &[("app", 90.0)]).unwrap_err();
            assert!(error.starts_with("could not parse"), "{name}");
        }
    }

    #[test]
    fn check_not_lowered_fails_on_malformed_covgate() {
        let repo = commit_base(None, None);
        fs::write(repo.path().join(covgate_path("app")), "abc").unwrap();
        let below_min = BTreeSet::from(["app".to_string()]);

        let error = check_not_lowered(repo.path(), "HEAD", &below_min).unwrap_err();

        assert!(error.starts_with("could not parse"));
    }

    #[test]
    fn check_not_lowered_fails_when_git_cannot_run() {
        let dir = tempdir().unwrap();
        let root = dir.path().join("missing");
        let below_min = BTreeSet::from(["app".to_string()]);

        let error = check_not_lowered(&root, "HEAD", &below_min).unwrap_err();

        assert!(error.starts_with("could not run git"));
    }

    fn check(root: &Path, base_ref: &str, scores: &[(&str, f64)]) -> Result<(), String> {
        for (module, score) in scores {
            let covgate_file = root.join(covgate_path(module));
            fs::create_dir_all(covgate_file.parent().unwrap()).unwrap();
            fs::write(covgate_file, score.to_string()).unwrap();
        }
        let below_min = scores
            .iter()
            .map(|(module, _)| module.to_string())
            .collect();
        check_not_lowered(root, base_ref, &below_min)
    }

    fn commit_base(config: Option<&str>, app_covgate: Option<&str>) -> TempDir {
        let repo = tempdir().unwrap();
        let root = repo.path();
        fs::create_dir_all(root.join("src/app")).unwrap();
        fs::write(root.join("src/.covgate"), "0\n").unwrap();
        if let Some(minimum) = app_covgate {
            fs::write(root.join("src/app/.covgate"), minimum).unwrap();
        }
        if let Some(content) = config {
            fs::write(root.join(CONFIG_FILE), content).unwrap();
        }
        git(root, &["init", "--quiet"]);
        git(root, &["add", "--all"]);
        git(root, &["commit", "--quiet", "--message", "base"]);
        fs::write(root.join(CONFIG_FILE), "").unwrap();
        repo
    }

    fn git(root: &Path, args: &[&str]) {
        let status = Command::new("git")
            .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(root)
            .status()
            .unwrap();
        assert!(status.success());
    }
}
