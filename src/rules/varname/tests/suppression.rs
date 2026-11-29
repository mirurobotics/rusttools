// internal crates
use crate::rules::varname::tests::*;

#[test]
fn allow_marker_on_declaring_line_suppresses() {
    let source = "\
fn run() {
    let xa = 1; // lint:allow(varname)
    let len = 2;
    let xb = 3;
}
";
    assert_eq!(lines(source), vec![4]);
}

#[test]
fn allow_marker_above_declaring_line_suppresses() {
    let source = "\
fn run() {
    // lint:allow(varname)
    let xa = 1;
    let len = 2;
    let xb = 3;
}
";
    assert_eq!(lines(source), vec![5]);
}

#[test]
fn distant_or_other_allow_marker_does_not_suppress() {
    let source = "\
fn run() {
    // lint:allow(varname)
    let len = 1;
    let xa = 2;
    // lint:allow(funclen)
    let xb = 3;
}
";
    assert_eq!(lines(source), vec![4, 6]);
}
