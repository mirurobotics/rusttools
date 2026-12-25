// standard crates
use std::fs;
use std::path::{Path, PathBuf};

// internal crates
use crate::covratchet::*;

// external crates
use tempfile::tempdir;

#[test]
fn run_raises_minimum_below_coverage() {
    let dir = tempdir().unwrap();
    let cases = [("minimum", "90\n", 90.0), ("zero", "0\n", 0.0)];
    for (name, content, minimum) in cases {
        let covgate_file = write_covgate(dir.path(), content);
        let modules = [module(&covgate_file, Some(minimum), 95.5)];
        let line = format!("⬆️  app: {minimum}% → 95.5%");

        let RatchetRun { exit_code, stdout } = ratchet(&modules);
        let written = fs::read_to_string(&covgate_file).unwrap();

        assert_eq!((0, "95.5\n"), (exit_code, written.as_str()), "{name}");
        assert!(stdout.contains(&line), "{name}");
        assert!(stdout.contains("Updated: 1, Unchanged: 0"), "{name}");
    }
}

#[test]
fn run_keeps_minimum_above_coverage() {
    let dir = tempdir().unwrap();
    let covgate_file = write_covgate(dir.path(), "90\n");
    let modules = [module(&covgate_file, Some(90.0), 85.0)];

    let RatchetRun { exit_code, stdout } = ratchet(&modules);

    assert_eq!(0, exit_code);
    assert_eq!("90\n", fs::read_to_string(&covgate_file).unwrap());
    assert!(stdout.contains("─  app: 85% (threshold: 90%)"));
    assert!(stdout.contains("Done. Updated: 0, Unchanged: 1"));
}

#[test]
fn run_keeps_minimum_equal_to_coverage() {
    let dir = tempdir().unwrap();
    let covgate_file = write_covgate(dir.path(), "90\n");
    let modules = [module(&covgate_file, Some(90.0), 90.0)];

    let RatchetRun { exit_code, .. } = ratchet(&modules);

    assert_eq!(0, exit_code);
    assert_eq!("90\n", fs::read_to_string(&covgate_file).unwrap());
}

#[test]
fn run_writes_new_covgate() {
    let dir = tempdir().unwrap();
    let covgate_file = dir.path().join(".covgate");
    let modules = [module(&covgate_file, None, 80.0)];

    let RatchetRun { exit_code, stdout } = ratchet(&modules);

    assert_eq!(0, exit_code);
    assert_eq!("80\n", fs::read_to_string(&covgate_file).unwrap());
    assert!(stdout.contains("🆕 app: 80%"));
    assert!(stdout.contains("Done. Updated: 1, Unchanged: 0"));
}

#[test]
fn run_skips_new_covgate_below_minimum_or_in_config() {
    let dir = tempdir().unwrap();
    let covgate_file = dir.path().join(".covgate");
    let cases = [
        ("", 79.99),
        ("min_coverage = 90", 89.99),
        ("coverage_exempt.app = 'x'", 95.0),
        ("coverage_below_min = ['app']", 95.0),
    ];
    for (config, coverage) in cases {
        let modules = [module(&covgate_file, None, coverage)];
        let line = format!("─  app: {coverage}% (no .covgate)");

        let RatchetRun { exit_code, stdout } = ratchet_config(&modules, config);

        assert_eq!((0, false), (exit_code, covgate_file.exists()), "{config}");
        assert!(stdout.contains(&line), "{config}");
    }
}

#[test]
fn run_fails_when_covgate_file_cannot_be_written() {
    let dir = tempdir().unwrap();
    let covgate_file = dir.path().join("missing/.covgate");
    let modules = [module(&covgate_file, Some(90.0), 95.5)];

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run(&modules, &policy(""), &mut stdout, &mut stderr);

    assert_eq!(1, exit_code);
    assert!(!stderr.is_empty());
    assert!(!String::from_utf8(stdout).unwrap().contains("Done."));
}

fn write_covgate(dir: &Path, content: &str) -> PathBuf {
    let covgate_file = dir.join(".covgate");
    fs::write(&covgate_file, content).unwrap();
    covgate_file
}

fn module(covgate_file: &Path, threshold: Option<f64>, coverage: f64) -> ModuleCoverage {
    ModuleCoverage {
        name: "app".to_string(),
        covgate_file: covgate_file.to_path_buf(),
        threshold,
        coverage,
    }
}

struct RatchetRun {
    exit_code: i32,
    stdout: String,
}

fn ratchet(modules: &[ModuleCoverage]) -> RatchetRun {
    ratchet_config(modules, "")
}

fn ratchet_config(modules: &[ModuleCoverage], config: &str) -> RatchetRun {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run(modules, &policy(config), &mut stdout, &mut stderr);
    RatchetRun {
        exit_code,
        stdout: String::from_utf8(stdout).unwrap(),
    }
}

fn policy(config: &str) -> CoveragePolicy {
    CoveragePolicy::from_config(toml::from_str(config).unwrap()).unwrap()
}
