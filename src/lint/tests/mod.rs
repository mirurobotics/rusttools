mod config;

// standard crates
use std::cell::RefCell;
use std::ffi::OsStr;
use std::fs;

// internal crates
use crate::lint::*;

// external crates
use tempfile::tempdir;

const CLIPPY_FIX_ARGS: &str = "clippy --fix --allow-dirty --all-targets -- \
    -D warnings -A clippy::disallowed_macros";
const CLIPPY_ARGS: &str = "clippy --no-deps --all-targets -- \
    -D warnings -A clippy::disallowed_macros";
const CLIPPY_PANICS_ARGS: &str = "clippy --no-deps -- \
    -D clippy::panic \
    -D clippy::unreachable \
    -D clippy::todo \
    -D clippy::unimplemented \
    -D clippy::unwrap_used \
    -D clippy::expect_used \
    -D clippy::indexing_slicing \
    -D clippy::string_slice \
    -D clippy::disallowed_macros";
const FIX_INVOCATIONS: [&str; 6] = [
    "fmt",
    "machete",
    "audit",
    CLIPPY_FIX_ARGS,
    CLIPPY_ARGS,
    CLIPPY_PANICS_ARGS,
];
const CHECK_INVOCATIONS: [&str; 5] = [
    "fmt -- --check",
    "machete",
    "audit",
    CLIPPY_ARGS,
    CLIPPY_PANICS_ARGS,
];

const STEP_OUTPUT: &str = "\
Running custom linter...
Running cargo fmt...
Running cargo machete...
Running cargo audit...
Running cargo clippy...

Timings
-------
";

thread_local! {
    static INVOCATIONS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

#[test]
fn run_prints_each_step_then_timings() {
    let dir = tempdir().unwrap();

    let LintRun {
        exit_code,
        stdout,
        stderr,
    } = run_lint(dir.path(), false, record);

    assert_eq!(0, exit_code);
    assert!(stdout.starts_with(STEP_OUTPUT));
    assert!(stdout.contains("\ntotal "));
    assert!(stdout.ends_with("Lint complete\n"));
    assert_eq!("", stderr);
}

#[test]
fn run_fixes_then_checks_by_default() {
    let dir = tempdir().unwrap();

    let LintRun {
        exit_code, stdout, ..
    } = run_lint(dir.path(), true, record);

    assert_eq!(0, exit_code);
    assert_eq!(FIX_INVOCATIONS.to_vec(), invocations());
    assert!(stdout.contains("0 file(s) fixed."));
}

#[test]
fn run_with_no_fix_only_checks() {
    let dir = tempdir().unwrap();

    let LintRun {
        exit_code, stdout, ..
    } = run_lint(dir.path(), false, record);

    assert_eq!(0, exit_code);
    assert_eq!(CHECK_INVOCATIONS.to_vec(), invocations());
    assert!(!stdout.contains("file(s) fixed."));
}

#[test]
fn run_runs_remaining_steps_after_a_step_fails() {
    let dir = tempdir().unwrap();

    let LintRun {
        exit_code,
        stdout,
        stderr,
    } = run_lint(dir.path(), false, fail_machete);

    assert_eq!(1, exit_code);
    assert_eq!(CHECK_INVOCATIONS.to_vec(), invocations());
    assert!(!stdout.contains("Lint complete"));
    assert_eq!(
        "error: cargo machete failed\nlint failed: cargo machete\n",
        stderr
    );
}

#[test]
fn run_skips_clippy_check_when_clippy_fix_fails() {
    let dir = tempdir().unwrap();

    let LintRun {
        exit_code, stderr, ..
    } = run_lint(dir.path(), true, fail_clippy_fix);

    assert_eq!(1, exit_code);
    assert_eq!(FIX_INVOCATIONS[..4].to_vec(), invocations());
    assert_eq!(
        "error: clippy --fix failed\nlint failed: cargo clippy\n",
        stderr
    );
}

#[test]
fn run_fails_when_custom_linter_fails() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("src");
    let source = "// TODO: fix\nfn f() {}\n";
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("todo.rs"), source).unwrap();

    let LintRun {
        exit_code, stderr, ..
    } = run_lint(dir.path(), false, record);

    assert_eq!(1, exit_code);
    assert_eq!(CHECK_INVOCATIONS.to_vec(), invocations());
    assert_eq!(
        "error: custom linter failed\nlint failed: custom linter\n",
        stderr
    );
}

#[test]
fn run_passes_linter_options_to_custom_linter() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("src");
    let source = "fn total() -> u32 {\n    let first = 1;\n    first + 1\n}\n";
    fs::create_dir(&src).unwrap();
    fs::write(src.join("total.rs"), source).unwrap();
    let mut linter = LinterOptions::default();
    linter.limits.funclen = 1;
    let opts = LintOptions {
        path: Some(PathBuf::from("src")),
        fix: false,
        linter,
    };
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    let exit_code = run(dir.path(), &opts, record, &mut stdout, &mut stderr);

    assert_eq!(1, exit_code);
    assert!(String::from_utf8(stdout).unwrap().contains("[funclen]"));
}

