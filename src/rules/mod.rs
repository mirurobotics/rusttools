mod commentedcode;
mod comments;
mod doclen;
mod docrestate;
mod docs;
mod errfmt;
mod fieldassert;
mod filelen;
mod funccomment;
mod funclen;
mod funcorder;
mod mutableglobal;
mod namelen;
mod nestdepth;
mod privdoc;
mod straycomment;
mod todoissue;
mod varname;

// standard crates
use std::path::{Path, PathBuf};

// external crates
use clap::Args;
use proc_macro2::{Delimiter, Group, TokenTree};

const DEFAULT_FIELD_ASSERT: usize = 4;
const DEFAULT_FUNCLEN: usize = 30;
const DEFAULT_FILELEN: usize = 300;
const DEFAULT_NESTDEPTH: usize = 2;
const DEFAULT_DOCLEN: usize = 1;
const DEFAULT_DOCLEN_MODULE: usize = 20;

pub const ALLOW_MARKER: &str = "lint:allow(";

#[derive(Args, Debug, PartialEq)]
pub struct Limits {
    /// Minimum field-asserts on the same receiver to flag (default: 4)
    #[arg(
        long = "assert-threshold",
        value_name = "ASSERT_THRESHOLD",
        default_value_t = DEFAULT_FIELD_ASSERT
    )]
    pub field_assert: usize,

    /// Max non-blank, non-comment body lines per function, tests included (0 disables)
    #[arg(
        long = "funclen-threshold",
        value_name = "FUNCLEN_THRESHOLD",
        default_value_t = DEFAULT_FUNCLEN
    )]
    pub funclen: usize,

    #[arg(
        long = "filelen-threshold",
        value_name = "FILELEN_THRESHOLD",
        default_value_t = DEFAULT_FILELEN,
        help = "Max non-blank, non-comment lines per file (0 disables)"
    )]
    pub filelen: usize,

    #[arg(
        long = "nestdepth-threshold",
        value_name = "NESTDEPTH_THRESHOLD",
        default_value_t = DEFAULT_NESTDEPTH,
        help = "Max nested control-flow blocks in a function or closure body (0 disables)"
    )]
    pub nestdepth: usize,

    #[arg(
        long = "doclen-threshold",
        value_name = "DOCLEN_THRESHOLD",
        default_value_t = DEFAULT_DOCLEN,
        help = "Max prose lines per doc comment (0 disables)"
    )]
    pub doclen: usize,

    #[arg(
        long = "doclen-module-threshold",
        value_name = "DOCLEN_MODULE_THRESHOLD",
        default_value_t = DEFAULT_DOCLEN_MODULE,
        help = "Max prose lines per inner (`//!`) doc comment of a file or `mod` (0 disables)"
    )]
    pub doclen_module: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            field_assert: DEFAULT_FIELD_ASSERT,
            funclen: DEFAULT_FUNCLEN,
            filelen: DEFAULT_FILELEN,
            nestdepth: DEFAULT_NESTDEPTH,
            doclen: DEFAULT_DOCLEN,
            doclen_module: DEFAULT_DOCLEN_MODULE,
        }
    }
}

pub const ASSERT_PATH_RULES: &[Rule] = &[Rule::new(fieldassert::NAME, fieldassert::check)];

pub const PATH_RULES: &[Rule] = &[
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
];

pub fn enabled_rules(exclude: &[String]) -> Result<EnabledRules, String> {
    if let Some(name) = exclude.iter().find(|name| !is_rule_name(name)) {
        return Err(format!("unknown lint rule: {name:?}"));
    }
    Ok(EnabledRules {
        path: without_excluded(PATH_RULES, exclude),
        assert_path: without_excluded(ASSERT_PATH_RULES, exclude),
    })
}

fn is_rule_name(name: &str) -> bool {
    PATH_RULES
        .iter()
        .chain(ASSERT_PATH_RULES)
        .any(|rule| rule.name == name)
}

fn without_excluded(rules: &[Rule], exclude: &[String]) -> Vec<Rule> {
    rules
        .iter()
        .filter(|rule| !exclude.iter().any(|name| name == rule.name))
        .copied()
        .collect()
}

pub fn check_files(files: &[PathBuf], rules: &[Rule], limits: &Limits) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for path in files {
        let Ok(source) = std::fs::read_to_string(path) else {
            continue;
        };
        let Ok(ast) = syn::parse_file(&source) else {
            continue;
        };
        let input = Input {
            path,
            source: &source,
            ast: &ast,
            limits,
        };
        diagnostics.extend(rules.iter().flat_map(|rule| (rule.check)(&input)));
    }
    diagnostics.sort_by(|a, b| a.file.cmp(&b.file).then(a.line.cmp(&b.line)));
    diagnostics
}

