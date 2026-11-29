// standard crates
use std::io::Write;
use std::path::{Path, PathBuf};

// internal crates
use crate::checker::{check, Diagnostic};
use crate::classifier::Classifier;
use crate::config::Config;
use crate::covgate::{self, CovgateOptions};
use crate::covratchet;
use crate::fixer::fix_file;
use crate::llvmcov::{measure, ModuleCoverage};
use crate::parser::parse;
use crate::rules::{check_files, Limits, Rule, ASSERT_PATH_RULES, PATH_RULES};

// external crates
use clap::{Parser as ClapParser, Subcommand};
use walkdir::WalkDir;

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

    /// Path to .lint-imports.toml config file
    #[arg(long)]
    pub config: Option<PathBuf>,

    /// Directories to scan for field-by-field assert detection in test files
    #[arg(long = "assert-paths", num_args = 1..)]
    pub assert_paths: Vec<PathBuf>,

    #[command(flatten)]
    pub limits: Limits,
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

        #[arg(last = true, value_name = "LLVM_COV_ARGS", help = LLVM_COV_ARGS_HELP)]
        llvm_cov_args: Vec<String>,
    },
    #[command(
        about = "Raise .covgate thresholds to current coverage and write one for each module \
                 without it, never lowering a threshold"
    )]
    Covratchet {
        #[arg(last = true, value_name = "LLVM_COV_ARGS", help = LLVM_COV_ARGS_HELP)]
        llvm_cov_args: Vec<String>,
    },
}

pub fn run(cli: &Cli, stdout: &mut impl Write, stderr: &mut impl Write) -> i32 {
    let base_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    match &cli.command {
        Some(command) => run_coverage(&base_dir, command, measure, stdout, stderr),
        None => run_from_dir(&base_dir, cli, stdout, stderr),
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

fn run_from_dir(
    base_dir: &Path,
    cli: &Cli,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> i32 {
    let mut totals = Totals::default();
    let path_files: Vec<PathBuf> = cli
        .path
        .iter()
        .flat_map(|path| rust_files(base_dir, path))
        .collect();

    // Run import checking if --path is provided.
    if cli.path.is_some() {
        check_imports(base_dir, cli, &path_files, &mut totals, stdout, stderr);
    }

    let assert_files: Vec<PathBuf> = cli
        .assert_paths
        .iter()
        .flat_map(|dir| rust_files(base_dir, dir))
        .collect();
    let mut rule_diagnostics = run_rules(&assert_files, ASSERT_PATH_RULES, &cli.limits, stdout);
    rule_diagnostics += run_rules(&path_files, PATH_RULES, &cli.limits, stdout);

    if cli.fix {
        let _ = writeln!(stdout, "\n{} file(s) fixed.", totals.files_fixed);
        // rules have no auto-fix; their diagnostics still fail the run.
        if rule_diagnostics > 0 {
            return 1;
        }
        return 0;
    }

    let total_issues = totals.diagnostics + rule_diagnostics;
    if total_issues > 0 {
        let _ = writeln!(stdout, "\n{} violation(s) found.", total_issues);
        return 1;
    }

    0
}

fn check_imports(
    base_dir: &Path,
    cli: &Cli,
    files: &[PathBuf],
    totals: &mut Totals,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) {
    let config = load_config(base_dir, cli, stderr);
    let imports = ImportCheck {
        fix: cli.fix,
        classifier: Classifier::new(&config),
        config,
    };

    for file in files {
        process_file(file, &imports, totals, stdout, stderr);
    }
}

fn run_rules(files: &[PathBuf], rules: &[Rule], limits: &Limits, stdout: &mut impl Write) -> usize {
    let diagnostics = check_files(files, rules, limits);
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    for diagnostic in &diagnostics {
        let file = &diagnostic.file;
        let display_path = file.strip_prefix(&cwd).unwrap_or(file).display();
        let _ = writeln!(
            stdout,
            "{}:{}: {} [{}]",
            display_path, diagnostic.line, diagnostic.message, diagnostic.kind
        );
    }
    diagnostics.len()
}

struct ImportCheck {
    fix: bool,
    classifier: Classifier,
    config: Config,
}

#[derive(Default)]
struct Totals {
    diagnostics: usize,
    files_fixed: usize,
}

fn load_config(base_dir: &Path, cli: &Cli, stderr: &mut impl Write) -> Config {
    let loaded = match (&cli.config, &cli.path) {
        (Some(cfg), _) => Config::from_file(&resolve_input_path(base_dir, cfg)),
        (None, Some(path)) => Config::find_from(&resolve_input_path(base_dir, path)),
        (None, None) => Ok(Config::default()),
    };
    loaded.unwrap_or_else(|warning| {
        let _ = writeln!(stderr, "warning: {warning}");
        Config::default()
    })
}

fn rust_files(base_dir: &Path, path: &Path) -> Vec<PathBuf> {
    let root = resolve_input_path(base_dir, path);
    let mut files: Vec<PathBuf> = WalkDir::new(root)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "rs"))
        .map(|entry| std::fs::canonicalize(entry.path()).unwrap_or_else(|_| entry.into_path()))
        .collect();
    files.sort();
    files
}

fn resolve_input_path(base_dir: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        base_dir.join(path)
    }
}

fn process_file(
    file_path: &Path,
    imports: &ImportCheck,
    totals: &mut Totals,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) {
    let content = match std::fs::read_to_string(file_path) {
        Ok(content) => content,
        Err(error) => {
            let _ = writeln!(
                stderr,
                "warning: could not read {}: {error}",
                file_path.display()
            );
            return;
        }
    };

    let block = parse(&content);
    if should_skip_reexport_shell(file_path, &content, &block) {
        return;
    }

    let (classifier, config) = (&imports.classifier, &imports.config);
    if imports.fix {
        let fixed = fix_file(file_path, &content, &block, classifier, config);
        if fixed != content {
            write_fixed(file_path, &fixed, totals, stdout, stderr);
        }
        return;
    }

    let diagnostics = check(file_path, &block, classifier, config);
    report_diagnostics(file_path, &diagnostics, stdout);
    totals.diagnostics += diagnostics.len();
}

fn should_skip_reexport_shell(
    file_path: &Path,
    content: &str,
    block: &crate::parser::ImportBlock,
) -> bool {
    if file_path.file_name().and_then(|name| name.to_str()) != Some("mod.rs") {
        return false;
    }

    let uses = block.use_statements();
    if uses.is_empty()
        || !uses
            .iter()
            .all(|stmt| stmt.attrs.is_empty() && stmt.text.trim_start().starts_with("pub use "))
    {
        return false;
    }

    content
        .lines()
        .skip(block.end_line.saturating_sub(1))
        .all(|line| line.trim().is_empty())
}

fn write_fixed(
    file_path: &Path,
    fixed: &str,
    totals: &mut Totals,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) {
    if let Err(error) = std::fs::write(file_path, fixed) {
        let _ = writeln!(
            stderr,
            "error: could not write {}: {error}",
            file_path.display()
        );
        return;
    }

    totals.files_fixed += 1;
    let _ = writeln!(stdout, "fixed: {}", file_path.display());
}

fn report_diagnostics(file_path: &Path, diagnostics: &[Diagnostic], stdout: &mut impl Write) {
    for diagnostic in diagnostics {
        let _ = writeln!(
            stdout,
            "{}:{}: {} [{}]",
            file_path.display(),
            diagnostic.line,
            diagnostic.message,
            diagnostic.kind
        );
    }
}

#[cfg(test)]
mod tests;
