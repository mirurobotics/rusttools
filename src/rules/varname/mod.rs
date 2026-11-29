// standard crates
use std::ffi::OsStr;
use std::path::Path;

// internal crates
use crate::rules::{is_allowed_on_line_or_previous, macro_args, Diagnostic, Input};

// external crates
use syn::visit::Visit;

const NAME: &str = "varname";
const HINT: &str = "use a descriptive name";
const MIN_CHARS: usize = 3;
const ALLOWED_NAMES: [&str; 8] = ["i", "a", "b", "ok", "id", "db", "tx", "rx"];

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let mut visitor = NameVisitor {
        path: input.path,
        lines: input.source.lines().collect(),
        is_test_file: is_test_file(input.path),
        diagnostics: Vec::new(),
    };
    visitor.visit_file(input.ast);
    visitor.diagnostics
}

struct NameVisitor<'a> {
    path: &'a Path,
    lines: Vec<&'a str>,
    is_test_file: bool,
    diagnostics: Vec<Diagnostic>,
}

impl<'ast> Visit<'ast> for NameVisitor<'_> {
    fn visit_pat_ident(&mut self, node: &'ast syn::PatIdent) {
        if !is_constant_pattern(node) {
            self.check_ident(&node.ident);
        }
        syn::visit::visit_pat_ident(self, node);
    }

    fn visit_item_static(&mut self, node: &'ast syn::ItemStatic) {
        self.check_ident(&node.ident);
        syn::visit::visit_item_static(self, node);
    }

    fn visit_pat_type(&mut self, node: &'ast syn::PatType) {
        if !is_formatter(&node.ty) {
            syn::visit::visit_pat_type(self, node);
        }
    }

    fn visit_field_pat(&mut self, node: &'ast syn::FieldPat) {
        if node.colon_token.is_some() {
            syn::visit::visit_field_pat(self, node);
        }
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        if let Some(args) = macro_args(node) {
            self.visit_expr(&args);
        }
    }
}

impl NameVisitor<'_> {
    fn check_ident(&mut self, ident: &syn::Ident) {
        let name = ident.to_string();
        if self.is_allowed(&name) {
            return;
        }
        let line = ident.span().start().line;
        if is_allowed_on_line_or_previous(&self.lines, line, NAME) {
            return;
        }
        self.diagnostics.push(Diagnostic {
            file: self.path.to_path_buf(),
            line,
            kind: NAME,
            message: format!("variable name `{name}` is shorter than {MIN_CHARS} chars; {HINT}"),
        });
    }

    fn is_allowed(&self, name: &str) -> bool {
        let lowercase = name.to_lowercase();
        name.chars().count() >= MIN_CHARS
            || name.starts_with('_')
            || ALLOWED_NAMES.contains(&lowercase.as_str())
            || (self.is_test_file && lowercase == "tc")
    }
}

fn is_test_file(path: &Path) -> bool {
    let parts: Vec<&OsStr> = path.iter().collect();
    let Some(root) = parts
        .iter()
        .rposition(|&part| part == "src" || part == "tests")
    else {
        return false;
    };
    parts[root..]
        .iter()
        .any(|&part| part == "tests" || part == "tests.rs")
}

fn is_constant_pattern(node: &syn::PatIdent) -> bool {
    node.by_ref.is_none()
        && node.mutability.is_none()
        && node.subpat.is_none()
        && node.ident.to_string().starts_with(char::is_uppercase)
}

fn is_formatter(binding_type: &syn::Type) -> bool {
    match binding_type {
        syn::Type::Reference(reference) => is_formatter(&reference.elem),
        syn::Type::Path(path) => path
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "Formatter"),
        _ => false,
    }
}

#[cfg(test)]
mod tests;
