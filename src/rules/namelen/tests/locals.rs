// standard crates
use std::path::PathBuf;

// internal crates
use crate::rules::namelen::tests::*;

#[test]
fn long_local_reports_violation() {
    let source = "\
fn run() {
    let local_name_over_limit = 1;
}
";
    let violations: Vec<_> = check(source)
        .into_iter()
        .map(|diag| (diag.file, diag.line, diag.kind, diag.message))
        .collect();
    let expected = (
        PathBuf::from("src/lib.rs"),
        2,
        "namelen",
        String::from("name `local_name_over_limit` is 21 chars (limit 20); use a shorter name"),
    );
    assert_eq!(violations, vec![expected]);
}

#[test]
fn locals_over_20_chars_reported() {
    let source = "\
fn run(param_name_over_limit: u8) {
    let local_names_at_limit = 1;
    let local_name_over_limit = 2;
    let _ = |closure_param_too_long| 0;
    if let Some(if_let_name_is_too_long) = None::<u8> {}
    for loop_name_far_too_long in 0..1 {}
    match 0 {
        match_arm_name_too_long => {}
    }
}
";
    assert_eq!(lines(source), vec![1, 3, 4, 5, 6, 8]);
}

#[test]
fn method_params_over_20_chars_reported() {
    let source = "\
impl Pair {
    fn run(&self, method_param_too_long_x: u8) {}
}
trait Shape {
    fn run(&self, trait_param_too_long_xx: u8);
}
";
    assert_eq!(lines(source), vec![2, 5]);
}

#[test]
fn locals_in_macro_args_reported() {
    let source = "\
fn run(items: &[u8]) {
    assert!(items.iter().any(|macro_closure_too_long| *macro_closure_too_long == 1));
    skip!(|unparsed_closure_too_long| =>);
}
";
    assert_eq!(lines(source), vec![2]);
}

#[test]
fn constant_patterns_and_shorthand_not_checked() {
    let source = "\
const CONSTANT_NAME_IN_PATTERN: u8 = 0;

fn run(byte: u8, config: Config) {
    match byte {
        CONSTANT_NAME_IN_PATTERN => {}
        _ => {}
    }
    let Config { shorthand_field_name_ok, .. } = config;
    let Config { shorthand_field_name_ok: field_binding_too_long, .. } = config;
}
";
    assert_eq!(lines(source), vec![9]);
}

#[test]
fn name_length_counts_chars_not_bytes() {
    let source = "\
fn run() {
    let ääääääääääääääääääää = 1;
    let äääääääääääääääääääää = 2;
}
";
    assert_eq!(lines(source), vec![3]);
}
