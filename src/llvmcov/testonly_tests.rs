// standard crates
use std::fs;

// internal crates
use crate::llvmcov::testonly::*;

// external crates
use tempfile::tempdir;

#[test]
fn test_only_lines_spans_test_items() {
    let cases = [
        (
            "module with attributes",
            "fn run() {}\n\n#[cfg(test)]\n#[allow(dead_code)]\nmod tests {\n    fn check() {}\n}\n",
            3..=7,
        ),
        ("function", "#[cfg(test)]\nfn check() {\n}\n", 1..=3),
        (
            "impl",
            "struct App;\n#[cfg(test)]\nimpl App {\n    fn check() {}\n}\n",
            2..=5,
        ),
        (
            "impl function",
            "struct App;\nimpl App {\n    #[cfg(test)]\n    fn check() {}\n    fn run() {}\n}\n",
            3..=4,
        ),
    ];
    for (name, source, expected) in cases {
        assert_eq!(Ok(vec![expected]), lines_of(source), "{name}");
    }
}

#[test]
fn test_only_lines_spans_code_that_requires_test() {
    let predicates = [
        "test",
        "all(test, unix)",
        "all(unix, all(debug_assertions, test))",
    ];
    for predicate in predicates {
        let source = format!("#[cfg({predicate})]\nfn check() {{}}\n");
        assert_eq!(Ok(vec![1..=2]), lines_of(&source), "{predicate}");
    }
}

#[test]
fn test_only_lines_ignores_code_built_without_test() {
    let predicates = [
        "any(test, unix)",
        "not(test)",
        "feature = \"test\"",
        "all(unix, not(test))",
        "all(unix, any(test, debug_assertions))",
    ];
    for predicate in predicates {
        let source = format!("#[cfg({predicate})]\nfn run() {{}}\n");
        assert_eq!(Ok(vec![]), lines_of(&source), "{predicate}");
    }
}

#[test]
fn test_only_lines_fails_on_unparsable_source() {
    assert!(lines_of("fn {").is_err());
}

fn lines_of(source: &str) -> Result<Vec<RangeInclusive<u64>>, String> {
    let dir = tempdir().unwrap();
    let path = dir.path().join("app.rs");
    fs::write(&path, source).unwrap();
    test_only_lines(&path)
}
