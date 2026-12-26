// standard crates
use std::fs;

// internal crates
use crate::lint::tests::*;

// external crates
use tempfile::tempdir;

#[test]
fn run_scans_the_configured_path() {
    let dir = tempdir().unwrap();
    write_config(dir.path(), "[lint]\npath = \"app\"\n");
    fs::create_dir(dir.path().join("app")).unwrap();
    let source = "// TODO: fix\nfn f() {}\n";
    fs::write(dir.path().join("app/todo.rs"), source).unwrap();
    let opts = lint_options(None, &[]);
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    let exit_code = run(dir.path(), &opts, record, &mut stdout, &mut stderr);

    assert_eq!(1, exit_code);
    assert!(String::from_utf8(stdout).unwrap().contains("[todoissue]"));
}

#[test]
fn run_path_flag_overrides_config() {
    let dir = tempdir().unwrap();
    write_config(dir.path(), "[lint]\npath = \"app\"\n");
    fs::create_dir(dir.path().join("src")).unwrap();
    let opts = lint_options(Some("src"), &[]);
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    let exit_code = run(dir.path(), &opts, record, &mut stdout, &mut stderr);

    assert_eq!(0, exit_code);
    assert_eq!("", String::from_utf8(stderr).unwrap());
}

#[test]
fn run_checks_the_configured_assert_paths() {
    let dir = tempdir().unwrap();
    write_config(dir.path(), "[lint]\nassert_paths = [\"tests\"]\n");
    fs::create_dir(dir.path().join("src")).unwrap();
    write_field_asserts(&dir.path().join("tests"));
    let opts = lint_options(None, &[]);
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    let exit_code = run(dir.path(), &opts, record, &mut stdout, &mut stderr);

    assert_eq!(1, exit_code);
    let stdout = String::from_utf8(stdout).unwrap();
    assert!(stdout.contains("[field-by-field-assert]"));
}

#[test]
fn run_assert_paths_flag_overrides_config() {
    let dir = tempdir().unwrap();
    write_config(dir.path(), "[lint]\nassert_paths = [\"tests\"]\n");
    fs::create_dir(dir.path().join("src")).unwrap();
    write_field_asserts(&dir.path().join("tests"));
    let opts = lint_options(None, &["src"]);
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    let exit_code = run(dir.path(), &opts, record, &mut stdout, &mut stderr);

    assert_eq!(0, exit_code);
}

#[test]
fn run_scopes_fmt_and_clippy_to_configured_packages() {
    let scoped = |args: &str| args.replacen("clippy", "clippy --package app --package core", 1);
    let clippy_fix = scoped(CLIPPY_FIX_ARGS);
    let clippy = scoped(CLIPPY_ARGS);
    let clippy_panics = scoped(CLIPPY_PANICS_ARGS);
    let fix_invocations = [
        "fmt --package app --package core",
        "machete",
        "audit",
        &clippy_fix,
        &clippy,
        &clippy_panics,
    ];
    let check_invocations = [
        "fmt --package app --package core -- --check",
        "machete",
        "audit",
        &clippy,
        &clippy_panics,
    ];
    let cases = [
        ("fix", true, fix_invocations.to_vec()),
        ("check", false, check_invocations.to_vec()),
    ];
    for (name, fix, expected) in cases {
        let dir = tempdir().unwrap();
        write_config(dir.path(), "[lint]\npackages = [\"app\", \"core\"]\n");

        let LintRun { exit_code, .. } = run_lint(dir.path(), fix, record);

        assert_eq!(0, exit_code, "{name}");
        assert_eq!(expected, invocations(), "{name}");
    }
}

#[test]
fn run_fails_before_any_step_on_a_config_error() {
    let cases = [
        ("malformed", "not toml [[[", "error: could not parse "),
        (
            "unknown rule",
            "exclude = [\"nosuchrule\"]\n",
            "error: unknown lint rule: \"nosuchrule\"\n",
        ),
    ];
    for (name, config, expected) in cases {
        let dir = tempdir().unwrap();
        write_config(dir.path(), config);

        let LintRun {
            exit_code,
            stdout,
            stderr,
        } = run_lint(dir.path(), false, record);

        assert_eq!(1, exit_code, "{name}");
        assert_eq!("", stdout, "{name}");
        assert!(invocations().is_empty(), "{name}");
        assert!(stderr.starts_with(expected), "{name}: {stderr}");
    }
}

fn write_config(dir: &Path, config: &str) {
    fs::write(dir.join("rusttools.toml"), config).unwrap();
}

fn lint_options(path: Option<&str>, assert_paths: &[&str]) -> LintOptions {
    LintOptions {
        path: path.map(PathBuf::from),
        fix: false,
        linter: LinterOptions {
            assert_paths: assert_paths.iter().map(PathBuf::from).collect(),
            ..LinterOptions::default()
        },
    }
}

fn write_field_asserts(dir: &Path) {
    let source = "\
#[test]
fn test_example() {
    let req = get_request();
    assert_eq!(req.call, Call::GetDeployment);
    assert_eq!(req.method, Method::GET);
    assert_eq!(req.path, \"/deployments\");
    assert_eq!(req.url, \"http://mock/deployments\");
}
";
    fs::create_dir(dir).unwrap();
    fs::write(dir.join("test.rs"), source).unwrap();
}
