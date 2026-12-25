// internal crates
use crate::covgate::policy::*;

#[test]
fn from_config_rejects_invalid_coverage_config() {
    let cases = [
        ("min_coverage = 79.99", "min_coverage must"),
        ("min_coverage = 100.01", "min_coverage must"),
        ("min_coverage = nan", "min_coverage must"),
        ("coverage_exempt.app = ' '", "no reason"),
        (
            "coverage_below_min = ['a']\ncoverage_exempt.a = 'x'",
            "both",
        ),
    ];
    for (config, expected) in cases {
        let error = CoveragePolicy::from_config(toml::from_str(config).unwrap()).unwrap_err();
        assert!(error.contains(expected), "{config}");
    }
}
