// internal crates
use crate::rules::{
    commentedcode, doclen, docrestate, errfmt, fieldassert, filelen, funccomment, funclen,
    funcorder, genericname, mapkey, mutableglobal, namelen, nestdepth, privdoc, retvals,
    straycomment, todoissue, varname, Diagnostic, Input,
};

const ASSERT_PATH_RULES: &[Rule] = &[Rule::new(fieldassert::NAME, fieldassert::check)];

const PATH_RULES: &[Rule] = &[
    Rule::new(funclen::NAME, funclen::check),
    Rule::new(filelen::NAME, filelen::check),
    Rule::new(nestdepth::NAME, nestdepth::check),
    Rule::new(todoissue::NAME, todoissue::check),
    Rule::new(funcorder::NAME, funcorder::check),
    Rule::new(varname::NAME, varname::check),
    Rule::new(namelen::NAME, namelen::check),
    Rule::new(errfmt::NAME, errfmt::check),
    Rule::new(mutableglobal::NAME, mutableglobal::check),
    Rule::new(funccomment::NAME, funccomment::check),
    Rule::new(privdoc::NAME, privdoc::check),
    Rule::new(docrestate::NAME, docrestate::check),
    Rule::new(doclen::NAME, doclen::check),
    Rule::new(straycomment::NAME, straycomment::check),
    Rule::new(commentedcode::NAME, commentedcode::check),
    Rule::new(genericname::NAME, genericname::check),
    Rule::new(retvals::NAME, retvals::check),
    Rule::new(mapkey::NAME, mapkey::check),
];

pub fn validate_exclude(exclude: &[String]) -> Result<(), String> {
    match exclude.iter().find(|name| !is_rule_name(name)) {
        Some(name) => Err(format!("unknown lint rule: {name:?}")),
        None => Ok(()),
    }
}

fn is_rule_name(name: &str) -> bool {
    PATH_RULES
        .iter()
        .chain(ASSERT_PATH_RULES)
        .any(|rule| rule.name == name)
}

pub fn enabled_rules(exclude: &[String]) -> EnabledRules {
    EnabledRules {
        path: without_excluded(PATH_RULES, exclude),
        assert_path: without_excluded(ASSERT_PATH_RULES, exclude),
    }
}

fn without_excluded(rules: &[Rule], exclude: &[String]) -> Vec<Rule> {
    rules
        .iter()
        .filter(|rule| !exclude.iter().any(|name| name == rule.name))
        .copied()
        .collect()
}

#[derive(Clone, Copy)]
pub struct Rule {
    pub name: &'static str,
    pub check: fn(&Input) -> Vec<Diagnostic>,
}

impl Rule {
    const fn new(name: &'static str, check: fn(&Input) -> Vec<Diagnostic>) -> Self {
        Self { name, check }
    }
}

pub struct EnabledRules {
    pub path: Vec<Rule>,
    pub assert_path: Vec<Rule>,
}

#[cfg(test)]
mod tests;
