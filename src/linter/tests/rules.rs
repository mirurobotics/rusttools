// standard crates
use std::fs;

// internal crates
use crate::linter::tests::*;

// external crates
use tempfile::tempdir;

#[test]
fn threshold_flags_parse_into_limits() {
    let flags = [
        "--assert-threshold",
        "7",
        "--funclen-threshold",
        "9",
        "--filelen-threshold",
        "11",
    ];
    let limits = linter_options(&flags).limits;
    assert_eq!(
        (limits.field_assert, limits.funclen, limits.filelen),
        (7, 9, 11)
    );
}

#[test]
fn threshold_flags_default_to_limits_default() {
    let parsed = linter_options(&[]).limits;
    let defaults = Limits::default();
    assert_eq!(
        (parsed.field_assert, parsed.funclen, parsed.filelen),
        (4, 30, 300)
    );
    assert_eq!(
        (defaults.field_assert, defaults.funclen, defaults.filelen),
        (4, 30, 300)
    );
}

#[test]
fn run_assert_check_flags_field_by_field_asserts() {
    let dir = tempdir().unwrap();
    write_field_asserts_test(dir.path());

    let (exit_code, stdout, _) = run_linter(None, false, &assert_options(dir.path()));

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

    let (exit_code, stdout, _) = run_linter(None, false, &assert_options(dir.path()));

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}

#[test]
fn run_assert_check_skipped_when_no_paths() {
    let (exit_code, stdout, _) = run_linter(None, false, &linter_options(&[]));

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}

#[test]
fn run_funclen_check_reports_over_limit_fn() {
    let dir = tempdir().unwrap();
    write_over_limit_fn(dir.path());

    let (exit_code, stdout, _) = run_linter(Some(dir.path()), false, &funclen_options(3));

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("function `long` is 4 lines (limit 3) [funclen]"));
    assert!(stdout.contains("violation(s) found."));
}

#[test]
fn run_funclen_check_fails_in_fix_mode() {
    let dir = tempdir().unwrap();
    write_over_limit_fn(dir.path());

    let (exit_code, stdout, _) = run_linter(Some(dir.path()), true, &funclen_options(3));

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("[funclen]"));
}

#[test]
fn run_funclen_check_clean_under_limit() {
    let dir = tempdir().unwrap();
    write_over_limit_fn(dir.path());

    let (exit_code, stdout, _) = run_linter(Some(dir.path()), false, &funclen_options(50));

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}

#[test]
fn run_filelen_check_reports_file_over_default_limit() {
    let dir = tempdir().unwrap();
    let source = "const _: u8 = 0;\n".repeat(301);
    fs::write(dir.path().join("long.rs"), source).unwrap();

    let (exit_code, stdout, _) = run_linter(Some(dir.path()), false, &linter_options(&[]));

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("file is 301 lines (limit 300) [filelen]"));
}

#[test]
fn run_filelen_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    let source = "const _: u8 = 0;\n".repeat(301);
    fs::write(dir.path().join("long.rs"), source).unwrap();

    let (exit_code, stdout, _) = run_linter(None, false, &assert_options(dir.path()));

    assert_eq!(exit_code, 0);
    assert!(stdout.is_empty());
}

#[test]
fn run_todoissue_check_reports_todo_without_link() {
    let dir = tempdir().unwrap();
    let source = "// TODO: fix\nfn f() {}\n";
    fs::write(dir.path().join("todo.rs"), source).unwrap();

    let (exit_code, stdout, _) = run_linter(Some(dir.path()), false, &linter_options(&[]));

    assert_eq!(exit_code, 1);
    assert!(stdout.contains(":1: TODO comment must include an issue link"));
    assert!(stdout.contains("(an http or https URL) [todoissue]"));
}

#[test]
fn run_todoissue_check_skips_assert_paths() {
    let dir = tempdir().unwrap();
    let source = "// TODO: fix\nfn f() {}\n";
    fs::write(dir.path().join("todo.rs"), source).unwrap();

    let (exit_code, stdout, _) = run_linter(None, false, &assert_options(dir.path()));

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

    let (exit_code, stdout, _) = run_linter(Some(dir.path()), false, &linter_options(&[]));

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

    let (exit_code, stdout, _) = run_linter(Some(dir.path()), false, &linter_options(&[]));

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

    let (exit_code, stdout, _) = run_linter(None, false, &assert_options(dir.path()));

    assert_eq!(exit_code, 1);
    assert!(stdout.contains("field-by-field-assert"));
    assert!(stdout.contains("\n1 violation(s) found."));
    assert!(!stdout.contains("broken.rs"));
}

fn assert_options(dir: &Path) -> LinterOptions {
    let mut opts = linter_options(&[]);
    opts.assert_paths = vec![dir.to_path_buf()];
    opts
}

fn write_field_asserts_test(dir: &Path) {
    fs::write(
        dir.join("test.rs"),
        r#"
#[test]
fn test_example() {
    let req = get_request();
    assert_eq!(req.call, Call::GetDeployment);
    assert_eq!(req.method, Method::GET);
    assert_eq!(req.path, "/deployments");
    assert_eq!(req.url, "http://mock/deployments");
}
"#,
    )
    .unwrap();
}

fn funclen_options(funclen_threshold: usize) -> LinterOptions {
    let mut opts = linter_options(&[]);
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