pub fn is_allowed_on_line_or_previous(lines: &[&str], line_number: usize, rule: &str) -> bool {
    let has_marker = |candidate_line: usize| {
        candidate_line >= 1
            && lines
                .get(candidate_line - 1)
                .is_some_and(|text| has_allow_marker(text, rule))
    };
    has_marker(line_number) || has_marker(line_number.saturating_sub(1))
}

pub fn has_allow_marker(line: &str, rule: &str) -> bool {
    line.contains(&format!("{ALLOW_MARKER}{rule})"))
}

pub fn is_code_line(line: &str) -> bool {
    let trimmed = line.trim();
    !trimmed.is_empty() && !trimmed.starts_with("//")
}

pub fn macro_args(mac: &syn::Macro) -> Option<syn::Expr> {
    let group = Group::new(Delimiter::Bracket, mac.tokens.clone());
    syn::parse2(TokenTree::Group(group).into()).ok()
}

pub fn is_test_fn(item_fn: &syn::ItemFn) -> bool {
    item_fn.attrs.iter().any(|attr| {
        if let syn::Meta::Path(ref path) = attr.meta {
            if path
                .segments
                .last()
                .is_some_and(|segment| segment.ident == "test")
            {
                return true;
            }
        }
        if let syn::Meta::List(ref list) = attr.meta {
            if list
                .path
                .segments
                .last()
                .is_some_and(|segment| segment.ident == "test")
            {
                return true;
            }
        }
        false
    })
}

pub fn is_outer(attr: &&syn::Attribute) -> bool {
    matches!(attr.style, syn::AttrStyle::Outer)
}

pub fn is_constant_pattern(node: &syn::PatIdent) -> bool {
    node.by_ref.is_none()
        && node.mutability.is_none()
        && node.subpat.is_none()
        && node.ident.to_string().starts_with(char::is_uppercase)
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

pub struct Input<'a> {
    pub path: &'a Path,
    pub source: &'a str,
    pub ast: &'a syn::File,
    pub limits: &'a Limits,
}

pub struct Diagnostic {
    pub file: PathBuf,
    pub line: usize,
    pub kind: &'static str,
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    // external crates
    use tempfile::tempdir;

    #[test]
    fn check_files_sorts_by_file_then_line() {
        let dir = tempdir().unwrap();
        let a = dir.path().join("a.rs");
        let b = dir.path().join("b.rs");
        std::fs::write(&a, "").unwrap();
        std::fs::write(&b, "").unwrap();
        let limits = Limits::default();

        let diagnostics = check_files(&[b.clone(), a.clone()], &[late, early], &limits);

        let order: Vec<_> = diagnostics
            .into_iter()
            .map(|diag| (diag.file, diag.line))
            .collect();
        assert_eq!(order, vec![(a.clone(), 2), (a, 9), (b.clone(), 2), (b, 9)]);
    }

    #[test]
    fn test_is_test_fn_plain() {
        let item: syn::ItemFn = syn::parse_str(
            r#"
                #[test]
                fn my_test() {}
                "#,
        )
        .unwrap();
        assert!(is_test_fn(&item));
    }

    #[test]
    fn test_is_test_fn_tokio() {
        let item: syn::ItemFn = syn::parse_str(
            r#"
                #[tokio::test]
                async fn my_test() {}
                "#,
        )
        .unwrap();
        assert!(is_test_fn(&item));
    }

    #[test]
    fn test_is_test_fn_with_args() {
        let item: syn::ItemFn = syn::parse_str(
            r#"
                #[tokio::test(flavor = "multi_thread")]
                async fn my_test() {}
                "#,
        )
        .unwrap();
        assert!(is_test_fn(&item));
    }

    #[test]
    fn test_is_not_test_fn() {
        let item: syn::ItemFn = syn::parse_str(
            r#"
                fn helper() {}
                "#,
        )
        .unwrap();
        assert!(!is_test_fn(&item));
    }

    #[test]
    fn test_is_not_test_fn_with_other_attrs() {
        let item: syn::ItemFn = syn::parse_str(
            r#"
                #[inline]
                #[allow(dead_code)]
                fn helper() {}
                "#,
        )
        .unwrap();
        assert!(!is_test_fn(&item));
    }

    fn late(input: &Input) -> Vec<Diagnostic> {
        diagnostic_at(input, 9)
    }

    fn early(input: &Input) -> Vec<Diagnostic> {
        diagnostic_at(input, 2)
    }

    fn diagnostic_at(input: &Input, line: usize) -> Vec<Diagnostic> {
        vec![Diagnostic {
            file: input.path.to_path_buf(),
            line,
            kind: "test",
            message: String::new(),
        }]
    }
}
