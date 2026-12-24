// standard crates
use std::path::Path;

// internal crates
use crate::rules::{retvals::*, Limits};

#[test]
fn tuple_reported_with_message_at_fn_line() {
    let source = "\
#[must_use]
pub fn split(
    text: &str,
) -> (String, String) {
    todo!()
}
";
    let expected = "function `split` returns a tuple; return a named type for several values";
    let diagnostics = check(source);
    assert_eq!(lines(&diagnostics), vec![2]);
    assert_eq!(diagnostics[0].message, expected);
}

#[test]
fn tuple_return_types_reported() {
    let cases = [
        "(u8, u8)",
        "(T, bool)",
        "(u8,)",
        "Option<(u8, u8)>",
        "Result<(u8, u8), Error>",
        "Result<u8, (u8, u8)>",
        "Result<Option<(u8, u8)>, Error>",
        "io::Result<(u8, u8)>",
    ];
    for output in cases {
        let diagnostics = check(&format!("fn run() -> {output} {{}}\n"));
        assert_eq!(lines(&diagnostics), vec![1], "{output}");
    }
}

#[test]
fn single_value_return_types_not_reported() {
    let cases = [
        "",
        "-> ()",
        "-> &str",
        "-> u8",
        "-> Ref<'_, u8>",
        "-> Result<(), Error>",
        "-> Vec<(K, V)>",
        "-> Result<Vec<(K, V)>, Error>",
        "-> impl Iterator<Item = (K, V)>",
    ];
    for output in cases {
        let diagnostics = check(&format!("fn run() {output} {{}}\n"));
        assert!(diagnostics.is_empty(), "{output}");
    }
}

#[test]
fn inherent_and_trait_declaration_methods_reported() {
    let source = "\
impl Parser {
    const LIMIT: usize = 1;
    fn split(&self) -> (u8, u8) {}
}
trait Split {
    fn split(&self) -> (u8, u8);
}
";
    assert_eq!(lines(&check(source)), vec![3, 6]);
}

#[test]
fn trait_impl_method_exempt_but_nested_fn_reported() {
    let source = "\
impl Split for Parser {
    fn split(&self) -> (u8, u8) {
        fn halves() -> (u8, u8) {}
        halves()
    }
}
";
    assert_eq!(lines(&check(source)), vec![3]);
}

#[test]
fn nested_fn_in_free_fn_or_default_method_reported() {
    let source = "\
fn run() {
    fn halves() -> (u8, u8) {}
}
trait Split {
    fn split(&self) {
        fn halves() -> (u8, u8) {}
    }
}
";
    assert_eq!(lines(&check(source)), vec![2, 6]);
}

#[test]
fn closures_not_reported() {
    let source = "\
fn run() {
    let split = || -> (u8, u8) { (1, 2) };
}
";
    assert!(check(source).is_empty());
}

#[test]
fn allow_marker_on_or_above_fn_line_suppresses() {
    let source = "\
fn first() -> (u8, u8) {} // lint:allow(retvals)

// lint:allow(retvals)
fn second() -> (u8, u8) {}
fn third() -> (u8, u8) {}
";
    assert_eq!(lines(&check(source)), vec![5]);
}

#[test]
fn distant_or_other_allow_marker_does_not_suppress() {
    let source = "\
// lint:allow(retvals)

fn first() -> (u8, u8) {}
// lint:allow(funclen)
fn second() -> (u8, u8) {}
";
    assert_eq!(lines(&check(source)), vec![3, 5]);
}

fn check(source: &str) -> Vec<Diagnostic> {
    let ast = syn::parse_file(source).unwrap();
    let limits = Limits::default();
    super::check(&Input {
        path: Path::new("src/run.rs"),
        source,
        ast: &ast,
        limits: &limits,
    })
}

fn lines(diagnostics: &[Diagnostic]) -> Vec<usize> {
    diagnostics.iter().map(|diag| diag.line).collect()
}
