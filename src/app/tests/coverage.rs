// internal crates
use crate::app::*;

// external crates
use clap::error::ErrorKind;
use clap::CommandFactory;
use tempfile::tempdir;

#[test]
fn subcommands_parse_into_command() {
    let covgate = Cli::parse_from(["lint-imports", "covgate"]).command;
    let covratchet = Cli::parse_from(["lint-imports", "covratchet"]).command;

    assert!(matches!(
        covgate,
        Some(Command::Coverage(CoverageCommand::Covgate { .. }))
    ));
    assert!(matches!(
        covratchet,
        Some(Command::Coverage(CoverageCommand::Covratchet { .. }))
    ));
}

#[test]
fn subcommands_pass_args_after_double_dash_verbatim() {
    let llvm_cov_args = ["--", "--skip", "foo"].map(String::from).to_vec();
    let cases = [
        (
            "covgate",
            CoverageCommand::Covgate {
                opts: CovgateOptions::default(),
                llvm_cov_args: llvm_cov_args.clone(),
            },
        ),
        ("covratchet", CoverageCommand::Covratchet { llvm_cov_args }),
    ];
    for (name, expected) in cases {
        let args = ["lint-imports", name, "--", "--", "--skip", "foo"];

        let command = Cli::parse_from(args).command;

        assert_eq!(Some(Command::Coverage(expected)), command, "{name}");
    }
}

#[test]
fn covgate_flags_parse_next_to_llvm_cov_args() {
    let args = [
        "lint-imports",
        "covgate",
        "--no-tightness",
        "--",
        "--skip",
        "foo",
    ];
    let expected = CoverageCommand::Covgate {
        opts: CovgateOptions {
            tightness: false,
            ..CovgateOptions::default()
        },
        llvm_cov_args: ["--skip", "foo"].map(String::from).to_vec(),
    };

    let command = Cli::parse_from(args).command;

    assert_eq!(Some(Command::Coverage(expected)), command);
}

#[test]
fn cli_definition_is_valid() {
    Cli::command().debug_assert();
}

#[test]
fn covgate_flags_default_to_covgate_options_default() {
    assert_eq!(Some(CovgateOptions::default()), covgate_options(&[]));
}

#[test]
fn covgate_flags_parse_into_covgate_options() {
    let flags = ["--no-tightness", "--tightness-tolerance", "1.5"];
    let expected = CovgateOptions {
        tightness: false,
        tightness_tolerance: 1.5,
    };

    assert_eq!(Some(expected), covgate_options(&flags));
}

#[test]
fn covgate_accepts_percent_bounds() {
    for (raw, threshold) in [("0", 0.0), ("100", 100.0)] {
        let expected = CovgateOptions {
            tightness_tolerance: threshold,
            ..CovgateOptions::default()
        };

        let opts = covgate_options(&["--tightness-tolerance", raw]);

        assert_eq!(Some(expected), opts, "{raw}");
    }
}

#[test]
fn covgate_rejects_invalid_percent() {
    let cases = [
        ("tolerance not a number", "--tightness-tolerance=abc"),
        ("tolerance below 0", "--tightness-tolerance=-1"),
        ("tolerance above 100", "--tightness-tolerance=100.01"),
    ];
    for (name, flag) in cases {
        let parsed = Cli::try_parse_from(["lint-imports", "covgate", flag]);
        let kind = parsed.err().map(|error| error.kind());

        assert_eq!(Some(ErrorKind::ValueValidation), kind, "{name}");
    }
}

fn covgate_options(flags: &[&str]) -> Option<CovgateOptions> {
    let args = [["lint-imports", "covgate"].as_slice(), flags].concat();
    match Cli::parse_from(args).command {
        Some(Command::Coverage(CoverageCommand::Covgate { opts, .. })) => Some(opts),
        _ => None,
    }
}

#[test]
fn run_coverage_fails_when_measure_fails() {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run_coverage(
        Path::new("."),
        &CoverageCommand::Covratchet {
            llvm_cov_args: Vec::new(),
        },
        failed_measure,
        &mut stdout,
        &mut stderr,
    );

    assert_eq!(1, exit_code);
    assert_eq!(
        "Running tests with coverage instrumentation...\n\n",
        String::from_utf8(stdout).unwrap()
    );
    assert_eq!(
        "\nerror: no measured source files\n",
        String::from_utf8(stderr).unwrap()
    );
}

fn failed_measure(_: &Path, _: &[String]) -> Result<Vec<ModuleCoverage>, String> {
    Err("no measured source files".to_string())
}

