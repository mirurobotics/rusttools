// standard crates
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

// internal crates
use crate::config::Config;
use crate::linter::{self, LinterOptions, Scan};

// external crates
use clap::{ArgAction, Args};

type Invocation = &'static [&'static str];

const CUSTOM_LINTER: &str = "custom linter";
const MIN_NAME_WIDTH: usize = 16;
const FMT: Invocation = &["fmt"];
const FMT_CHECK: Invocation = &["fmt", "--", "--check"];
const MACHETE: Invocation = &["machete"];
const AUDIT: Invocation = &["audit"];
const CLIPPY_FIX: Invocation = &[
    "clippy",
    "--fix",
    "--allow-dirty",
    "--all-targets",
    "--",
    "-D",
    "warnings",
    "-A",
    "clippy::disallowed_macros",
];
const CLIPPY: Invocation = &[
    "clippy",
    "--no-deps",
    "--all-targets",
    "--",
    "-D",
    "warnings",
    "-A",
    "clippy::disallowed_macros",
];
const CLIPPY_PANICS: Invocation = &[
    "clippy",
    "--no-deps",
    "--",
    "-D",
    "clippy::panic",
    "-D",
    "clippy::unreachable",
    "-D",
    "clippy::todo",
    "-D",
    "clippy::unimplemented",
    "-D",
    "clippy::unwrap_used",
    "-D",
    "clippy::expect_used",
    "-D",
    "clippy::indexing_slicing",
    "-D",
    "clippy::string_slice",
    "-D",
    "clippy::disallowed_macros",
];

#[derive(Args, Debug, PartialEq)]
pub struct LintOptions {
    #[arg(
        long,
        help = "Directory to scan with the custom linter [default: [lint] path, else src]"
    )]
    pub path: Option<PathBuf>,

    #[arg(
        long = "no-fix",
        action = ArgAction::SetFalse,
        help = "Only check, without fixing anything"
    )]
    pub fix: bool,

    #[command(flatten)]
    pub linter: LinterOptions,
}

pub fn run<O: Write, E: Write>(
    base_dir: &Path,
    opts: &LintOptions,
    run_cargo: fn(&Path, &[&str]) -> Result<(), String>,
    stdout: &mut O,
    stderr: &mut E,
) -> i32 {
    let start = Instant::now();
    let config = match linter::load_config(base_dir, opts.linter.config.as_deref()) {
        Ok(config) => config,
        Err(error) => {
            let _ = writeln!(stderr, "error: {error}");
            return 1;
        }
    };
    let custom = run_step(CUSTOM_LINTER, stdout, stderr, |stdout, stderr| {
        run_custom_linter(base_dir, opts, &config, stdout, stderr)
    });
    let mut steps = vec![custom];
    for (name, invocations) in cargo_steps(opts.fix, &config.lint.packages) {
        let cargo = run_step(name, stdout, stderr, |_, _| {
            invocations
                .iter()
                .try_for_each(|args| run_cargo(base_dir, args))
        });
        steps.push(cargo);
    }
    write_timings(stdout, &steps, start.elapsed());
    report_outcome(&steps, stdout, stderr)
}

fn run_step<O: Write, E: Write>(
    name: &'static str,
    stdout: &mut O,
    stderr: &mut E,
    step: impl FnOnce(&mut O, &mut E) -> Result<(), String>,
) -> StepResult {
    let _ = writeln!(stdout, "Running {name}...");
    let start = Instant::now();
    let outcome = step(stdout, stderr);
    let elapsed = start.elapsed();
    if let Err(error) = &outcome {
        let _ = writeln!(stderr, "error: {error}");
    }
    StepResult {
        name,
        elapsed,
        failed: outcome.is_err(),
    }
}

fn run_custom_linter(
    base_dir: &Path,
    opts: &LintOptions,
    config: &Config,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> Result<(), String> {
    let path = opts.path.as_deref().unwrap_or(&config.lint.path);
    if !base_dir.join(path).is_dir() {
        return Err(format!("{} is not a directory", path.display()));
    }
    let assert_paths = if opts.linter.assert_paths.is_empty() {
        &config.lint.assert_paths
    } else {
        &opts.linter.assert_paths
    };
    let scan = Scan {
        path: Some(path),
        assert_paths,
        fix: opts.fix,
    };
    if linter::run(base_dir, &scan, &opts.linter.limits, config, stdout, stderr) != 0 {
        return Err(format!("{CUSTOM_LINTER} failed"));
    }
    Ok(())
}

fn cargo_steps(fix: bool, packages: &[String]) -> [(&'static str, Vec<Vec<&str>>); 4] {
    let (fmt, clippy) = if fix {
        (FMT, vec![CLIPPY_FIX, CLIPPY, CLIPPY_PANICS])
    } else {
        (FMT_CHECK, vec![CLIPPY, CLIPPY_PANICS])
    };
    let scoped = |invocation| with_packages(invocation, packages);
    [
        ("cargo fmt", vec![scoped(fmt)]),
        ("cargo machete", vec![MACHETE.to_vec()]),
        ("cargo audit", vec![AUDIT.to_vec()]),
        ("cargo clippy", clippy.into_iter().map(scoped).collect()),
    ]
}

fn with_packages(invocation: Invocation, packages: &[String]) -> Vec<&str> {
    let (subcommand, args) = invocation.split_at(1);
    let package_args = packages
        .iter()
        .flat_map(|package| ["--package", package.as_str()]);
    subcommand
        .iter()
        .copied()
        .chain(package_args)
        .chain(args.iter().copied())
        .collect()
}

pub fn run_cargo(base_dir: &Path, args: &[&str]) -> Result<(), String> {
    let command = format!("cargo {}", args.join(" "));
    let status = cargo_command(base_dir, args)
        .status()
        .map_err(|error| format!("could not run {command}: {error}"))?;
    if !status.success() {
        return Err(format!("{command} failed ({status})"));
    }
    Ok(())
}

fn cargo_command(base_dir: &Path, args: &[&str]) -> Command {
    let mut command = Command::new("cargo");
    command
        .args(args)
        .env_remove("CARGO_PKG_NAME")
        .current_dir(base_dir);
    command
}

fn write_timings(stdout: &mut impl Write, steps: &[StepResult], total: Duration) {
    let width = steps
        .iter()
        .map(|step| step.name.len())
        .fold(MIN_NAME_WIDTH, usize::max);
    let rows = steps.iter().map(|step| (step.name, step.elapsed));
    let _ = writeln!(stdout, "\nTimings\n-------");
    for (name, elapsed) in rows.chain([("total", total)]) {
        let _ = writeln!(stdout, "{name:<width$} {:>7}", format_duration(elapsed));
    }
}

fn format_duration(elapsed: Duration) -> String {
    let seconds = (elapsed.as_secs_f64() * 10.0).round() / 10.0;
    if seconds < 60.0 {
        return format!("{seconds:.1}s");
    }
    let whole_seconds = seconds.round() as u64;
    format!("{}m{:02}s", whole_seconds / 60, whole_seconds % 60)
}

fn report_outcome(steps: &[StepResult], stdout: &mut impl Write, stderr: &mut impl Write) -> i32 {
    let failures: Vec<&str> = steps
        .iter()
        .filter(|step| step.failed)
        .map(|step| step.name)
        .collect();
    if failures.is_empty() {
        let _ = writeln!(stdout, "Lint complete");
        return 0;
    }
    let _ = writeln!(stderr, "lint failed: {}", failures.join(", "));
    1
}

struct StepResult {
    name: &'static str,
    elapsed: Duration,
    failed: bool,
}

#[cfg(test)]
mod tests;
