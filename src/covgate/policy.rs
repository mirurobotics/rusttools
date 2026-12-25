// standard crates
use std::collections::{BTreeMap, BTreeSet};

// internal crates
use crate::config::Config;
use crate::llvmcov::ModuleCoverage;

const LOWEST_MIN_COVERAGE: f64 = 80.0;

#[derive(Debug)]
pub struct CoveragePolicy {
    min_coverage: f64,
    exempt: BTreeMap<String, String>,
    below_min: BTreeSet<String>,
}

impl CoveragePolicy {
    pub fn from_config(config: Config) -> Result<Self, String> {
        let policy = Self {
            min_coverage: configured_min_coverage(&config),
            exempt: config.coverage_exempt,
            below_min: config.coverage_below_min,
        };
        check_min_coverage(policy.min_coverage)?;
        check_exempt(&policy.exempt, &policy.below_min)?;
        Ok(policy)
    }

    pub fn min_coverage(&self) -> f64 {
        self.min_coverage
    }

    pub fn below_min(&self) -> &BTreeSet<String> {
        &self.below_min
    }

    pub fn requirement_for(&self, module: &ModuleCoverage) -> Requirement {
        let exempt = self.exempt.contains_key(&module.name);
        let listed = self.below_min.contains(&module.name);
        match module.threshold {
            Some(_) if exempt => Requirement::ExemptCovgate,
            None if exempt => Requirement::Exempt,
            _ if listed && module.coverage >= self.min_coverage => Requirement::MetMinimum,
            Some(minimum) if !listed && minimum < self.min_coverage => Requirement::LowCovgate,
            Some(minimum) => Requirement::Covgate(minimum),
            None if listed => Requirement::MissingCovgate,
            None => Requirement::MinCoverage,
        }
    }

    pub fn unmeasured_modules(&self, modules: &[ModuleCoverage]) -> Vec<&str> {
        self.exempt
            .keys()
            .chain(&self.below_min)
            .map(String::as_str)
            .filter(|name| !modules.iter().any(|module| module.name == *name))
            .collect()
    }
}

pub fn required_score(config: &Config, module: &str, threshold: Option<f64>) -> Option<f64> {
    if config.coverage_exempt.contains_key(module) {
        return None;
    }
    let min_coverage = configured_min_coverage(config).max(LOWEST_MIN_COVERAGE);
    Some(threshold.unwrap_or(min_coverage).min(min_coverage))
}

fn configured_min_coverage(config: &Config) -> f64 {
    config.min_coverage.unwrap_or(LOWEST_MIN_COVERAGE)
}

fn check_min_coverage(min_coverage: f64) -> Result<(), String> {
    if !(LOWEST_MIN_COVERAGE..=100.0).contains(&min_coverage) {
        return Err(format!(
            "min_coverage must be between {LOWEST_MIN_COVERAGE} and 100, got {min_coverage}"
        ));
    }
    Ok(())
}

fn check_exempt(
    exempt: &BTreeMap<String, String>,
    below_min: &BTreeSet<String>,
) -> Result<(), String> {
    for (name, reason) in exempt {
        if reason.trim().is_empty() {
            return Err(format!("coverage_exempt has no reason for {name:?}"));
        }
        if below_min.contains(name) {
            return Err(format!(
                "{name:?} is in both coverage_exempt and coverage_below_min"
            ));
        }
    }
    Ok(())
}

pub enum Requirement {
    Exempt,
    ExemptCovgate,
    MetMinimum,
    LowCovgate,
    Covgate(f64),
    MissingCovgate,
    MinCoverage,
}

#[cfg(test)]
#[path = "policy_tests.rs"]
mod tests;
