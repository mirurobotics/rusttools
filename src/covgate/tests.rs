// standard crates
use std::path::PathBuf;

// internal crates
use crate::covgate::*;

#[test]
fn run_passes_module_above_its_minimum() {
    let CheckRun { exit_code, stdout } =
        check(&[module(Some(90.0), 90.4)], &CovgateOptions::default());

    assert_eq!(0, exit_code);
    assert!(stdout.contains("✅ app: 90.4% (requires 90%)"));
    assert!(stdout.contains("All modules meet minimum coverage requirement"));
}

#[test]
fn run_passes_module_at_its_minimum() {
    let CheckRun { exit_code, stdout } =
        check(&[module(Some(90.0), 90.0)], &CovgateOptions::default());

    assert_eq!(0, exit_code);
    assert!(stdout.contains("✅ app: 90% (requires 90%)"));
}

#[test]
fn run_fails_when_any_module_is_below_its_minimum() {
    let modules = [
        module(Some(90.0), 89.99),
        ModuleCoverage {
            name: "parser".to_string(),
            ..module(Some(90.0), 90.0)
        },
    ];

    let CheckRun { exit_code, stdout } = check(&modules, &CovgateOptions::default());

    assert_eq!(1, exit_code);
    assert!(stdout.contains("❌ app: 89.99% (requires 90%)"));
    assert!(stdout.contains("✅ parser: 90% (requires 90%)"));
    assert!(stdout.contains("ERROR: One or more modules are below"));
}

#[test]
fn run_defaults_minimum_without_covgate() {
    let cases = [
        ("at default", 80.0, 0),
        ("below default", 79.99, 1),
        ("never loose", 99.0, 0),
    ];
    for (name, coverage, expected) in cases {
        let line = format!("app: {coverage}% (requires 80%)");

        let CheckRun { exit_code, stdout } =
            check(&[module(None, coverage)], &CovgateOptions::default());

        assert_eq!(expected, exit_code, "{name}");
        assert!(stdout.contains(&line), "{name}");
    }
}

#[test]
fn run_applies_coverage_config() {
    let exempt = "coverage_exempt.app = 'x'";
    let listed = "coverage_below_min = ['app']";
    let cases = [
        ("min_coverage = 90", None, 89.99, 1, "(minimum: 90%)"),
        (exempt, None, 0.0, 0, "➖ app"),
        (exempt, Some(95.0), 95.0, 1, "delete its .covgate"),
        (listed, Some(50.0), 50.0, 0, "✅ app: 50% (requires 50%)"),
        (
            listed,
            Some(50.0),
            49.99,
            1,
            "❌ app: 49.99% (requires 50%)",
        ),
        (listed, Some(50.0), 55.5, 1, "update .covgate to >= 55)"),
        (
            listed,
            Some(79.9),
            80.0,
            1,
            "remove it from coverage_below_min",
        ),
        (listed, None, 50.0, 1, "score must be in a .covgate"),
        ("", Some(79.99), 90.0, 1, ".covgate is below the 80%"),
    ];
    for (config, threshold, coverage, expected, line) in cases {
        let modules = [module(threshold, coverage)];

        let CheckRun { exit_code, stdout } =
            check_config(&modules, config, &CovgateOptions::default());

        assert_eq!(expected, exit_code, "{config}: {line}");
        assert!(stdout.contains(line), "{config}: {line}");
    }
}

#[test]
fn run_fails_on_unmeasured_config_entries() {
    let config = "coverage_exempt = { cli = 'x' }\ncoverage_below_min = ['parser']";
    let CheckRun { exit_code, stdout } =
        check_config(&[module(None, 80.0)], config, &CovgateOptions::default());

    assert_eq!(1, exit_code);
    assert_eq!(2, stdout.matches(": not measured;").count());
}

#[test]
fn run_fails_module_with_loose_minimum() {
    let line = "❌ app: 95.5% (requires 90%; loose: required lags actual by 5.5pp; \
                update .covgate to >= 95)";

    let CheckRun { exit_code, stdout } =
        check(&[module(Some(90.0), 95.5)], &CovgateOptions::default());

    assert_eq!(1, exit_code);
    assert!(stdout.contains(line));
}

#[test]
fn run_suggests_minimum_within_tolerance() {
    let opts = CovgateOptions {
        tightness_tolerance: 0.495,
        ..CovgateOptions::default()
    };

    let CheckRun { stdout, .. } = check(&[module(Some(80.0), 90.07)], &opts);

    assert!(stdout.contains("update .covgate to >= 89.58)"));
}

#[test]
fn run_allows_gap_up_to_tolerance() {
    let cases = [
        ("at tolerance", 90.0, 90.5, 0.5, 0),
        ("at tolerance with float noise", 90.0, 90.2, 0.2, 0),
        ("over tolerance", 90.0, 90.51, 0.5, 1),
        ("custom tolerance", 90.0, 92.0, 2.0, 0),
    ];
    for (name, minimum, coverage, tolerance, expected) in cases {
        let opts = CovgateOptions {
            tightness_tolerance: tolerance,
            ..CovgateOptions::default()
        };

        let CheckRun { exit_code, .. } = check(&[module(Some(minimum), coverage)], &opts);

        assert_eq!(expected, exit_code, "{name}");
    }
}

#[test]
fn run_ignores_loose_without_tightness() {
    let opts = CovgateOptions {
        tightness: false,
        ..CovgateOptions::default()
    };

    let CheckRun { exit_code, stdout } = check(&[module(Some(90.0), 95.5)], &opts);

    assert_eq!(0, exit_code);
    assert!(stdout.contains("✅ app: 95.5% (requires 90%)"));
}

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

fn module(threshold: Option<f64>, coverage: f64) -> ModuleCoverage {
    ModuleCoverage {
        name: "app".to_string(),
        covgate_file: PathBuf::from("src/app/.covgate"),
        threshold,
        coverage,
    }
}

struct CheckRun {
    exit_code: i32,
    stdout: String,
}

fn check(modules: &[ModuleCoverage], opts: &CovgateOptions) -> CheckRun {
    check_config(modules, "", opts)
}

fn check_config(modules: &[ModuleCoverage], config: &str, opts: &CovgateOptions) -> CheckRun {
    let policy = CoveragePolicy::from_config(toml::from_str(config).unwrap()).unwrap();
    let mut stdout = Vec::new();
    let exit_code = run(modules, &policy, opts, &mut stdout);
    CheckRun {
        exit_code,
        stdout: String::from_utf8(stdout).unwrap(),
    }
}
