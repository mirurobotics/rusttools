// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

#[test]
fn run_assert_check_flags_field_by_field_asserts() {
    let dir = tempdir().unwrap();
    write_field_asserts_test(dir.path());

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(None, false, &assert_options(dir.path()));

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("field-by-field-assert"));
    assert!(stdout.contains("`req`"));
}

#[test]
fn run_assert_check_clean_when_below_threshold() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("test.rs"),
        r#"
#[test]
fn test_example() {
    assert_eq!(req.call, Call::GetDeployment);
    assert_eq!(req.method, Method::GET);
}
"#,
    )
    .unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(None, false, &assert_options(dir.path()));

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}

#[test]
fn run_assert_check_skipped_when_no_paths() {
    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(None, false, &LinterOptions::default());

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}

#[test]
fn run_funclen_check_reports_over_limit_fn() {
    let dir = tempdir().unwrap();
    write_over_limit_fn(dir.path());

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &funclen_options(3));

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("function `long` is 4 lines (limit 3) [funclen]"));
    assert!(stdout.contains("violation(s) found."));
}

#[test]
fn run_funclen_check_fails_in_fix_mode() {
    let dir = tempdir().unwrap();
    write_over_limit_fn(dir.path());

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), true, &funclen_options(3));

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("[funclen]"));
}

#[test]
fn run_funclen_check_clean_under_limit() {
    let dir = tempdir().unwrap();
    write_over_limit_fn(dir.path());

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &funclen_options(50));

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}

#[test]
fn run_filelen_check_reports_file_over_default_limit() {
    let dir = tempdir().unwrap();
    let source = "const _: u8 = 0;\n".repeat(301);
    fs::write(dir.path().join("long.rs"), source).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("file is 301 lines (limit 300) [filelen]"));
}

#[test]
fn run_filelen_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    let source = "const _: u8 = 0;\n".repeat(301);
    fs::write(dir.path().join("long.rs"), source).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(None, false, &assert_options(dir.path()));

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}

#[test]
fn run_todoissue_check_reports_todo_without_link() {
    let dir = tempdir().unwrap();
    let source = "// TODO: fix\nfn f() {}\n";
    fs::write(dir.path().join("todo.rs"), source).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":1: TODO comment must include an issue link"));
    assert!(stdout.contains("(an http or https URL) [todoissue]"));
}

#[test]
fn run_prints_rule_paths_relative_to_base_dir() {
    let dir = tempdir().unwrap();
    let base_dir = fs::canonicalize(dir.path()).unwrap();
    let src = base_dir.join("src");
    fs::create_dir(&src).unwrap();
    fs::write(src.join("todo.rs"), "// TODO: fix\nfn f() {}\n").unwrap();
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
    assert!(stdout.starts_with("src/todo.rs:1: "));
}

#[test]
fn run_prints_assert_paths_relative_to_base_dir() {
    let dir = tempdir().unwrap();
    let base_dir = fs::canonicalize(dir.path()).unwrap();
    let tests = base_dir.join("tests");
    fs::create_dir(&tests).unwrap();
    write_field_asserts_test(&tests);
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let opts = LinterOptions {
        assert_paths: vec![PathBuf::from("tests")],
        ..LinterOptions::default()
    };

    let exit_code = run_with_options(&base_dir, None, false, &opts, &mut stdout, &mut stderr);
    let stdout = String::from_utf8(stdout).unwrap();

    assert_eq!(exit_code, 1);
    assert!(stdout.starts_with("tests/test.rs:"));
}

#[test]
fn run_todoissue_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    let source = "// TODO: fix\nfn f() {}\n";
    fs::write(dir.path().join("todo.rs"), source).unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(None, false, &assert_options(dir.path()));

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}

#[test]
fn run_check_mode_allows_marked_reexport_shell() {
    let dir = tempdir().unwrap();
    let module_dir = dir.path().join("src/services/deployment");
    fs::create_dir_all(&module_dir).unwrap();
    fs::write(
        module_dir.join("mod.rs"),
        "// lint:allow(filelen)\nmod get;\n\npub use get::*;\n",
    )
    .unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}

#[test]
fn run_check_mode_checks_imports_after_allow_marker() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("marked.rs"),
        "// lint:allow(filelen)\nuse std::sync::Arc;\n",
    )
    .unwrap();

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("missing-header"));
}

#[test]
fn run_skips_unparseable_rs_file_and_continues() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("broken.rs"),
        "this is not valid rust at all {{{",
    )
    .unwrap();
    write_field_asserts_test(dir.path());

    let LinterRun {
        exit_code, stdout, ..
    } = run_linter(None, false, &assert_options(dir.path()));

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("field-by-field-assert"));
    assert!(stdout.contains("\n1 violation(s) found."));
    assert!(!stdout.contains("broken.rs"));
}

#[cfg(unix)]
#[test]
fn run_warns_and_continues_when_rs_symlink_dangles() {
    let dir = tempdir().unwrap();
    let link = dir.path().join("dangling.rs");
    std::os::unix::fs::symlink(dir.path().join("missing"), &link).unwrap();
    fs::write(dir.path().join("todo.rs"), "// TODO: fix\nfn f() {}\n").unwrap();

    let LinterRun {
        exit_code,
        stdout,
        stderr,
    } = run_linter(Some(dir.path()), false, &LinterOptions::default());

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("todo.rs:1: "));
    assert!(stdout.contains("[todoissue]"));
    assert!(stderr.contains("warning: could not read "));
    assert!(stderr.contains("dangling.rs"));
}

fn assert_options(dir: &Path) -> LinterOptions {
    LinterOptions {
        assert_paths: vec![dir.to_path_buf()],
        ..LinterOptions::default()
    }
}

fn funclen_options(funclen_threshold: usize) -> LinterOptions {
    let mut opts = LinterOptions::default();
    opts.limits.funclen = funclen_threshold;
    opts
}

fn write_over_limit_fn(dir: &Path) {
    fs::write(
        dir.join("long.rs"),
        "\
// standard crates
use std::sync::Arc;

fn long() {
    let _ = Arc::new(1);
    let _ = Arc::new(2);
    let _ = Arc::new(3);
    let _ = Arc::new(4);
}
",
    )
    .unwrap();
}
