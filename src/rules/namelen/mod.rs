// standard crates
use std::path::Path;

// internal crates
use crate::rules::{
    is_allowed_on_line_or_previous, is_constant_pattern, is_test_fn, macro_args, Diagnostic, Input,
};

// external crates
use syn::visit::Visit;

const NAME: &str = "namelen";
const HINT: &str = "use a shorter name";
const MAX_CHARS: usize = 30;
const MAX_LOCAL_CHARS: usize = 20;
const MAX_TEST_CHARS: usize = 50;

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let mut visitor = NameVisitor {
        path: input.path,
        lines: input.source.lines().collect(),
        in_trait_impl: false,
        diagnostics: Vec::new(),
    };
    visitor.visit_file(input.ast);
    visitor.diagnostics
}

struct NameVisitor<'a> {
    path: &'a Path,
    lines: Vec<&'a str>,
    in_trait_impl: bool,
    diagnostics: Vec<Diagnostic>,
}

impl<'ast> Visit<'ast> for NameVisitor<'_> {
    fn visit_item(&mut self, node: &'ast syn::Item) {
        if let Some(ident) = item_name(node) {
            self.check_ident(ident, item_limit(node));
        }
        syn::visit::visit_item(self, node);
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        let in_trait_impl = std::mem::replace(&mut self.in_trait_impl, node.trait_.is_some());
        syn::visit::visit_item_impl(self, node);
        self.in_trait_impl = in_trait_impl;
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        if !self.in_trait_impl {
            self.check_ident(&node.sig.ident, MAX_CHARS);
        }
        syn::visit::visit_impl_item_fn(self, node);
    }

    fn visit_trait_item_fn(&mut self, node: &'ast syn::TraitItemFn) {
        self.check_ident(&node.sig.ident, MAX_CHARS);
        syn::visit::visit_trait_item_fn(self, node);
    }

    fn visit_field(&mut self, node: &'ast syn::Field) {
        if let Some(ident) = &node.ident {
            self.check_ident(ident, MAX_CHARS);
        }
        syn::visit::visit_field(self, node);
    }

    fn visit_variant(&mut self, node: &'ast syn::Variant) {
        self.check_ident(&node.ident, MAX_CHARS);
        syn::visit::visit_variant(self, node);
    }

    fn visit_pat_ident(&mut self, node: &'ast syn::PatIdent) {
        if !is_constant_pattern(node) {
            self.check_ident(&node.ident, MAX_LOCAL_CHARS);
        }
        syn::visit::visit_pat_ident(self, node);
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
    fn check_ident(&mut self, ident: &syn::Ident, limit: usize) {
        let name = ident.to_string();
        let length = name.chars().count();
        if length <= limit {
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
            message: format!("name `{name}` is {length} chars (limit {limit}); {HINT}"),
        });
    }
}

fn item_name(node: &syn::Item) -> Option<&syn::Ident> {
    match node {
        syn::Item::Const(item) => Some(&item.ident),
        syn::Item::Enum(item) => Some(&item.ident),
        syn::Item::Fn(item) => Some(&item.sig.ident),
        syn::Item::Static(item) => Some(&item.ident),
        syn::Item::Struct(item) => Some(&item.ident),
        syn::Item::Trait(item) => Some(&item.ident),
        syn::Item::Type(item) => Some(&item.ident),
        syn::Item::Union(item) => Some(&item.ident),
        _ => None,
    }
}

fn item_limit(node: &syn::Item) -> usize {
    match node {
        syn::Item::Fn(item) if is_test_fn(item) => MAX_TEST_CHARS,
        _ => MAX_CHARS,
    }
}

#[cfg(test)]
mod tests;
