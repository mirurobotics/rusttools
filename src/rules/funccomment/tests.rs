// standard crates
use std::path::Path;

// internal crates
use crate::rules::{funccomment::*, Limits};

#[test]
fn comment_in_body_reported_with_message() {
    let source = "\
fn run() {
    // explain
    let value = 1;
}
";
    let expected = "comment inside a function body; make the code clear instead";
    assert_eq!(messages(source), vec![expected]);
}

#[test]
fn comments_in_every_kind_of_body_reported() {
    let source = "\
fn run() {
    let value = 1; // trailing
    /* block */
    let closure = || {
        // in closure
    };
}
impl Runner {
    fn step(&self) {
        // in method
    }
}
trait Step {
    fn step(&self) {
        // in default method
    }
}
";
    assert_eq!(lines(source), vec![2, 3, 5, 10, 15]);
}

#[test]
fn comments_outside_bodies_not_reported() {
    let source = "\
// module comment
fn run() {} // after body
fn sig(/* arg */ value: u8) {}
struct Holder {
    // field comment
    value: u8,
}
trait Step {
    // before declaration
    fn step(&self);
}
impl Runner { // impl comment
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn doc_comments_in_body_not_reported() {
    let source = "\
fn run() {
    /// doc
    let value = 1;
    /** doc */
    let other = 2;
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn comment_run_reported_once_at_first_line() {
    let source = "\
fn run() {
    // first
    // second
    /* block */
    // after block
}
";
    assert_eq!(lines(source), vec![2]);
}

#[test]
fn comments_beside_code_reported_separately() {
    let source = "\
fn run() {
    let first = 1; // lint:allow(funccomment)
    let second = 2; // stray note
    // SAFETY: the pointer is valid
    let third = 3; // read header
    // lint:allow(funccomment)
    /* hack */ let fourth = 4;
}
";
    assert_eq!(lines(source), vec![3, 5, 7]);
}

#[test]
fn directives_not_reported() {
    let source = "\
fn run(pointer: *const u8) -> u8 {
    let value = 1; // lint:allow(namelen)
    // SAFETY: the caller passes
    // a valid pointer
    unsafe { *pointer }
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn extra_slash_and_star_safety_comments_exempt() {
    let source = "\
fn run(pointer: *const u8) -> u8 {
    //// SAFETY: the caller passes a valid pointer
    unsafe { *pointer };
    /*** SAFETY: the pointer is valid */
    unsafe { *pointer }
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn allow_marker_suppresses_its_comment_run() {
    let source = "\
fn run() {
    // first
    // second
    // lint:allow(funccomment)
    let value = 1;
    /* block */
    // lint:allow(funccomment)
    let other = 2;
    // lint:allow(funclen)
    // reported
    let last = 3;
    /* multi
       line */
    // lint:allow(funccomment)
}
";
    assert_eq!(lines(source), vec![10]);
}

fn lines(source: &str) -> Vec<usize> {
    check(source).into_iter().map(|diag| diag.line).collect()
}

fn messages(source: &str) -> Vec<String> {
    let diagnostics = check(source);
    diagnostics.into_iter().map(|diag| diag.message).collect()
}

fn check(source: &str) -> Vec<Diagnostic> {
    let ast = syn::parse_file(source).unwrap();
    let limits = Limits::default();
    super::check(&Input {
        path: Path::new("src/lib.rs"),
        source,
        ast: &ast,
        limits: &limits,
    })
}