#[test]
fn run_coverage_passes_llvm_cov_args_to_measure() {
    let llvm_cov_args = ["--features", "s3"].map(String::from).to_vec();
    let cases = [
        (
            "covgate",
            CoverageCommand::Covgate {
                opts: CovgateOptions::default(),
                llvm_cov_args: llvm_cov_args.clone(),
            },
        ),
        ("covratchet", CoverageCommand::Covratchet { llvm_cov_args }),
    ];
    for (name, command) in cases {
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();

        let exit_code = run_coverage(
            Path::new("."),
            &command,
            echo_llvm_cov_args,
            &mut stdout,
            &mut stderr,
        );

        assert_eq!(1, exit_code, "{name}");
        assert_eq!(
            "\nerror: --features s3\n",
            String::from_utf8(stderr).unwrap(),
            "{name}"
        );
    }
}

fn echo_llvm_cov_args(_: &Path, llvm_cov_args: &[String]) -> Result<Vec<ModuleCoverage>, String> {
    Err(llvm_cov_args.join(" "))
}

#[test]
fn run_coverage_checks_config_before_measuring() {
    let dir = tempdir().unwrap();
    std::fs::write(dir.path().join("rusttools.toml"), "min_coverage = 79").unwrap();
    let command = CoverageCommand::Covgate {
        opts: CovgateOptions::default(),
        llvm_cov_args: Vec::new(),
    };
    let run = run_command(dir.path(), &command, below_minimum);
    assert_eq!((1, ""), (run.exit_code, run.stdout.as_str()));
    assert!(run.stderr.contains("min_coverage must be between"));
}

#[test]
fn run_coverage_fails_on_unparsable_config() {
    let dir = tempdir().unwrap();
    std::fs::write(dir.path().join("rusttools.toml"), "min_coverage = ").unwrap();
    let command = CoverageCommand::Covratchet {
        llvm_cov_args: Vec::new(),
    };

    let run = run_command(dir.path(), &command, below_minimum);

    assert_eq!((1, ""), (run.exit_code, run.stdout.as_str()));
    assert!(run.stderr.contains("rusttools.toml"), "{}", run.stderr);
}

#[test]
fn run_coverage_dispatches_covgate() {
    let dir = tempdir().unwrap();

    let command = CoverageCommand::Covgate {
        opts: CovgateOptions::default(),
        llvm_cov_args: Vec::new(),
    };

    let CommandRun {
        exit_code,
        stdout,
        stderr,
    } = run_command(dir.path(), &command, below_minimum);

    assert_eq!(1, exit_code);
    assert!(stdout.contains("❌ app: 50% (requires 90%)"));
    assert!(stderr.is_empty());
}

#[test]
fn run_coverage_dispatches_covratchet() {
    let dir = tempdir().unwrap();

    let command = CoverageCommand::Covratchet {
        llvm_cov_args: Vec::new(),
    };

    let CommandRun {
        exit_code,
        stdout,
        stderr,
    } = run_command(dir.path(), &command, below_minimum);

    assert_eq!(0, exit_code);
    assert!(stdout.contains("─  app: 50% (threshold: 90%)"));
    assert!(stderr.is_empty());
}

#[test]
fn run_coverage_applies_min_coverage_from_config() {
    let dir = tempdir().unwrap();
    std::fs::write(dir.path().join("rusttools.toml"), "min_coverage = 90").unwrap();
    let covgate = CoverageCommand::Covgate {
        opts: CovgateOptions::default(),
        llvm_cov_args: Vec::new(),
    };
    let covratchet = CoverageCommand::Covratchet {
        llvm_cov_args: Vec::new(),
    };
    let cases = [
        (covgate, 1, "❌ app: 85% (requires 90%)"),
        (covratchet, 0, "─  app: 85% (no .covgate)"),
    ];
    for (command, expected, line) in cases {
        let run = run_command(dir.path(), &command, without_covgate);

        assert_eq!(expected, run.exit_code, "{line}");
        assert!(run.stdout.contains(line), "{line}");
    }
}

fn without_covgate(_: &Path, _: &[String]) -> Result<Vec<ModuleCoverage>, String> {
    Ok(vec![ModuleCoverage {
        name: "app".to_string(),
        covgate_file: PathBuf::from(".covgate"),
        threshold: None,
        coverage: 85.0,
    }])
}

struct CommandRun {
    exit_code: i32,
    stdout: String,
    stderr: String,
}

fn run_command(
    dir: &Path,
    command: &CoverageCommand,
    measure: fn(&Path, &[String]) -> Result<Vec<ModuleCoverage>, String>,
) -> CommandRun {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run_coverage(dir, command, measure, &mut stdout, &mut stderr);
    CommandRun {
        exit_code,
        stdout: String::from_utf8(stdout).unwrap(),
        stderr: String::from_utf8(stderr).unwrap(),
    }
}

fn below_minimum(_: &Path, _: &[String]) -> Result<Vec<ModuleCoverage>, String> {
    Ok(vec![ModuleCoverage {
        name: "app".to_string(),
        covgate_file: PathBuf::from(".covgate"),
        threshold: Some(90.0),
        coverage: 50.0,
    }])
}
