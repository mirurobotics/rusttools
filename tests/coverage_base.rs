// standard crates
use std::fs;
use std::process::Command;

// external crates
use tempfile::tempdir;

#[test]
fn covgate_fails_on_unresolved_coverage_base() {
    let dir = tempdir().unwrap();
    let config = "coverage_below_min = ['app']";
    fs::write(dir.path().join("rusttools.toml"), config).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_lint-imports"))
        .arg("covgate")
        .env("COVERAGE_BASE", "missing")
        .current_dir(dir.path())
        .output()
        .unwrap();

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr.contains("COVERAGE_BASE \"missing\""), "{stderr}");
}
