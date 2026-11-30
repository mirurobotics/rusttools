// standard crates
use std::path::PathBuf;

// internal crates
use crate::rules::varname::tests::*;

#[test]
fn short_let_reports_violation() {
    let source = "\
fn run() {
    let n = 1;
}
";
    let violations: Vec<_> = check(source)
        .into_iter()
        .map(|diag| (diag.file, diag.line, diag.kind, diag.message))
        .collect();
    let expected = (
        PathBuf::from("src/lib.rs"),
        2,
        "varname",
        String::from("variable name `n` is shorter than 3 chars; use a descriptive name"),
    );
    assert_eq!(violations, vec![expected]);
}

#[test]
fn local_bindings_reported() {
    let source = "\
fn run(pair: (u8, u8), point: Point) {
    let lv = 1;
    let (tl, _) = pair;
    let Point { xa: sp, .. } = point;
    let at @ Some(su) = None::<u8> else { return };
    match pair {
        (ma, _) => {}
    }
    if let Some(il) = None::<u8> {}
    while let Some(wl) = None::<u8> {}
    for fl in 0..1 {}
}
";
    assert_eq!(lines(source), vec![2, 3, 4, 5, 5, 7, 9, 10, 11]);
}

#[test]
fn parameters_reported() {
    let source = "\
fn run(pa: u8) {
    let _ = |cp: u8, cq| cp;
}

impl Point {
    fn area(&self, mp: u8) {}
}

trait Shape {
    fn area(&self, tp: u8);
}
";
    assert_eq!(lines(source), vec![1, 2, 2, 6, 10]);
}

#[test]
fn statics_reported_with_their_initializers() {
    let source = "\
static ST: u8 = 0;
static CALL: fn(u8) -> u8 = |cv| cv;
static DB: u8 = 0;
";
    assert_eq!(lines(source), vec![1, 2]);
}

#[test]
fn non_binding_names_not_checked() {
    let source = "\
const CO: u8 = 0;

struct Pt<T> {
    xa: T,
}

enum En {
    Va(u8),
}

impl<T> Pt<T> {
    fn go<'a>(&'a self, apply: fn(xb: u8) -> u8) -> u8 {
        CO
    }
}

fn run(xc: u8) {}
";
    assert_eq!(lines(source), vec![17]);
}

#[test]
fn constant_patterns_not_checked() {
    let source = "\
const CR: u8 = 13;

fn run(byte: u8) {
    match byte {
        CR => {}
        ref RF => {}
        mut MV => {}
        SB @ 1 => {}
        _ => {}
    }
}
";
    assert_eq!(lines(source), vec![6, 7, 8]);
}

#[test]
fn bindings_in_macro_args_reported() {
    let source = "\
fn run(items: &[u8]) {
    assert!(items.iter().any(|el| *el == 1));
    println!(\"{}\", { let mv = 1; mv });
    skip!(|sk| sk =>);
}
";
    assert_eq!(lines(source), vec![2, 3]);
}
