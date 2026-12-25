mod files;
mod testonly;

// standard crates
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

// internal crates
use crate::llvmcov::files::{file_coverages, FileCoverage, Regions};

// external crates
use serde::Deserialize;

const SRC_DIR: &str = "src";
const COVGATE_FILE: &str = ".covgate";

#[derive(Debug, PartialEq)]
pub struct ModuleCoverage {
    pub name: String,
    pub covgate_file: PathBuf,
    pub threshold: Option<f64>,
    pub coverage: f64,
}

pub fn measure(root: &Path, llvm_cov_args: &[String]) -> Result<Vec<ModuleCoverage>, String> {
    let export = run_llvm_cov(root, llvm_cov_args)?;
    let src = root.join(SRC_DIR);
    module_coverages(&src, &file_coverages(&src, &export)?)
}

fn run_llvm_cov(root: &Path, llvm_cov_args: &[String]) -> Result<Export, String> {
    let output = llvm_cov_command(root, llvm_cov_args)
        .stderr(Stdio::inherit())
        .output()
        .map_err(|error| format!("could not run cargo llvm-cov: {error}"))?;
    if !output.status.success() {
        return Err(format!("cargo llvm-cov failed ({})", output.status));
    }
    parse_report(&output.stdout)
}

fn llvm_cov_command(root: &Path, llvm_cov_args: &[String]) -> Command {
    let mut command = Command::new("cargo");
    command
        .args(["llvm-cov", "--json", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        .args(llvm_cov_args)
        .current_dir(root);
    command
}

fn parse_report(json: &[u8]) -> Result<Export, String> {
    let report: Report = serde_json::from_slice(json)
        .map_err(|error| format!("could not parse cargo llvm-cov output: {error}"))?;
    report
        .data
        .into_iter()
        .next()
        .ok_or_else(|| "cargo llvm-cov output has no coverage data".to_string())
}

fn module_coverages(src: &Path, files: &[FileCoverage]) -> Result<Vec<ModuleCoverage>, String> {
    let coverage = coverage_by_dir(src, files);
    if coverage.is_empty() {
        return Err(format!("no measured source files under {}", src.display()));
    }
    coverage
        .into_iter()
        .map(|(dir, percent)| module_coverage(src, &dir, percent))
        .collect()
}

fn coverage_by_dir(src: &Path, files: &[FileCoverage]) -> BTreeMap<PathBuf, f64> {
    let mut by_dir: BTreeMap<PathBuf, Regions> = BTreeMap::new();
    let measured = files.iter().filter(|file| file.regions.count > 0);
    for file in measured {
        let dir = file.filename.parent().unwrap_or(src);
        let totals = by_dir.entry(dir.to_path_buf()).or_default();
        totals.count += file.regions.count;
        totals.covered += file.regions.covered;
    }
    by_dir
        .into_iter()
        .map(|(dir, regions)| (dir, percent_covered(&regions)))
        .collect()
}

fn percent_covered(regions: &Regions) -> f64 {
    (regions.covered * 10000 / regions.count) as f64 / 100.0
}

fn module_coverage(src: &Path, dir: &Path, coverage: f64) -> Result<ModuleCoverage, String> {
    let covgate_file = dir.join(COVGATE_FILE);
    Ok(ModuleCoverage {
        name: display_name(src, dir),
        threshold: read_threshold(&covgate_file)?,
        covgate_file,
        coverage,
    })
}

fn display_name(src: &Path, dir: &Path) -> String {
    let relative = dir.strip_prefix(src).unwrap_or(dir);
    if relative.as_os_str().is_empty() {
        return SRC_DIR.to_string();
    }
    relative.display().to_string()
}

fn read_threshold(covgate_file: &Path) -> Result<Option<f64>, String> {
    let content = match std::fs::read_to_string(covgate_file) {
        Ok(content) => content,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            let message = format!("could not read {}: {error}", covgate_file.display());
            return Err(message);
        }
    };
    let first_line = content.lines().next().unwrap_or_default().trim();
    let minimum = first_line
        .parse::<f64>()
        .map_err(|error| format!("could not parse {}: {error}", covgate_file.display()))?;
    if !is_percent(minimum) {
        return Err(format!(
            "{} must be between 0 and 100",
            covgate_file.display()
        ));
    }
    Ok(Some(minimum))
}

pub fn is_percent(value: f64) -> bool {
    (0.0..=100.0).contains(&value)
}

pub fn write_threshold(covgate_file: &Path, minimum: f64) -> Result<(), String> {
    std::fs::write(covgate_file, format!("{minimum}\n"))
        .map_err(|error| format!("could not write {}: {error}", covgate_file.display()))
}

#[derive(Deserialize)]
struct Report {
    data: Vec<Export>,
}

#[derive(Debug, PartialEq, Deserialize)]
struct Export {
    files: Vec<SourceFile>,
    functions: Vec<Function>,
}

#[derive(Debug, PartialEq, Deserialize)]
struct SourceFile {
    filename: PathBuf,
}

#[derive(Debug, PartialEq, Deserialize)]
struct Function {
    filenames: Vec<PathBuf>,
    regions: Vec<Region>,
}

#[derive(Debug, PartialEq, Deserialize)]
#[serde(from = "[u64; 8]")]
struct Region {
    start: Position,
    is_covered: bool,
}

impl From<[u64; 8]> for Region {
    fn from(fields: [u64; 8]) -> Self {
        let [line, column, _, _, execution_count, ..] = fields;
        Self {
            start: Position { line, column },
            is_covered: execution_count > 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Position {
    line: u64,
    column: u64,
}

#[cfg(test)]
mod tests;
