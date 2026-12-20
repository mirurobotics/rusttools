// standard crates
use std::path::Path;

// internal crates
use crate::rules::{privdoc::*, Limits};

#[test]
fn private_doc_reported_with_message() {
    let source = "\
/// Runs.
fn run() {}
";
    let expected = "doc comment on an item outside the exported (`pub`) API";
    assert_eq!(messages(source), vec![expected]);
}

#[test]
fn docs_on_non_pub_items_reported() {
    let source = "\
/// a
const LIMIT: u8 = 1;
/// b
static NAME: &str = \"x\";
/// c
type Id = u8;
/// d
pub(crate) fn run() {}
/// e
pub(super) struct Holder;
/// f
pub(in crate::rules) union Bits {
    value: u8,
}
#[doc = \"g\"]
mod inner {
    /// h
    fn nested() {}
}
mod other {
    //! i
}
";
    assert_eq!(lines(source), vec![1, 3, 5, 7, 9, 11, 15, 17, 21]);
}

#[test]
fn docs_on_pub_items_not_reported() {
    let source = "\
/// a
pub const LIMIT: u8 = 1;
/// b
pub static NAME: &str = \"x\";
/// c
pub type Id = u8;
/// d
pub fn run() {}
/// e
pub struct Holder {
    /// f
    pub value: u8,
}
/// g
pub union Bits {
    /// h
    pub value: u8,
}
/// i
pub mod inner {
    //! j
    /// k
    pub fn nested() {}
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn field_docs_follow_field_and_parent_visibility() {
    let source = "\
pub struct Holder {
    /// a
    value: u8,
    /// b
    pub(crate) other: u8,
}
pub struct Pair(
    /// c
    u8,
    /// d
    pub u8,
);
struct Hidden {
    /// e
    pub value: u8,
}
union Bits {
    /// f
    pub value: u8,
}
pub union Shown {
    /// g
    value: u8,
}
";
    assert_eq!(lines(source), vec![2, 4, 8, 14, 18, 22]);
}

#[test]
fn variant_docs_follow_enum_visibility() {
    let source = "\
pub enum Shown {
    /// a
    One {
        /// b
        value: u8,
    },
}
enum Hidden {
    /// c
    One {
        /// d
        value: u8,
    },
    /// e
    Two(u8),
}
";
    assert_eq!(lines(source), vec![9, 11, 14]);
}

#[test]
fn trait_item_docs_follow_trait_visibility() {
    let source = "\
pub trait Shown {
    /// a
    const LIMIT: u8;
    /// b
    type Item;
    /// c
    fn run();
}
/// d
trait Hidden {
    /// e
    const LIMIT: u8;
    /// f
    type Item;
    /// g
    fn run();
    /// h
    shown!();
}
";
    assert_eq!(lines(source), vec![9, 11, 13, 15]);
}

#[test]
fn impl_item_docs_follow_item_visibility() {
    let source = "\
impl Holder {
    /// a
    pub const LIMIT: u8 = 1;
    /// b
    const OTHER: u8 = 1;
    /// c
    pub fn run() {}
    /// d
    fn helper() {}
}
impl Shown for Holder {
    /// e
    type Item = u8;
    /// f
    fn run() {}
}
";
    assert_eq!(lines(source), vec![4, 8, 12, 14]);
}

#[test]
fn file_docs_bodies_and_other_attrs_not_reported() {
    let source = "\
//! Crate docs.
fn run() {
    /// a
    fn nested() {}
}
#[doc(hidden)]
#[deprecated = \"old\"]
fn other() {}
// plain comment
fn third() {}
";
    assert!(lines(source).is_empty());
}

#[test]
fn allow_marker_suppresses() {
    let source = "\
// lint:allow(privdoc)
/// a
fn run() {}
/// b // lint:allow(privdoc)
fn other() {}
// lint:allow(doclen)
/// c
fn third() {}
";
    assert_eq!(lines(source), vec![7]);
}

#[test]
fn doc_below_other_attributes_reported_at_doc_line() {
    let source = "\
// lint:allow(privdoc)
#[derive(Debug)]
/// a
struct Holder;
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
