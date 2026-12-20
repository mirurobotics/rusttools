// standard crates
use std::path::Path;

// internal crates
use crate::rules::{doclen::*, Limits};

const MIXED_DOCS: &str = "\
//! first
//! second
/// first
/// second
fn run() {}
";

#[test]
fn long_doc_reported_at_first_line_with_message() {
    let source = "\
struct Holder;
/// first
/// second
fn run() {}
";
    let diagnostics = check(source, &Limits::default());
    let found: Vec<(usize, &str)> = diagnostics
        .iter()
        .map(|diag| (diag.line, diag.message.as_str()))
        .collect();
    assert_eq!(found, vec![(2, "doc comment is 2 lines (limit 1)")]);
}

#[test]
fn docs_within_limit_not_reported() {
    let source = "\
/// one line
fn run() {}
///
///
fn empty() {}
#[doc(hidden)]
/// one line
#[deprecated = \"old\"]
#[doc = include_str!(\"README.md\")]
fn other() {}
";
    assert!(lines(source).is_empty());
}

#[test]
fn blank_edge_lines_not_counted() {
    let source = "\
///
/// one line
///
fn run() {}
/**
 * block line
 */
fn block() {}
";
    assert!(lines(source).is_empty());
}

#[test]
fn blank_inner_lines_counted_and_stars_trimmed() {
    let source = "\
/// first
///
/// third
fn run() {}
/**
 * first
 *
 *
 */
fn block() {}
";
    let limits = Limits {
        doclen: 2,
        ..Limits::default()
    };
    assert_eq!(check_lines(source, &limits), vec![1]);
}

#[test]
fn docs_on_every_documented_item_reported() {
    let source = "\
struct Holder {
    /// first
    /// second
    value: u8,
}
impl Holder {
    /// first
    /// second
    fn run() {}
}
/** first
    second */
const LIMIT: u8 = 1;
";
    assert_eq!(lines(source), vec![2, 7, 11]);
}

#[test]
fn docs_on_variants_trait_and_foreign_items_reported() {
    let source = "\
enum Kind {
    /// first
    /// second
    One,
}
trait Run {
    /// first
    /// second
    fn run() {}
}
extern \"C\" {
    /// first
    /// second
    fn external();
}
";
    assert_eq!(lines(source), vec![2, 7, 12]);
}

#[test]
fn docs_inside_function_bodies_skipped() {
    let source = "\
fn run() {
    //! first
    //! second
    /// first
    /// second
    fn nested() {}
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn module_doc_uses_module_threshold() {
    let source = "\
//! first
//! second
/// item doc
fn run() {}
mod inner {
    //! first
    //! second
    //! third
}
";
    let limits = Limits {
        doclen_module: 2,
        ..Limits::default()
    };
    assert_eq!(check_lines(source, &limits), vec![6]);
}

#[test]
fn inner_docs_outside_modules_use_doc_threshold() {
    let source = "\
trait Run {
    //! first
    //! second
}
impl Holder {
    //! first
    //! second
}
";
    assert_eq!(lines(source), vec![2, 6]);
}

#[test]
fn one_line_docs_on_adjacent_children_counted_apart() {
    let source = "\
struct Holder {
    /** first */ first: u8,
    /** second */ second: u8,
}
enum Kind {
    /// one
    One,
    /// two
    Two,
}
trait Run {
    /// first
    fn first();
    /// second
    fn second();
}
impl Holder {
    /// first
    fn first() {}
    /// second
    fn second() {}
}
extern \"C\" {
    /// first
    fn first();
    /// second
    fn second();
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn outer_and_inner_docs_on_one_trait_counted_together() {
    let source = "\
/// first
trait Run {
    //! second
}
";
    assert_eq!(lines(source), vec![1]);
}

#[test]
fn outer_and_inner_docs_on_one_mod_counted_apart() {
    let source = "\
/// one line
mod inner {
    //! first
    //! second
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn docs_in_const_initializer_blocks_reported() {
    let source = "\
const CHECK: () = {
    /// first
    /// second
    struct Holder;
};
";
    assert_eq!(lines(source), vec![2]);
}

#[test]
fn allow_marker_above_doc_suppresses() {
    let source = "\
// lint:allow(doclen)
/// first
/// second
fn run() {}
// lint:allow(funclen)
/// first
/// second
fn other() {}
";
    assert_eq!(lines(source), vec![6]);
}

#[test]
fn doc_threshold_zero_disables_only_item_docs() {
    let limits = Limits {
        doclen: 0,
        doclen_module: 1,
        ..Limits::default()
    };
    assert_eq!(check_lines(MIXED_DOCS, &limits), vec![1]);
}

#[test]
fn module_threshold_zero_disables_only_module_docs() {
    let limits = Limits {
        doclen_module: 0,
        ..Limits::default()
    };
    assert_eq!(check_lines(MIXED_DOCS, &limits), vec![3]);
}

fn lines(source: &str) -> Vec<usize> {
    check_lines(source, &Limits::default())
}

fn check_lines(source: &str, limits: &Limits) -> Vec<usize> {
    let diagnostics = check(source, limits);
    diagnostics.into_iter().map(|diag| diag.line).collect()
}

fn check(source: &str, limits: &Limits) -> Vec<Diagnostic> {
    let ast = syn::parse_file(source).unwrap();
    super::check(&Input {
        path: Path::new("src/lib.rs"),
        source,
        ast: &ast,
        limits,
    })
}
