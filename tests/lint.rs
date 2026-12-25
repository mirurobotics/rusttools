// standard crates
use std::fs;
use std::process::Command;

// external crates
use tempfile::tempdir;

#[test]
fn lint_fails_when_cargo_cannot_run() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("src")).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_lint-imports"))
        .args(["lint", "--no-fix"])
        .env("PATH", dir.path())
        .current_dir(dir.path())
        .output()
        .unwrap();

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr.contains("could not run cargo machete"), "{stderr}");
}
