// internal crates
use crate::rules::namelen::tests::*;

#[test]
fn allow_marker_on_declaring_line_suppresses() {
    let source = "\
fn run() {
    let local_name_over_limit = 1; // lint:allow(namelen)
    let local_names_at_limit = 2;
    let another_name_over_limit = 3;
}
";
    assert_eq!(lines(source), vec![4]);
}

#[test]
fn allow_marker_above_declaring_line_suppresses() {
    let source = "\
fn run() {
    // lint:allow(namelen)
    let local_name_over_limit = 1;
    let local_names_at_limit = 2;
    let another_name_over_limit = 3;
}
";
    assert_eq!(lines(source), vec![5]);
}

#[test]
fn distant_or_other_allow_marker_does_not_suppress() {
    let source = "\
fn run() {
    // lint:allow(namelen)
    let local_names_at_limit = 1;
    let local_name_over_limit = 2;
    // lint:allow(funclen)
    let another_name_over_limit = 3;
}
";
    assert_eq!(lines(source), vec![4, 6]);
}

#[test]
fn allow_marker_must_sit_below_attributes() {
    let source = "\
// lint:allow(namelen)
#[test]
fn test_name_that_goes_just_past_the_fifty_chars_limit() {}

#[test]
// lint:allow(namelen)
fn test_name_that_goes_just_past_the_fifty_chars_limit() {}
";
    assert_eq!(lines(source), vec![3]);
}
