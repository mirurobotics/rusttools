// standard crates
use std::fs;

// internal crates
use crate::covgate::base::*;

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
fn check_not_lowered_reads_given_commit() {
    let repo = commit_base(Some("min_coverage = 90"), Some("85"));
    fs::write(repo.path().join("src/app/.covgate"), "70").unwrap();
    git(
        repo.path(),
        &["commit", "--quiet", "--all", "--message", "head"],
    );

    let error = check(repo.path(), "HEAD^1", &[("app", 84.0), ("new", 89.0)]).unwrap_err();

    assert!(error.contains("app: 84% is below the required 85%"));
    assert!(error.contains("new: 89% is below the required 90%"));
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
    fs::write(root.join(CONFIG_FILE), "").unwrap();

    assert_eq!(Ok(()), check(&root, "HEAD", &[("app", 60.0)]));
}

#[test]
fn check_not_lowered_prefers_nearest_config() {
    let repo = commit_base(Some("min_coverage = 90"), None);
    let root = repo.path().join("src");
    fs::write(root.join(CONFIG_FILE), "coverage_exempt = { app = 'x' }").unwrap();
    git(&root, &["add", "--all"]);
    git(&root, &["commit", "--quiet", "--message", "nearer"]);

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
        assert!(error.contains("COVERAGE_BASE"), "{base_ref}");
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
fn check_not_lowered_fails_on_missing_object() {
    let cases = [
        ("HEAD:src/app/.covgate", "git show failed"),
        ("HEAD^{tree}", "git ls-tree failed"),
    ];
    for (revision, expected) in cases {
        let repo = commit_base(None, Some("85"));
        let object = run_git(repo.path(), &["rev-parse", revision]).unwrap();
        let object_file = format!(".git/objects/{}/{}", &object[..2], object[2..].trim());
        fs::remove_file(repo.path().join(object_file)).unwrap();

        let error = check(repo.path(), "HEAD", &[("app", 90.0)]).unwrap_err();

        assert!(error.starts_with(expected), "{error}");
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

    assert!(error.contains("could not run git"));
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
        .args(args)
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .status()
        .unwrap();
    assert!(status.success());
}
