// standard crates
use std::fs;
use std::process::Command;

// external crates
use tempfile::tempdir;

#[test]
fn covgate_reads_coverage_base() {
    let dir = tempdir().unwrap();
    let config = "coverage_below_min = ['app']";
    fs::write(dir.path().join("rusttools.toml"), config).unwrap();
    let cases = [
        (None, "cargo llvm-cov failed"),
        (Some("missing"), "COVERAGE_BASE \"missing\""),
    ];
    for (base_ref, expected) in cases {
        let output = Command::new(env!("CARGO_BIN_EXE_lint-imports"))
            .arg("covgate")
            .env_remove("COVERAGE_BASE")
            .envs(base_ref.map(|base_ref| ("COVERAGE_BASE", base_ref)))
            .current_dir(dir.path())
            .output()
            .unwrap();

        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(1), "{base_ref:?}");
        assert!(stderr.contains(expected), "{stderr}");
    }
}
