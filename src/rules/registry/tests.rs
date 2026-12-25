// internal crates
use crate::rules::registry::*;

#[test]
fn enabled_rules_leave_out_excluded_rules() {
    let exclude = [funclen::NAME, fieldassert::NAME].map(String::from);

    let enabled = enabled_rules(&exclude);

    let path_names: Vec<_> = enabled.path.iter().map(|rule| rule.name).collect();
    let expected: Vec<_> = PATH_RULES.iter().skip(1).map(|rule| rule.name).collect();
    assert_eq!(expected, path_names);
    assert!(enabled.assert_path.is_empty());
}

#[test]
fn without_excluded_keeps_rule_order() {
    let rules = ["first", "second", "third"].map(|name| Rule::new(name, |_| Vec::new()));

    let kept = without_excluded(&rules, &["second".to_string()]);

    let names: Vec<_> = kept.iter().map(|rule| rule.name).collect();
    assert_eq!(vec!["first", "third"], names);
}
