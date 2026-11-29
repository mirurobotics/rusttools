// standard crates
use std::io::Write;

// internal crates
use crate::llvmcov::{parse_percent, ModuleCoverage, PercentError};

// external crates
use clap::{ArgAction, Args};

const DEFAULT_THRESHOLD: f64 = 80.0;
const DEFAULT_TIGHTNESS_TOLERANCE: f64 = 0.5;

#[derive(Args, Debug, PartialEq)]
pub struct CovgateOptions {
    #[arg(
        long = "default-threshold",
        value_name = "PERCENT",
        default_value_t = DEFAULT_THRESHOLD,
        value_parser = parse_percent_flag,
        help = "Minimum coverage percent for a module without a .covgate file"
    )]
    pub default_threshold: f64,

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
        value_parser = parse_percent_flag,
        help = "Max gap in percentage points between coverage and a .covgate minimum"
    )]
    pub tightness_tolerance: f64,
}

impl Default for CovgateOptions {
    fn default() -> Self {
        Self {
            default_threshold: DEFAULT_THRESHOLD,
            tightness: true,
            tightness_tolerance: DEFAULT_TIGHTNESS_TOLERANCE,
        }
    }
}

fn parse_percent_flag(raw: &str) -> Result<f64, String> {
    parse_percent(raw).map_err(|error| match error {
        PercentError::NotNumber(error) => format!("expected a number, got {raw:?}: {error}"),
        PercentError::OutOfRange(percent) => {
            format!("expected a percent between 0 and 100, got {percent}")
        }
    })
}

pub fn run(modules: &[ModuleCoverage], opts: &CovgateOptions, stdout: &mut impl Write) -> i32 {
    let _ = writeln!(
        stdout,
        "\nChecking per-module coverage (default minimum: {}%)...\n",
        opts.default_threshold
    );
    let mut has_failures = false;
    for module in modules {
        let status = status_of(module, opts);
        has_failures |= matches!(status, Status::Below { .. } | Status::Loose { .. });
        write_status(stdout, &module.name, &status);
    }
    let _ = writeln!(stdout);

    if has_failures {
        let _ = writeln!(
            stdout,
            "ERROR: One or more modules are below their minimum coverage threshold \
             or have loose .covgate thresholds"
        );
        return 1;
    }
    let _ = writeln!(stdout, "✅ All modules meet minimum coverage requirement");
    0
}

fn status_of(module: &ModuleCoverage, opts: &CovgateOptions) -> Status {
    let actual = module.coverage;
    let minimum = module.threshold.unwrap_or(opts.default_threshold);
    if actual < minimum {
        return Status::Below { actual, minimum };
    }
    let checks_tightness = module.threshold.is_some() && opts.tightness;
    if checks_tightness && is_loose(actual, minimum, opts.tightness_tolerance) {
        let gap = round_to_hundredths(actual - minimum);
        let at_least = tight_minimum(actual, opts.tightness_tolerance);
        return Status::Loose {
            actual,
            minimum,
            gap,
            at_least,
        };
    }
    Status::Meets { actual, minimum }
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

fn write_status(stdout: &mut impl Write, name: &str, status: &Status) {
    let _ = match status {
        Status::Below { actual, minimum } => {
            writeln!(stdout, "❌ {name}: {actual}% (requires {minimum}%)")
        }
        Status::Loose {
            actual,
            minimum,
            gap,
            at_least,
        } => writeln!(
            stdout,
            "❌ {name}: {actual}% (requires {minimum}%; loose: required lags actual by \
             {gap}pp; update .covgate to >= {at_least})"
        ),
        Status::Meets { actual, minimum } => {
            writeln!(stdout, "✅ {name}: {actual}% (requires {minimum}%)")
        }
    };
}

enum Status {
    Below {
        actual: f64,
        minimum: f64,
    },
    Loose {
        actual: f64,
        minimum: f64,
        gap: f64,
        at_least: f64,
    },
    Meets {
        actual: f64,
        minimum: f64,
    },
}

#[cfg(test)]
mod tests;
