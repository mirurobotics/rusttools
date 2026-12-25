// standard crates
use std::collections::BTreeMap;
use std::fmt::Display;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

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
    let files = run_llvm_cov(root, llvm_cov_args)?;
    module_coverages(&root.join(SRC_DIR), &files)
}

fn run_llvm_cov(root: &Path, llvm_cov_args: &[String]) -> Result<Vec<FileCoverage>, String> {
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

fn parse_report(json: &[u8]) -> Result<Vec<FileCoverage>, String> {
    let report: Report = serde_json::from_slice(json)
        .map_err(|error| format!("could not parse cargo llvm-cov output: {error}"))?;
    report
        .data
        .into_iter()
        .next()
        .map(|export| export.files)
        .ok_or_else(|| "cargo llvm-cov output has no coverage data".to_string())
}

fn module_coverages(src: &Path, files: &[FileCoverage]) -> Result<Vec<ModuleCoverage>, String> {
    if !files.iter().any(|file| is_measured(src, file)) {
        return Err(format!("no measured source files under {}", src.display()));
    }
    coverage_by_dir(src, files)
        .into_iter()
        .map(|(dir, percent)| module_coverage(src, &dir, percent))
        .collect()
}

fn coverage_by_dir(src: &Path, files: &[FileCoverage]) -> BTreeMap<PathBuf, f64> {
    let mut by_dir: BTreeMap<PathBuf, Regions> = BTreeMap::new();
    let measured = files
        .iter()
        .filter(|file| is_measured(src, file))
        .filter(|file| !is_generated(&file.filename));
    for file in measured {
        let dir = file.filename.parent().unwrap_or(src);
        let totals = by_dir.entry(dir.to_path_buf()).or_default();
        totals.count += file.summary.regions.count;
        totals.covered += file.summary.regions.covered;
    }
    by_dir
        .into_iter()
        .map(|(dir, regions)| (dir, percent_covered(&regions)))
        .collect()
}

fn is_measured(src: &Path, file: &FileCoverage) -> bool {
    file.summary.regions.count > 0 && file.filename.starts_with(src)
}

fn is_generated(path: &Path) -> bool {
    let content = std::fs::read_to_string(path).unwrap_or_default();
    content
        .lines()
        .take_while(|line| line.trim().is_empty() || line.starts_with("//"))
        .filter_map(|line| line.strip_prefix("// Code generated "))
        .any(|rest| rest.ends_with(" DO NOT EDIT."))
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

pub fn covgate_path(module: &str) -> String {
    if module == SRC_DIR {
        return format!("{SRC_DIR}/{COVGATE_FILE}");
    }
    format!("{SRC_DIR}/{module}/{COVGATE_FILE}")
}

pub fn read_threshold(covgate_file: &Path) -> Result<Option<f64>, String> {
    let content = match std::fs::read_to_string(covgate_file) {
        Ok(content) => content,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            let message = format!("could not read {}: {error}", covgate_file.display());
            return Err(message);
        }
    };
    parse_threshold(&content, &covgate_file.display()).map(Some)
}

pub fn parse_threshold(content: &str, source: &impl Display) -> Result<f64, String> {
    let first_line = content.lines().next().unwrap_or_default().trim();
    let minimum = first_line
        .parse::<f64>()
        .map_err(|error| format!("could not parse {source}: {error}"))?;
    if !is_percent(minimum) {
        return Err(format!("{source} must be between 0 and 100"));
    }
    Ok(minimum)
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

#[derive(Deserialize)]
struct Export {
    files: Vec<FileCoverage>,
}

#[derive(Debug, PartialEq, Deserialize)]
struct FileCoverage {
    filename: PathBuf,
    summary: Summary,
}

#[derive(Debug, PartialEq, Deserialize)]
struct Summary {
    regions: Regions,
}

#[derive(Debug, Default, PartialEq, Deserialize)]
struct Regions {
    count: u64,
    covered: u64,
}

#[cfg(test)]
mod tests;
