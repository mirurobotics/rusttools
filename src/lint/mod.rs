// standard crates
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

// internal crates
use crate::linter::{self, LinterOptions};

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
];
const CLIPPY: Invocation = &[
    "clippy",
    "--no-deps",
    "--all-targets",
    "--",
    "-D",
    "warnings",
];

#[derive(Args, Debug, PartialEq)]
pub struct LintOptions {
    #[arg(
        long,
        default_value = "src",
        help = "Directory to scan with the custom linter"
    )]
    pub path: PathBuf,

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
    let custom = run_step(CUSTOM_LINTER, stdout, stderr, |stdout, stderr| {
        if !base_dir.join(&opts.path).is_dir() {
            return Err(format!("{} is not a directory", opts.path.display()));
        }
        let path = Some(opts.path.as_path());
        if linter::run(base_dir, path, opts.fix, &opts.linter, stdout, stderr) != 0 {
            return Err(format!("{CUSTOM_LINTER} failed"));
        }
        Ok(())
    });
    let mut steps = vec![custom];
    for (name, invocations) in cargo_steps(opts.fix) {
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

fn cargo_steps(fix: bool) -> [(&'static str, Vec<Invocation>); 4] {
    let (fmt, clippy) = if fix {
        (FMT, vec![CLIPPY_FIX, CLIPPY])
    } else {
        (FMT_CHECK, vec![CLIPPY])
    };
    [
        ("cargo fmt", vec![fmt]),
        ("cargo machete", vec![MACHETE]),
        ("cargo audit", vec![AUDIT]),
        ("cargo clippy", clippy),
    ]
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
