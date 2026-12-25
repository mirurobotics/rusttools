// internal crates
use crate::rules::registry::*;

#[test]
fn without_excluded_keeps_rule_order() {
    let rules = ["first", "second", "third"].map(|name| Rule::new(name, |_| Vec::new()));

    let kept = without_excluded(&rules, &["second".to_string()]);

    let names: Vec<_> = kept.iter().map(|rule| rule.name).collect();
    assert_eq!(vec!["first", "third"], names);
}