#[test]
fn run_fails_when_path_is_not_a_directory() {
    let dir = tempdir().unwrap();
    let opts = LintOptions {
        path: Some(PathBuf::from("srcc")),
        fix: false,
        linter: LinterOptions::default(),
    };
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    let exit_code = run(dir.path(), &opts, record, &mut stdout, &mut stderr);

    assert_eq!(1, exit_code);
    assert_eq!(
        "error: srcc is not a directory\nlint failed: custom linter\n",
        String::from_utf8(stderr).unwrap()
    );
}

#[test]
fn run_cargo_passes_when_cargo_succeeds() {
    let dir = tempdir().unwrap();

    assert_eq!(Ok(()), run_cargo(dir.path(), &["--version"]));
}

#[test]
fn run_cargo_fails_when_cargo_fails() {
    let dir = tempdir().unwrap();

    assert!(run_cargo(dir.path(), &["no-such-command"]).is_err());
}

#[test]
fn run_cargo_fails_when_cargo_cannot_start() {
    let dir = tempdir().unwrap();
    let missing = dir.path().join("missing");

    assert!(run_cargo(&missing, &["--version"]).is_err());
}

#[test]
fn cargo_command_runs_in_base_dir_without_pkg_name() {
    let root = Path::new("repo");
    let expected = (
        OsStr::new("cargo"),
        vec![OsStr::new("machete")],
        Some(root),
        vec![(OsStr::new("CARGO_PKG_NAME"), None)],
    );

    let command = cargo_command(root, &["machete"]);

    let actual = (
        command.get_program(),
        command.get_args().collect::<Vec<_>>(),
        command.get_current_dir(),
        command.get_envs().collect::<Vec<_>>(),
    );
    assert_eq!(expected, actual);
}

#[test]
fn write_timings_aligns_each_step_and_total() {
    let steps = [
        StepResult {
            name: "cargo fmt",
            elapsed: Duration::from_millis(1200),
            failed: false,
        },
        StepResult {
            name: "cargo clippy",
            elapsed: Duration::from_millis(3400),
            failed: true,
        },
    ];
    let expected = "
Timings
-------
cargo fmt           1.2s
cargo clippy        3.4s
total               4.7s
";
    let mut stdout = Vec::new();

    write_timings(&mut stdout, &steps, Duration::from_millis(4700));

    assert_eq!(expected, String::from_utf8(stdout).unwrap());
}

#[test]
fn format_duration_rounds_to_tenths_then_minutes() {
    let cases = [
        ("zero", Duration::ZERO, "0.0s"),
        ("rounds to tenths", Duration::from_millis(1240), "1.2s"),
        ("under a minute", Duration::from_millis(59_940), "59.9s"),
        ("rounds up", Duration::from_millis(59_960), "1m00s"),
        ("minutes", Duration::from_millis(125_400), "2m05s"),
    ];
    for (name, elapsed, expected) in cases {
        assert_eq!(expected, format_duration(elapsed), "{name}");
    }
}

struct LintRun {
    exit_code: i32,
    stdout: String,
    stderr: String,
}

fn run_lint(dir: &Path, fix: bool, cargo: fn(&Path, &[&str]) -> Result<(), String>) -> LintRun {
    INVOCATIONS.set(Vec::new());
    fs::create_dir_all(dir.join("src")).unwrap();
    let opts = LintOptions {
        path: Some(PathBuf::from("src")),
        fix,
        linter: LinterOptions::default(),
    };
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run(dir, &opts, cargo, &mut stdout, &mut stderr);
    LintRun {
        exit_code,
        stdout: String::from_utf8(stdout).unwrap(),
        stderr: String::from_utf8(stderr).unwrap(),
    }
}

fn invocations() -> Vec<String> {
    INVOCATIONS.take()
}

fn fail_machete(dir: &Path, args: &[&str]) -> Result<(), String> {
    record(dir, args)?;
    match args {
        ["machete"] => Err("cargo machete failed".to_string()),
        _ => Ok(()),
    }
}

fn fail_clippy_fix(dir: &Path, args: &[&str]) -> Result<(), String> {
    record(dir, args)?;
    match args {
        ["clippy", "--fix", ..] => Err("clippy --fix failed".to_string()),
        _ => Ok(()),
    }
}

fn record(_: &Path, args: &[&str]) -> Result<(), String> {
    INVOCATIONS.with_borrow_mut(|invocations| invocations.push(args.join(" ")));
    Ok(())
}
