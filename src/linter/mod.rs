// standard crates
use std::io::Write;
use std::path::{Path, PathBuf};

// internal crates
use crate::checker::{check, Diagnostic};
use crate::classifier::Classifier;
use crate::config::Config;
use crate::fixer::fix_file;
use crate::parser::parse;
use crate::rules::{check_files, is_rule_name, Limits, Rule, ASSERT_PATH_RULES, PATH_RULES};

// external crates
use clap::Args;
use walkdir::WalkDir;

#[derive(Args, Debug, Default, PartialEq)]
pub struct LinterOptions {
    /// Path to .lint-imports.toml config file
    #[arg(long)]
    pub config: Option<PathBuf>,

    /// Directories to scan for field-by-field assert detection in test files
    #[arg(long = "assert-paths", num_args = 1..)]
    pub assert_paths: Vec<PathBuf>,

    #[command(flatten)]
    pub limits: Limits,
}

pub struct Scan<'a> {
    pub path: Option<&'a Path>,
    pub assert_paths: &'a [PathBuf],
    pub fix: bool,
}

pub fn run(
    base_dir: &Path,
    path: Option<&Path>,
    fix: bool,
    opts: &LinterOptions,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> i32 {
    let start = path.unwrap_or(base_dir);
    let config = load_config(base_dir, start, opts.config.as_deref(), stderr);
    let scan = Scan {
        path,
        assert_paths: &opts.assert_paths,
        fix,
    };
    run_with_config(base_dir, &scan, &opts.limits, &config, stdout, stderr)
}

pub fn run_with_config(
    base_dir: &Path,
    scan: &Scan,
    limits: &Limits,
    config: &Config,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> i32 {
    if let Some(name) = config.exclude.iter().find(|name| !is_rule_name(name)) {
        let _ = writeln!(stderr, "error: unknown lint rule: {name:?}");
        return 1;
    }

    let path_files: Vec<PathBuf> = scan
        .path
        .iter()
        .flat_map(|path| rust_files(base_dir, path))
        .collect();
    let totals = check_imports(base_dir, config, scan.fix, &path_files, stdout, stderr);

    let assert_files: Vec<PathBuf> = scan
        .assert_paths
        .iter()
        .flat_map(|dir| rust_files(base_dir, dir))
        .collect();
    let assert_rules = enabled_rules(ASSERT_PATH_RULES, &config.exclude);
    let path_rules = enabled_rules(PATH_RULES, &config.exclude);
    let mut rule_issues = run_rules(base_dir, &assert_files, &assert_rules, limits, stdout);
    rule_issues += run_rules(base_dir, &path_files, &path_rules, limits, stdout);

    report_outcome(scan.fix, &totals, rule_issues, stdout)
}

fn check_imports(
    base_dir: &Path,
    config: &Config,
    fix: bool,
    files: &[PathBuf],
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> Totals {
    let imports = ImportCheck {
        fix,
        classifier: Classifier::new(config),
        config,
    };

    let mut totals = Totals::default();
    for file in files {
        let display_path = relative_path(base_dir, file);
        process_file(file, display_path, &imports, &mut totals, stdout, stderr);
    }
    totals
}

fn enabled_rules(rules: &[Rule], exclude: &[String]) -> Vec<Rule> {
    rules
        .iter()
        .filter(|rule| !exclude.iter().any(|name| name == rule.name))
        .copied()
        .collect()
}

fn run_rules(
    base_dir: &Path,
    files: &[PathBuf],
    rules: &[Rule],
    limits: &Limits,
    stdout: &mut impl Write,
) -> usize {
    let diagnostics = check_files(files, rules, limits);
    for diagnostic in &diagnostics {
        write_diagnostic(
            stdout,
            relative_path(base_dir, &diagnostic.file),
            diagnostic.line,
            &diagnostic.message,
            diagnostic.kind,
        );
    }
    diagnostics.len()
}

fn report_outcome(fix: bool, totals: &Totals, rule_issues: usize, stdout: &mut impl Write) -> i32 {
    if fix {
        let _ = writeln!(stdout, "\n{} file(s) fixed.", totals.files_fixed);
        if rule_issues > 0 {
            return 1;
        }
        return 0;
    }

    let total_issues = totals.diagnostics + rule_issues;
    if total_issues > 0 {
        let _ = writeln!(stdout, "\n{} violation(s) found.", total_issues);
        return 1;
    }

    0
}

fn relative_path<'a>(base_dir: &Path, file: &'a Path) -> &'a Path {
    file.strip_prefix(base_dir).unwrap_or(file)
}

struct ImportCheck<'a> {
    fix: bool,
    classifier: Classifier,
    config: &'a Config,
}

#[derive(Default)]
struct Totals {
    diagnostics: usize,
    files_fixed: usize,
}

pub fn load_config(
    base_dir: &Path,
    path: &Path,
    config: Option<&Path>,
    stderr: &mut impl Write,
) -> Config {
    let loaded = match config {
        Some(cfg) => Config::from_file(&resolve_input_path(base_dir, cfg)),
        None => Config::find_from(&resolve_input_path(base_dir, path)),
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
    display_path: &Path,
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
                display_path.display()
            );
            return;
        }
    };

    let block = parse(&content);
    if should_skip_reexport_shell(file_path, &content, &block) {
        return;
    }

    let (classifier, config) = (&imports.classifier, imports.config);
    if imports.fix {
        let fixed = fix_file(file_path, &content, &block, classifier, config);
        if fixed != content {
            write_fixed(file_path, display_path, &fixed, totals, stdout, stderr);
        }
        return;
    }

    let diagnostics = check(file_path, &block, classifier, config);
    report_diagnostics(display_path, &diagnostics, stdout);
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
    display_path: &Path,
    fixed: &str,
    totals: &mut Totals,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) {
    if let Err(error) = std::fs::write(file_path, fixed) {
        let _ = writeln!(
            stderr,
            "error: could not write {}: {error}",
            display_path.display()
        );
        return;
    }

    totals.files_fixed += 1;
    let _ = writeln!(stdout, "fixed: {}", display_path.display());
}

fn report_diagnostics(display_path: &Path, diagnostics: &[Diagnostic], stdout: &mut impl Write) {
    for diagnostic in diagnostics {
        write_diagnostic(
            stdout,
            display_path,
            diagnostic.line,
            &diagnostic.message,
            &diagnostic.kind,
        );
    }
}

fn write_diagnostic(
    stdout: &mut impl Write,
    display_path: &Path,
    line: usize,
    message: &str,
    kind: &str,
) {
    let _ = writeln!(
        stdout,
        "{}:{line}: {message} [{kind}]",
        display_path.display()
    );
}

#[cfg(test)]
mod tests;
