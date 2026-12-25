// standard crates
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

// external crates
use tempfile::tempdir;

#[test]
fn covgate_measures_with_cargo_llvm_cov() {
    let report = r#"{"data": [{"files": [{"filename": "'$PWD'/src/app/mod.rs",
        "summary": {"regions": {"count": 10, "covered": 9}}}]}]}"#;
    let cases = [
        (None, 1, "could not run cargo llvm-cov"),
        (Some("exit 101".to_string()), 1, "cargo llvm-cov failed"),
        (Some(format!("echo '{report}'")), 0, "✅ app: 90%"),
    ];
    for (cargo_script, exit_code, expected) in cases {
        let dir = tempdir().unwrap();
        if let Some(script) = cargo_script {
            let cargo = dir.path().join("cargo");
            fs::write(&cargo, format!("#!/bin/sh\n{script}\n")).unwrap();
            fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
        }

        let output = Command::new(env!("CARGO_BIN_EXE_lint-imports"))
            .arg("covgate")
            .env("PATH", dir.path())
            .current_dir(dir.path())
            .output()
            .unwrap();

        let stdout = String::from_utf8(output.stdout).unwrap();
        let printed = stdout + &String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(exit_code), "{printed}");
        assert!(printed.contains(expected), "{printed}");
    }
}
