// standard crates
use std::path::PathBuf;

// internal crates
use crate::rules::funcorder::tests::*;

#[test]
fn callee_above_caller_reports_violation() {
    let source = "\
fn helper() {}

fn run() {
    helper();
}
";
    let violations: Vec<_> = check(source)
        .into_iter()
        .map(|diag| (diag.file, diag.line, diag.kind, diag.message))
        .collect();
    let expected = (
        PathBuf::from("src/lib.rs"),
        1,
        "funcorder",
        String::from("function `helper` should be below its last caller `run`"),
    );
    assert_eq!(violations, vec![expected]);
}

#[test]
fn names_last_caller_once() {
    let source = "\
fn helper() {
    external();
}

fn first() {
    helper();
}

fn second() {
    helper();
}
";
    assert_eq!(
        messages(source),
        vec!["function `helper` should be below its last caller `second`"]
    );
}

#[test]
fn callee_below_all_callers_allowed() {
    let source = "\
fn run() {
    first();
    second();
}

fn first() {
    second();
}

fn second() {}
";
    assert!(lines(source).is_empty());
}

#[test]
fn function_reference_counts_as_call() {
    let source = "\
fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

fn run(text: &str) -> bool {
    text.chars().all(is_digit)
}
";
    assert_eq!(lines(source), vec![1]);
}

#[test]
fn calls_in_nested_macros_counted() {
    let source = "\
fn helper() -> u8 {
    1
}

fn nested() -> u8 {
    2
}

fn run() {
    assert_eq!(helper(), 1);
    assert!(matches!(nested(), 2));
}
";
    assert_eq!(lines(source), vec![1, 5]);
}

#[test]
fn locals_paths_and_unparsed_macros_not_counted() {
    let source = "\
fn value() -> u8 {
    1
}

fn helper() {}

fn run(value: u8) -> u8 {
    super::helper();
    skip!(helper =>);
    let total;
    total = value;
    total
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn cycle_needs_only_outside_caller_above() {
    let source = "\
fn a() {
    b();
}

fn b() {
    a();
    b();
}

fn entry() {
    a();
}
";
    assert_eq!(lines(source), vec![1]);
}

#[test]
fn binding_named_like_callee_still_counts_call() {
    let source = "\
fn total() -> u8 {
    1
}

fn config() -> Option<u8> {
    None
}

fn line() -> Vec<u8> {
    Vec::new()
}

fn run() -> u8 {
    let total = total();
    if let Some(config) = config() {}
    for line in line() {}
    total
}
";
    assert_eq!(lines(source), vec![1, 5, 9]);
}

#[test]
fn branch_binding_out_of_scope_does_not_hide_call() {
    let source = "\
fn b() {}
fn c() {}
fn d() {}
fn e() {}

fn run() {
    if let Some(b) = None {}
    if let Some(c) = None {
    } else {
        c();
    }
    while let Some(d) = None {}
    match None {
        Some(e) => {}
        _ => {}
    }
    b();
    d();
    e();
}
";
    assert_eq!(lines(source), vec![1, 2, 3, 4]);
}

#[test]
fn block_binding_out_of_scope_does_not_hide_call() {
    let source = "\
fn b() {}
fn c() {}
fn d() {}

fn run() {
    let _ = |b: u8| b;
    for c in [] {}
    {
        let d = 1;
    }
    b();
    c();
    d();
}
";
    assert_eq!(lines(source), vec![1, 2, 3]);
}

#[test]
fn binding_in_scope_hides_same_named_call() {
    let source = "\
fn b() {} fn c() {} fn d() {} fn e() {} fn f() {}
fn g() {}
fn h() {}
fn i() {}
fn j() {}
fn k() {}

fn run() {
    if let Some(b) = None {
        b();
        g();
    }
    match None {
        Some(c) => { c(); h() }
        _ => {}
    }
    let _ = |d: fn()| { d(); i() };
    for e in [] {
        e();
        j();
    }
    while let Some(f) = None {
        f();
        k();
    }
}
";
    assert_eq!(lines(source), vec![2, 3, 4, 5, 6]);
}

#[test]
fn parameter_called_like_function_not_counted() {
    let source = "\
fn helper() {}

fn run(helper: impl Fn()) {
    helper();
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn caller_only_in_own_cycle_allowed() {
    let source = "\
fn a() {
    b();
}

fn b() {
    a();
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn same_named_functions_share_cycles() {
    let source = "\
#[cfg(unix)]
fn a() {
    b();
}

#[cfg(not(unix))]
fn a() {}

fn b() {
    a();
}

#[cfg(unix)]
fn c() {}

#[cfg(not(unix))]
fn c() {
    d();
}

fn d() {
    c();
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn inline_module_checked_as_own_scope() {
    let source = "\
mod other;

fn helper() {}

mod tests {
    fn run() {
        helper();
    }

    fn check() {}

    fn case() {
        check();
    }
}
";
    assert_eq!(lines(source), vec![10]);
}

#[test]
fn const_initializer_is_not_a_caller() {
    let source = "\
const LIMIT: u8 = limit();

const fn limit() -> u8 {
    1
}
";
    assert!(lines(source).is_empty());
}
