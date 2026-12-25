// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

#[test]
fn run_check_mode_returns_zero_for_clean_tree() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("clean.rs"),
        "\
// standard crates
use std::sync::Arc;

fn main() {
    let _ = Arc::new(1);
}
",
    )
    .unwrap();

    let LinterRun {
        exit_code,
        stdout,
        stderr,
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty(), "unexpected stdout: {stdout:?}");
    assert!(stderr.is_empty(), "unexpected stderr: {stderr:?}");
}

#[test]
fn run_check_mode_reports_violations() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("violations.rs"),
        "use crate::app::state::AppState;\n",
    )
    .unwrap();

    let LinterRun {
        exit_code,
        stdout,
        stderr,
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("missing-header"));
    assert!(stdout.contains("violation(s) found."));
    assert!(stderr.is_empty(), "unexpected stderr: {stderr:?}");
}

#[test]
fn run_check_reports_multi_anchor_internal_imports() {
    let dir = tempdir().unwrap();
    let config_path = dir.path().join("rusttools.toml");
    fs::write(&config_path, "internal_crates = []\n").unwrap();
    fs::write(
        dir.path().join("violations.rs"),
        "\
// internal crates
use crate::{concurrent_cache_tests, single_thread_cache_tests};
",
    )
    .unwrap();

    let opts = config_options(config_path);
    let LinterRun {
        exit_code,
        stdout,
        stderr,
    } = run_linter(Some(dir.path()), false, &opts);

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("multi-anchor-internal-import"));
    assert!(stdout.contains("violation(s) found."));
    assert!(stderr.is_empty(), "unexpected stderr: {stderr:?}");
}

#[test]
fn run_fix_mode_rewrites_file_and_reports_count() {
    let dir = tempdir().unwrap();
    let config_path = dir.path().join("rusttools.toml");
    fs::write(&config_path, "internal_crates = []\n").unwrap();
    let file_path = dir.path().join("fix.rs");
    fs::write(
        &file_path,
        "\
use crate::filesys::dir::Dir;
use crate::filesys::Overwrite;
",
    )
    .unwrap();

    let opts = config_options(config_path);
    let LinterRun {
        exit_code,
        stdout,
        stderr,
    } = run_linter(Some(dir.path()), true, &opts);
    let fixed = fs::read_to_string(&file_path).unwrap();

    assert_eq!(exit_code, 0);
    assert!(stdout.contains("fixed:"));
    assert!(stdout.contains("1 file(s) fixed."));
    assert!(fixed.contains("use crate::filesys::{Overwrite, dir::Dir};"));
    assert!(stderr.is_empty(), "unexpected stderr: {stderr:?}");
}

#[test]
fn run_fix_mode_rewrites_nested_relative_path() {
    let fixed = fix_nested_file(
        "src/http",
        "deployments.rs",
        "\
// internal crates
use super::errors::HTTPErr;

fn main() {}
",
    );

    assert!(fixed.contains("use crate::http::errors::HTTPErr;"));
}

#[test]
fn run_fix_mode_rewrites_nested_relative_mod_file() {
    let fixed = fix_nested_file(
        "src/storage",
        "mod.rs",
        "\
// internal crates
use self::errors::StorageErr;
use self::layout::Layout;

fn main() {}
",
    );

    assert!(fixed.contains("use crate::storage::{errors::StorageErr, layout::Layout};"));
}

#[test]
fn run_check_mode_ignores_reexport_shell_mod_rs() {
    let dir = tempdir().unwrap();
    let module_dir = dir.path().join("src/services/deployment");
    let file_path = module_dir.join("mod.rs");
    fs::create_dir_all(&module_dir).unwrap();
    fs::write(
        &file_path,
        "\
mod get;

pub use get::*;
",
    )
    .unwrap();

    let LinterRun {
        exit_code,
        stdout,
        stderr,
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty(), "unexpected stdout: {stdout:?}");
    assert!(stderr.is_empty(), "unexpected stderr: {stderr:?}");
}

#[test]
fn run_fix_mode_preserves_reexport_shell_mod_rs() {
    let dir = tempdir().unwrap();
    let module_dir = dir.path().join("src/services/deployment");
    let file_path = module_dir.join("mod.rs");
    fs::create_dir_all(&module_dir).unwrap();
    fs::write(
        &file_path,
        "\
mod get;

pub use get::*;
",
    )
    .unwrap();

    let original = fs::read_to_string(&file_path).unwrap();
    let LinterRun {
        exit_code,
        stdout,
        stderr,
    } = run_linter(Some(dir.path()), true, &LinterOptions::default());
    let fixed = fs::read_to_string(&file_path).unwrap();

    assert_eq!(exit_code, 0);
    assert_eq!(fixed, original);
    assert!(stdout.contains("0 file(s) fixed."));
    assert!(stderr.is_empty(), "unexpected stderr: {stderr:?}");
}

