// internal crates
use crate::rules::funcorder::tests::*;

#[test]
fn allow_marker_above_callee_suppresses() {
    let source = "\
// lint:allow(funcorder)
fn helper() {
    let _ = 1;
}

fn run() {
    helper();
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn allow_marker_on_callee_fn_line_suppresses() {
    let source = "\
fn helper() { // lint:allow(funcorder)
    let _ = 1;
}

fn run() {
    helper();
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn allow_marker_on_caller_drops_its_calls() {
    let source = "\
fn helper() {}

// lint:allow(funcorder)
fn run() {
    helper();
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn allow_marker_inside_body_does_not_suppress() {
    let source = "\
fn helper() {
    // lint:allow(funcorder)
}

fn run() {
    helper();
}
";
    assert_eq!(lines(source), vec![1]);
}

#[test]
fn distant_or_other_allow_marker_does_not_suppress() {
    let source = "\
// lint:allow(funcorder)
#[inline]
fn first() {}

// lint:allow(funclen)
fn second() {}

fn run() {
    first();
    second();
}
";
    assert_eq!(lines(source), vec![3, 6]);
}
