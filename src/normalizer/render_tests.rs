// internal crates
use crate::normalizer::render::*;
use crate::normalizer::resolve::{ImportNode, LeafKind};

#[test]
fn render_anchor_handles_self_alias_and_glob() {
    let mut self_tree = ImportNode::default();
    self_tree.insert(&[], &LeafKind::SelfImport);
    assert_eq!(render_anchor("http", &self_tree), "use crate::http;\n");

    let mut alias_tree = ImportNode::default();
    alias_tree.insert(&[], &LeafKind::Rename("api".to_string()));
    assert_eq!(
        render_anchor("http", &alias_tree),
        "use crate::http as api;\n"
    );

    let mut glob_tree = ImportNode::default();
    glob_tree.insert(&[], &LeafKind::Glob);
    assert_eq!(render_anchor("http", &glob_tree), "use crate::http::*;\n");
}
