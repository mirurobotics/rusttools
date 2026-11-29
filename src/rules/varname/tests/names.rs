// standard crates
use std::path::Path;

// internal crates
use crate::rules::varname::tests::*;

#[test]
fn allowed_names_not_reported() {
    let source = "\
fn run(a: u8, b: u8) {
    let i = 0;
    let ok = true;
    let id = 1;
    let db = 2;
    let (tx, rx) = (3, 4);
    let _x = 5;
    let len = 6;
    let xy = 7;
}
";
    assert_eq!(lines(source), vec![9]);
}

#[test]
fn name_length_counts_chars_not_bytes() {
    let source = "\
fn run() {
    let äb = 1;
    let äbc = 2;
}
";
    assert_eq!(lines(source), vec![2]);
}

#[test]
fn test_case_name_allowed_only_in_test_files() {
    let source = "fn run() {\n    let tc = 1;\n}\n";
    let in_tests_rs = check_file(Path::new("src/checker/tests.rs"), source);
    let in_tests_dir = check_file(Path::new("src/rules/funclen/tests/literals.rs"), source);
    let in_integration_tests = check_file(Path::new("/repo/tests/it.rs"), source);
    let under_tests_ancestor = check_file(Path::new("/srv/tests/repo/src/lib.rs"), source);
    let outside_roots = check_file(Path::new("/repo/build.rs"), source);
    let tests_rs_outside_roots = check_file(Path::new("/repo/examples/tests.rs"), source);
    let static_in_tests = check_file(Path::new("src/tests.rs"), "static TC: u8 = 0;\n");
    assert!(in_tests_rs.is_empty());
    assert!(in_tests_dir.is_empty());
    assert!(in_integration_tests.is_empty());
    assert_eq!(under_tests_ancestor.len(), 1);
    assert!(static_in_tests.is_empty());
    assert_eq!(outside_roots.len(), 1);
    assert_eq!(tests_rs_outside_roots.len(), 1);
    assert_eq!(lines(source), vec![2]);
}

#[test]
fn formatter_parameter_keeps_short_name() {
    let source = "\
impl Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result {
        Ok(())
    }
}

fn write(
    f: Formatter,
    fm: &mut Formatter,
    fo: &Other,
    tu: (u8, u8),
) {}

fn other(f: u8) {}
";
    assert_eq!(lines(source), vec![10, 11, 14]);
}

#[test]
fn shorthand_field_pattern_not_reported() {
    let source = "\
fn run(point: Point) {
    let Point { xa, .. } = point;
    let Point { ref ya, .. } = point;
    let Point { xa: xb, .. } = point;
}
";
    assert_eq!(lines(source), vec![4]);
}
