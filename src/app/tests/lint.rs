// internal crates
use crate::app::*;
use crate::rules::Limits;

#[test]
fn lint_flags_default_to_fixing_src() {
    let expected = LintOptions {
        path: PathBuf::from("src"),
        fix: true,
        linter: LinterOptions {
            config: None,
            assert_paths: Vec::new(),
            limits: Limits::default(),
        },
    };

    assert_eq!(Some(expected), lint_options(&[]));
}

#[test]
fn lint_flags_parse_into_lint_options() {
    let flags = [
        "--path",
        "crates",
        "--no-fix",
        "--config",
        "lint.toml",
        "--funclen-threshold",
        "10",
    ];
    let expected = LintOptions {
        path: PathBuf::from("crates"),
        fix: false,
        linter: LinterOptions {
            config: Some(PathBuf::from("lint.toml")),
            assert_paths: Vec::new(),
            limits: Limits {
                funclen: 10,
                ..Limits::default()
            },
        },
    };

    assert_eq!(Some(expected), lint_options(&flags));
}

fn lint_options(flags: &[&str]) -> Option<LintOptions> {
    let args = [["lint-imports", "lint"].as_slice(), flags].concat();
    match Cli::parse_from(args).command {
        Some(Command::Lint { opts }) => Some(opts),
        _ => None,
    }
}
