// internal crates
use crate::app::*;
use crate::rules::Limits;

#[test]
fn lint_flags_default_to_fixing_without_a_path() {
    let expected = LintOptions {
        path: None,
        fix: true,
        linter: LinterOptions::default(),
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
        path: Some(PathBuf::from("crates")),
        fix: false,
        linter: LinterOptions {
            config: Some(PathBuf::from("lint.toml")),
            limits: Limits {
                funclen: 10,
                ..Limits::default()
            },
            ..LinterOptions::default()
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
