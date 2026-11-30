// standard crates
use std::path::Path;

// internal crates
use crate::rules::{mutableglobal::*, Limits};

#[test]
fn static_reported_with_message() {
    let source = "\
static COUNTER: AtomicU32 = AtomicU32::new(0);
";
    let expected = "static `COUNTER` is a global variable; use a const or a function instead";
    assert_eq!(messages(source), vec![expected]);
}

#[test]
fn mutable_and_immutable_statics_reported() {
    let source = "\
static GREETING: &str = \"hi\";
pub static mut COUNTER: u32 = 0;
pub(crate) static CACHE: Mutex<Vec<u8>> = Mutex::new(Vec::new());
static PATTERN: LazyLock<Regex> = LazyLock::new(|| Regex::new(\"a\").unwrap());
";
    assert_eq!(lines(source), vec![1, 2, 3, 4]);
}

#[test]
fn nested_statics_reported() {
    let source = "\
fn run() {
    static CALLS: AtomicU32 = AtomicU32::new(0);
}
mod inner {
    static INNER: u8 = 0;
}
#[cfg(test)]
mod tests {
    static FIXTURE: &str = \"x\";
}
static OUTER: u8 = {
    static NESTED: u8 = 0;
    NESTED
};
";
    assert_eq!(lines(source), vec![2, 5, 9, 11, 12]);
}

#[test]
fn consts_locals_and_extern_statics_not_reported() {
    let source = "\
const LIMIT: u8 = 1;
const _: () = ();
fn run() -> &'static str {
    let count = 0;
    \"x\"
}
extern \"C\" {
    static environ: *const *const u8;
}
impl Holder<'static> {}
";
    assert!(lines(source).is_empty());
}

#[test]
fn allow_marker_on_static_line_suppresses() {
    let source = "\
static COUNTER: u8 = 0; // lint:allow(mutableglobal)
const LIMIT: u8 = 1;
static OTHER: u8 = 0;
";
    assert_eq!(lines(source), vec![3]);
}

#[test]
fn allow_marker_above_static_line_suppresses() {
    let source = "\
// lint:allow(mutableglobal)
static COUNTER: u8 = 0;
static OTHER: u8 = 0;
";
    assert_eq!(lines(source), vec![3]);
}

#[test]
fn distant_or_other_allow_marker_does_not_suppress() {
    let source = "\
// lint:allow(mutableglobal)
const LIMIT: u8 = 1;
static COUNTER: u8 = 0;
// lint:allow(funclen)
static OTHER: u8 = 0;
";
    assert_eq!(lines(source), vec![3, 5]);
}

#[test]
fn allow_marker_must_sit_below_attributes() {
    let source = "\
// lint:allow(mutableglobal)
#[allow(dead_code)]
static COUNTER: u8 = 0;

#[allow(dead_code)]
// lint:allow(mutableglobal)
static OTHER: u8 = 0;
";
    assert_eq!(lines(source), vec![3]);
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
