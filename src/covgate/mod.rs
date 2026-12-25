pub mod base;
pub mod policy;

// standard crates
use std::io::Write;

// internal crates
use crate::covgate::policy::{CoveragePolicy, Requirement};
use crate::llvmcov::{is_percent, ModuleCoverage};

// external crates
use clap::{ArgAction, Args};

const DEFAULT_TIGHTNESS_TOLERANCE: f64 = 0.5;

#[derive(Args, Debug, PartialEq)]
pub struct CovgateOptions {
    #[arg(
        long = "no-tightness",
        action = ArgAction::SetFalse,
        help = "Don't fail when a .covgate minimum lags coverage by more than the tolerance"
    )]
    pub tightness: bool,

    #[arg(
        long = "tightness-tolerance",
        value_name = "PERCENT",
        default_value_t = DEFAULT_TIGHTNESS_TOLERANCE,
        value_parser = parse_percent,
        help = "Max gap in percentage points between coverage and a .covgate minimum"
    )]
    pub tightness_tolerance: f64,
}

impl Default for CovgateOptions {
    fn default() -> Self {
        Self {
            tightness: true,
            tightness_tolerance: DEFAULT_TIGHTNESS_TOLERANCE,
        }
    }
}

fn parse_percent(raw: &str) -> Result<f64, String> {
    let percent = raw
        .parse::<f64>()
        .map_err(|error| format!("expected a number, got {raw:?}: {error}"))?;
    if !is_percent(percent) {
        return Err(format!(
            "expected a percent between 0 and 100, got {percent}"
        ));
    }
    Ok(percent)
}

pub fn run(
    modules: &[ModuleCoverage],
    policy: &CoveragePolicy,
    opts: &CovgateOptions,
    stdout: &mut impl Write,
) -> i32 {
    let _ = writeln!(
        stdout,
        "\nChecking per-module coverage (minimum: {}%)...\n",
        policy.min_coverage()
    );
    let unmeasured = policy.unmeasured_modules(modules);
    let mut has_failures = !unmeasured.is_empty();
    for module in modules {
        let status = status_of(module, policy, opts);
        has_failures |= matches!(status, Status::Fail(_));
        write_status(stdout, module, &status);
    }
    write_unmeasured(stdout, &unmeasured);

    if has_failures {
        let _ = writeln!(
            stdout,
            "\nERROR: One or more modules are below their minimum coverage threshold \
             or have loose or outdated coverage settings"
        );
        return 1;
    }
    let _ = writeln!(stdout, "\n✅ All modules meet minimum coverage requirement");
    0
}

fn status_of(module: &ModuleCoverage, policy: &CoveragePolicy, opts: &CovgateOptions) -> Status {
    let actual = module.coverage;
    let min_coverage = policy.min_coverage();
    match policy.requirement_for(module) {
        Requirement::Exempt => Status::Exempt,
        Requirement::ExemptCovgate => Status::Fail("exempt, so delete its .covgate".into()),
        Requirement::MetMinimum => Status::Fail(format!(
            "meets the {min_coverage}% minimum; remove it from coverage_below_min, and raise its \
             .covgate if that is lower"
        )),
        Requirement::LowCovgate => Status::Fail(format!(
            ".covgate is below the {min_coverage}% minimum; raise it or, if coverage is too low, \
             list the module in coverage_below_min"
        )),
        Requirement::Covgate(score) => covgate_status(actual, score, opts),
        Requirement::MissingCovgate => {
            Status::Fail("in coverage_below_min, so its score must be in a .covgate".into())
        }
        Requirement::MinCoverage => minimum_status(actual, min_coverage),
    }
}

fn covgate_status(actual: f64, minimum: f64, opts: &CovgateOptions) -> Status {
    if !opts.tightness || !is_loose(actual, minimum, opts.tightness_tolerance) {
        return minimum_status(actual, minimum);
    }
    let gap = round_to_hundredths(actual - minimum);
    let at_least = tight_minimum(actual, opts.tightness_tolerance);
    Status::Fail(format!(
        "requires {minimum}%; loose: required lags actual by {gap}pp; \
         update .covgate to >= {at_least}"
    ))
}

fn minimum_status(actual: f64, minimum: f64) -> Status {
    let requirement = format!("requires {minimum}%");
    if actual < minimum {
        return Status::Fail(requirement);
    }
    Status::Pass(requirement)
}

fn tight_minimum(actual: f64, tolerance: f64) -> f64 {
    let nearest = round_to_hundredths(actual - tolerance);
    if is_loose(actual, nearest, tolerance) {
        return round_to_hundredths(nearest + 0.01);
    }
    nearest
}

fn is_loose(actual: f64, minimum: f64, tolerance: f64) -> bool {
    round_to_hundredths(actual - minimum) > tolerance
}

fn round_to_hundredths(percent: f64) -> f64 {
    (percent * 100.0).round() / 100.0
}

fn write_status(stdout: &mut impl Write, module: &ModuleCoverage, status: &Status) {
    let ModuleCoverage { name, coverage, .. } = module;
    let _ = match status {
        Status::Pass(detail) => writeln!(stdout, "✅ {name}: {coverage}% ({detail})"),
        Status::Fail(detail) => writeln!(stdout, "❌ {name}: {coverage}% ({detail})"),
        Status::Exempt => writeln!(stdout, "➖ {name}: {coverage}% (exempt)"),
    };
}

fn write_unmeasured(stdout: &mut impl Write, names: &[&str]) {
    for name in names {
        let _ = writeln!(
            stdout,
            "❌ {name}: not measured; remove it from coverage_exempt or coverage_below_min"
        );
    }
}

enum Status {
    Pass(String),
    Fail(String),
    Exempt,
}

#[cfg(test)]
mod tests;
