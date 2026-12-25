// standard crates
use std::io::Write;

// internal crates
use crate::covgate::policy::{CoveragePolicy, Requirement};
use crate::llvmcov::{write_threshold, ModuleCoverage};

pub fn run(
    modules: &[ModuleCoverage],
    policy: &CoveragePolicy,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> i32 {
    let _ = writeln!(stdout, "\nUpdating .covgate files (ratchet up only)...\n");
    let mut updated = 0;
    for module in modules {
        let outcome = outcome_of(module, policy);
        if let Err(error) = save_outcome(module, &outcome) {
            let _ = writeln!(stderr, "error: {error}");
            return 1;
        }
        if matches!(outcome, Outcome::New { .. } | Outcome::Raised { .. }) {
            updated += 1;
        }
        write_outcome(stdout, &module.name, &outcome);
    }

    let unchanged = modules.len() - updated;
    let _ = writeln!(stdout, "\nDone. Updated: {updated}, Unchanged: {unchanged}");
    0
}

fn outcome_of(module: &ModuleCoverage, policy: &CoveragePolicy) -> Outcome {
    let actual = module.coverage;
    let Some(minimum) = module.threshold else {
        let is_unlisted = matches!(policy.requirement_for(module), Requirement::MinCoverage);
        if is_unlisted && actual >= policy.min_coverage() {
            return Outcome::New { actual };
        }
        return Outcome::NoCovgate { actual };
    };
    if actual > minimum {
        return Outcome::Raised {
            from: minimum,
            to: actual,
        };
    }
    Outcome::Kept { actual, minimum }
}

fn save_outcome(module: &ModuleCoverage, outcome: &Outcome) -> Result<(), String> {
    let minimum = match outcome {
        Outcome::New { actual } => *actual,
        Outcome::Raised { to, .. } => *to,
        Outcome::NoCovgate { .. } | Outcome::Kept { .. } => return Ok(()),
    };
    write_threshold(&module.covgate_file, minimum)
}

fn write_outcome(stdout: &mut impl Write, name: &str, outcome: &Outcome) {
    let _ = match outcome {
        Outcome::New { actual } => writeln!(stdout, "🆕 {name}: {actual}%"),
        Outcome::NoCovgate { actual } => writeln!(stdout, "─  {name}: {actual}% (no .covgate)"),
        Outcome::Raised { from, to } => writeln!(stdout, "⬆️  {name}: {from}% → {to}%"),
        Outcome::Kept { actual, minimum } => {
            writeln!(stdout, "─  {name}: {actual}% (threshold: {minimum}%)")
        }
    };
}

enum Outcome {
    New { actual: f64 },
    NoCovgate { actual: f64 },
    Raised { from: f64, to: f64 },
    Kept { actual: f64, minimum: f64 },
}

#[cfg(test)]
mod tests;
