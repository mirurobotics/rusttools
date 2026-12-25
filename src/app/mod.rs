// standard crates
use std::io::Write;
use std::path::{Path, PathBuf};

// internal crates
use crate::config::Config;
use crate::covgate::{
    self,
    base::{check_not_lowered, COVERAGE_BASE},
    policy::CoveragePolicy,
    CovgateOptions,
};
use crate::covratchet;
use crate::lint::{self, LintOptions};
use crate::linter::{self, LinterOptions, Scan};
use crate::llvmcov::{measure, ModuleCoverage};

// external crates
use clap::{Parser as ClapParser, Subcommand};

#[derive(ClapParser)]
#[command(
    name = "lint",
    about = "Lint Rust imports, comment headers and test asserts, and gate per-module coverage",
    args_conflicts_with_subcommands = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Directory to scan for import checking
    #[arg(long)]
    pub path: Option<PathBuf>,

    /// Auto-fix import violations in place
    #[arg(long)]
    pub fix: bool,

    #[command(flatten)]
    pub linter: LinterOptions,
}

const LLVM_COV_ARGS_HELP: &str = "Arguments after -- to append to the cargo llvm-cov command";

#[derive(Subcommand, Debug, PartialEq)]
pub enum Command {
    #[command(flatten)]
    Coverage(CoverageCommand),
    #[command(about = "Run the custom linter, cargo fmt, machete, audit and clippy")]
    Lint {
        #[command(flatten)]
        opts: LintOptions,
    },
}

#[derive(Subcommand, Debug, PartialEq)]
pub enum CoverageCommand {
    #[command(
        about = "Check per-module coverage against .covgate files and rusttools.toml, \
                 failing loose thresholds unless --no-tightness is set"
    )]
    Covgate {
        #[command(flatten)]
        opts: CovgateOptions,

        #[arg(last = true, help = LLVM_COV_ARGS_HELP)]
        llvm_cov_args: Vec<String>,
    },
    #[command(
        about = "Raise .covgate thresholds to current coverage and write one for each module \
                 without it that meets min_coverage, never lowering a threshold"
    )]
    Covratchet {
        #[arg(last = true, help = LLVM_COV_ARGS_HELP)]
        llvm_cov_args: Vec<String>,
    },
}

pub fn run(cli: &Cli, stdout: &mut impl Write, stderr: &mut impl Write) -> i32 {
    let base_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    match &cli.command {
        Some(Command::Coverage(command)) => {
            let base_ref = std::env::var_os(COVERAGE_BASE).unwrap_or_default();
            let base_ref = base_ref.to_string_lossy();
            run_coverage(&base_dir, command, &base_ref, measure, stdout, stderr)
        }
        Some(Command::Lint { opts }) => lint::run(&base_dir, opts, lint::run_cargo, stdout, stderr),
        None => run_linter(&base_dir, cli, stdout, stderr),
    }
}

fn run_coverage(
    base_dir: &Path,
    command: &CoverageCommand,
    base_ref: &str,
    measure: fn(&Path, &[String]) -> Result<Vec<ModuleCoverage>, String>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> i32 {
    let policy = match read_policy(base_dir) {
        Ok(policy) => policy,
        Err(error) => return fail(stderr, &error),
    };
    if let CoverageCommand::Covgate { .. } = command {
        if let Err(error) = check_not_lowered(base_dir, base_ref, policy.below_min()) {
            return fail(stderr, &error);
        }
    }
    let _ = writeln!(stdout, "Running tests with coverage instrumentation...\n");
    let llvm_cov_args = match command {
        CoverageCommand::Covgate { llvm_cov_args, .. } => llvm_cov_args,
        CoverageCommand::Covratchet { llvm_cov_args } => llvm_cov_args,
    };
    let modules = match measure(base_dir, llvm_cov_args) {
        Ok(modules) => modules,
        Err(error) => return fail(stderr, &error),
    };
    match command {
        CoverageCommand::Covgate { opts, .. } => covgate::run(&modules, &policy, opts, stdout),
        CoverageCommand::Covratchet { .. } => covratchet::run(&modules, &policy, stdout, stderr),
    }
}

fn read_policy(base_dir: &Path) -> Result<CoveragePolicy, String> {
    CoveragePolicy::from_config(Config::find_from(base_dir)?)
}

fn fail(stderr: &mut impl Write, error: &str) -> i32 {
    let _ = writeln!(stderr, "\nerror: {error}");
    1
}

fn run_linter(base_dir: &Path, cli: &Cli, stdout: &mut impl Write, stderr: &mut impl Write) -> i32 {
    let config = match linter::load_config(base_dir, cli.linter.config.as_deref()) {
        Ok(config) => config,
        Err(error) => {
            let _ = writeln!(stderr, "error: {error}");
            return 1;
        }
    };
    let scan = Scan {
        path: cli.path.as_deref(),
        assert_paths: &cli.linter.assert_paths,
        fix: cli.fix,
    };
    linter::run(base_dir, &scan, &cli.linter.limits, &config, stdout, stderr)
}

#[cfg(test)]
mod tests;