#[test]
fn run_check_mode_checks_mod_rs_with_code_after_reexports() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("mod.rs"),
        "\
pub use crate::errors::*;

pub struct Storage;
",
    )
    .unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("missing-header"), "{stdout}");
}

#[test]
fn run_fix_mode_fails_when_a_file_cannot_be_written() {
    let dir = tempdir().unwrap();
    let file_path = dir.path().join("lib.rs");
    let source = "use std::fmt::Debug;\n";
    fs::write(&file_path, source).unwrap();
    let mut permissions = fs::metadata(&file_path).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&file_path, permissions).unwrap();

    let LinterRun {
        exit_code,
        stdout,
        stderr,
    } = run_linter(Some(dir.path()), true, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("0 file(s) fixed."), "{stdout}");
    assert!(stderr.contains("error: could not write"), "{stderr}");
    assert_eq!(fs::read_to_string(&file_path).unwrap(), source);
}

#[test]
fn run_warns_and_continues_when_rs_path_is_unreadable() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("broken.rs")).unwrap();
    fs::write(
        dir.path().join("good.rs"),
        "\
// standard crates
use std::fmt::Debug;
",
    )
    .unwrap();

    let LinterRun {
        exit_code, stderr, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 0);
    assert!(stderr.contains("warning: could not read"));
}

#[test]
fn run_prints_import_paths_relative_to_base_dir() {
    let dir = tempdir().unwrap();
    let base_dir = fs::canonicalize(dir.path()).unwrap();
    let src = base_dir.join("src");
    fs::create_dir(&src).unwrap();
    fs::write(src.join("app.rs"), "use crate::app::state::AppState;\n").unwrap();

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let opts = LinterOptions::default();

    let exit_code = run_with_options(
        &base_dir,
        Some(Path::new("src")),
        false,
        &opts,
        &mut stdout,
        &mut stderr,
    );
    let stdout = String::from_utf8(stdout).unwrap();

    assert_eq!(exit_code, 1);
    assert!(
        stdout.starts_with("src/app.rs:1: "),
        "unexpected stdout: {stdout:?}"
    );
}

#[test]
fn run_fix_prints_fixed_paths_relative_to_base_dir() {
    let dir = tempdir().unwrap();
    let base_dir = fs::canonicalize(dir.path()).unwrap();
    let src = base_dir.join("src");
    fs::create_dir(&src).unwrap();
    fs::write(src.join("app.rs"), "use std::fmt::Debug;\n").unwrap();

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let opts = LinterOptions::default();

    let exit_code = run_with_options(
        &base_dir,
        Some(Path::new("src")),
        true,
        &opts,
        &mut stdout,
        &mut stderr,
    );
    let stdout = String::from_utf8(stdout).unwrap();

    assert_eq!(exit_code, 0);
    assert!(
        stdout.starts_with("fixed: src/app.rs\n"),
        "unexpected stdout: {stdout:?}"
    );
}

fn fix_nested_file(nested: &str, file_name: &str, source: &str) -> String {
    let dir = tempdir().unwrap();
    let config_path = dir.path().join("rusttools.toml");
    let nested_dir = dir.path().join(nested);
    let file_path = nested_dir.join(file_name);
    fs::create_dir_all(&nested_dir).unwrap();
    fs::write(&config_path, "internal_crates = []\n").unwrap();
    fs::write(&file_path, source).unwrap();

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run_with_options(
        &nested_dir,
        Some(Path::new(".")),
        true,
        &config_options(config_path),
        &mut stdout,
        &mut stderr,
    );
    let stdout = String::from_utf8(stdout).unwrap();

    assert_eq!(exit_code, 0);
    assert!(stdout.contains("fixed:"));
    assert!(
        stderr.is_empty(),
        "unexpected stderr: {:?}",
        String::from_utf8_lossy(&stderr)
    );
    fs::read_to_string(&file_path).unwrap()
}

fn config_options(config: PathBuf) -> LinterOptions {
    LinterOptions {
        config: Some(config),
        ..LinterOptions::default()
    }
}
