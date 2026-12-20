// standard crates
use std::path::Path;

// internal crates
use crate::rules::{straycomment::*, Limits};

#[test]
fn section_banner_reported_once_with_message() {
    let source = "\
fn run() {}

// ----------------
// Helpers
// ----------------

fn helper() {}
";
    let expected =
        "comment is not attached to code; remove it or move it directly above the code it describes";
    assert_eq!(lines(source), vec![3]);
    assert_eq!(messages(source), vec![expected]);
}

#[test]
fn loose_comments_in_items_reported() {
    let source = "\
struct Holder {
    first: u8,
    // more fields later
}
const LIMITS: [u8; 2] = [
    1,
    2,
    // three is next
];
impl Holder {
    // methods

    fn run(&self) {}
}
fn last() {}
// the end
";
    assert_eq!(lines(source), vec![3, 8, 11, 16]);
}

#[test]
fn attached_comments_not_reported() {
    let source = "\
// Copyright 2026 Example.

//! Crate docs.

// standard crates
use std::fs;

// a constant
const LIMIT: u8 = 1; // trailing
/* block */ const OTHER: u8 = 2;
// explains the struct
/// Doc for the struct.
#[derive(Debug)]
struct Holder {
    // explains the field
    value: u8,
}
/* explains
   the function */
fn run(/* arg */ value: u8) {}
fn sig(
    // explains the parameter
    value: u8,
) {
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn every_run_before_first_token_not_reported() {
    let source = "\
// Copyright 2026 Example.

// Licensed under the example license.

fn run() {}
";
    assert!(lines(source).is_empty());
}

#[test]
fn comment_after_inner_docs_reported() {
    let source = "\
//! Crate docs.

// loose note

fn run() {}
";
    assert_eq!(lines(source), vec![3]);
}

#[test]
fn header_after_shebang_not_reported() {
    let source = "\
#!/usr/bin/env rust-script
// Copyright 2026 Example.

fn main() {}
";
    assert!(lines(source).is_empty());
}

#[test]
fn comments_in_function_bodies_not_reported() {
    let source = "\
fn run() {
    let value = 1;
    // left for funccomment

}
impl Holder {
    fn step(&self) {
        // left for funccomment
    }
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn doc_comments_not_reported() {
    let source = "\
fn run() {}
/// doc

/** doc */

fn other() {}
";
    assert!(lines(source).is_empty());
}

#[test]
fn allow_markers_handled() {
    let source = "\
fn run() {}

// lint:allow(straycomment)
// banner

// lint:allow(funclen)

// lint:allow(funclen)
// reported

fn other() {}
";
    assert_eq!(lines(source), vec![9]);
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
