// standard crates
use std::path::Path;

// internal crates
use crate::rules::{docrestate::*, Limits};

#[test]
fn restating_doc_reported_with_message() {
    let source = "\
struct Holder;
/// Runs.
#[inline]
fn run() {}
";
    let diagnostics = check(source);
    let found: Vec<(usize, &str)> = diagnostics
        .iter()
        .map(|diag| (diag.line, diag.message.as_str()))
        .collect();
    let message = "doc comment for `run` only restates its name; say what it does or remove it";
    assert_eq!(found, vec![(2, message)]);
}

#[test]
fn doc_that_says_something_not_reported() {
    let source = "\
/// Starts the worker pool and blocks until shutdown.
fn run() {}
/// Returns the value.
fn compute() {}
///
fn blank() {}
/// Runs.
///
/// Blocks until shutdown.
fn run_loop() {}
#[doc(hidden)]
#[doc = include_str!(\"README.md\")]
fn hidden() {}
#[deprecated = \"Runs.\"]
fn runs() {}
fn undocumented() {}
";
    assert!(lines(source).is_empty());
}

#[test]
fn constructor_and_getter_docs_reported() {
    let source = "\
/// Creates a new client.
fn new_client() {}
/// Gets the user ID.
fn get_user_id() {}
/// Returns the user IDs.
fn user_ids() {}
/// Client is a client.
struct Client;
/// Timeout.
const TIMEOUT: u8 = 1;
/// Loading.
fn load() {}
/// Matches.
fn r#match() {}
";
    assert_eq!(lines(source), vec![1, 3, 5, 7, 9, 11, 13]);
}

#[test]
fn docs_on_every_named_item_reported() {
    let source = "\
/// The holder.
struct Holder {
    /// The name.
    name: u8,
}
/// The kind.
enum Kind {
    /// Empty.
    Empty,
}
/// The limit.
static LIMIT: u8 = 1;
/// The alias.
type Alias = u8;
/// The bits.
union Bits {
    value: u8,
}
/// The parser.
mod parser {}
/// The runner.
trait Runner {
    /// Runs.
    fn run(&self);
    /// The size.
    const SIZE: u8;
    /// The output.
    type Output;
}
impl Holder {
    /// Closes.
    fn close(&self) {}
    /// The max size.
    const MAX_SIZE: u8 = 1;
    /// The item.
    type Item = u8;
}
";
    let expected = vec![1, 3, 6, 8, 11, 13, 15, 19, 21, 23, 25, 27, 31, 33, 35];
    assert_eq!(lines(source), expected);
}

#[test]
fn block_doc_comments_read() {
    let source = "\
/** Runs. */
fn run() {}
/**
 * Stops.
 */
fn stop() {}
";
    assert_eq!(lines(source), vec![1, 3]);
}

#[test]
fn doc_with_unreadable_part_skipped() {
    let source = "\
/// Runs.
#[doc = include_str!(\"run.md\")]
fn run() {}
";
    assert!(lines(source).is_empty());
}

#[test]
fn inner_docs_not_read() {
    let source = "\
/// The parser.
mod parser {
    //! Splits import blocks into statements.
}
mod runner {
    //! The runner.
}
";
    assert_eq!(lines(source), vec![1]);
}

#[test]
fn quoted_values_and_symbols_not_reported() {
    let source = r#"
/// Separator is "/".
const SEPARATOR: &str = "/";
/// The `tick`.
const TICK: u8 = 1;
/// Letter is 'a'.
const LETTER: char = 'a';
/// 'max size'.
const MAX_SIZE: u8 = 1;
/// Plus returns +.
fn plus() {}
/// Empty returns [].
fn empty() {}
"#;
    assert!(lines(source).is_empty());
}

#[test]
fn unnamed_underscore_and_macro_items_skipped() {
    let source = "\
struct Pair(
    /// The pair.
    u8,
);
/// _ is _.
const _: u8 = 1;
impl Pair {
    stamp!();
}
trait Marker {
    stamp!();
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn docs_inside_function_bodies_skipped() {
    let source = "\
fn outer() {
    /// The count.
    const COUNT: u8 = 1;
    /// Runs.
    fn run() {}
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn plural_name_with_singular_word_reported() {
    let source = "\
/// The setting.
const SETTINGS: u8 = 1;
";
    assert_eq!(lines(source), vec![1]);
}

#[test]
fn allow_marker_above_doc_suppresses() {
    let source = "\
// lint:allow(docrestate)
/// Runs.
fn run() {}
// lint:allow(funclen)
/// Stops.
fn stop() {}
";
    assert_eq!(lines(source), vec![5]);
}

fn lines(source: &str) -> Vec<usize> {
    check(source).into_iter().map(|diag| diag.line).collect()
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
