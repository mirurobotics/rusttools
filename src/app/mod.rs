// standard crates
use std::io::Write;
use std::path::{Path, PathBuf};

// internal crates
use crate::covgate::{self, CovgateOptions};
use crate::covratchet;
use crate::linter::{self, LinterOptions};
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
    #[command(
        about = "Check per-module coverage against .covgate thresholds or --default-threshold, \
                 failing loose .covgate thresholds unless --no-tightness is set"
    )]
    Covgate {
        #[command(flatten)]
        opts: CovgateOptions,

        #[arg(last = true, help = LLVM_COV_ARGS_HELP)]
        llvm_cov_args: Vec<String>,
    },
    #[command(
        about = "Raise .covgate thresholds to current coverage and write one for each module \
                 without it, never lowering a threshold"
    )]
    Covratchet {
        #[arg(last = true, help = LLVM_COV_ARGS_HELP)]
        llvm_cov_args: Vec<String>,
    },
}

pub fn run(cli: &Cli, stdout: &mut impl Write, stderr: &mut impl Write) -> i32 {
    let base_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    match &cli.command {
        Some(command) => run_coverage(&base_dir, command, measure, stdout, stderr),
        None => linter::run(
            &base_dir,
            cli.path.as_deref(),
            cli.fix,
            &cli.linter,
            stdout,
            stderr,
        ),
    }
}

fn run_coverage(
    base_dir: &Path,
    command: &Command,
    measure: fn(&Path, &[String]) -> Result<Vec<ModuleCoverage>, String>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> i32 {
    let _ = writeln!(stdout, "Running tests with coverage instrumentation...\n");
    let (Command::Covgate { llvm_cov_args, .. } | Command::Covratchet { llvm_cov_args }) = command;
    let modules = match measure(base_dir, llvm_cov_args) {
        Ok(modules) => modules,
        Err(error) => {
            let _ = writeln!(stderr, "\nerror: {error}");
            return 1;
        }
    };
    match command {
        Command::Covgate { opts, .. } => covgate::run(&modules, opts, stdout),
        Command::Covratchet { .. } => covratchet::run(&modules, stdout, stderr),
    }
}

#[cfg(test)]
mod tests;
