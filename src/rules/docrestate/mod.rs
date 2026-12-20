mod words;

// standard crates
use std::path::Path;

// internal crates
use crate::rules::{
    docrestate::words::restates, is_allowed_on_line_or_previous, Diagnostic, Input,
};

// external crates
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::visit::Visit;

const NAME: &str = "docrestate";
const HINT: &str = "say what it does or remove it";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let mut visitor = DocVisitor {
        path: input.path,
        lines: input.source.lines().collect(),
        diagnostics: Vec::new(),
    };
    visitor.visit_file(input.ast);
    visitor.diagnostics
}

struct DocVisitor<'a> {
    path: &'a Path,
    lines: Vec<&'a str>,
    diagnostics: Vec<Diagnostic>,
}

impl<'ast> Visit<'ast> for DocVisitor<'_> {
    fn visit_item(&mut self, node: &'ast syn::Item) {
        match node {
            syn::Item::Const(item) => self.check_doc(&item.attrs, &item.ident),
            syn::Item::Enum(item) => self.check_doc(&item.attrs, &item.ident),
            syn::Item::Fn(item) => self.check_doc(&item.attrs, &item.sig.ident),
            syn::Item::Mod(item) => self.check_doc(&item.attrs, &item.ident),
            syn::Item::Static(item) => self.check_doc(&item.attrs, &item.ident),
            syn::Item::Struct(item) => self.check_doc(&item.attrs, &item.ident),
            syn::Item::Trait(item) => self.check_doc(&item.attrs, &item.ident),
            syn::Item::Type(item) => self.check_doc(&item.attrs, &item.ident),
            syn::Item::Union(item) => self.check_doc(&item.attrs, &item.ident),
            _ => {}
        }
        syn::visit::visit_item(self, node);
    }

    fn visit_impl_item(&mut self, node: &'ast syn::ImplItem) {
        match node {
            syn::ImplItem::Const(item) => self.check_doc(&item.attrs, &item.ident),
            syn::ImplItem::Fn(item) => self.check_doc(&item.attrs, &item.sig.ident),
            syn::ImplItem::Type(item) => self.check_doc(&item.attrs, &item.ident),
            _ => {}
        }
        syn::visit::visit_impl_item(self, node);
    }

    fn visit_trait_item(&mut self, node: &'ast syn::TraitItem) {
        match node {
            syn::TraitItem::Const(item) => self.check_doc(&item.attrs, &item.ident),
            syn::TraitItem::Fn(item) => self.check_doc(&item.attrs, &item.sig.ident),
            syn::TraitItem::Type(item) => self.check_doc(&item.attrs, &item.ident),
            _ => {}
        }
        syn::visit::visit_trait_item(self, node);
    }

    fn visit_field(&mut self, node: &'ast syn::Field) {
        if let Some(ident) = &node.ident {
            self.check_doc(&node.attrs, ident);
        }
        syn::visit::visit_field(self, node);
    }

    fn visit_variant(&mut self, node: &'ast syn::Variant) {
        self.check_doc(&node.attrs, &node.ident);
        syn::visit::visit_variant(self, node);
    }

    fn visit_block(&mut self, _node: &'ast syn::Block) {}
}

impl DocVisitor<'_> {
    fn check_doc(&mut self, attrs: &[syn::Attribute], ident: &syn::Ident) {
        let values: Vec<&syn::Expr> = attrs.iter().filter_map(doc_value).collect();
        let Some(first) = values.first() else {
            return;
        };
        let texts: Option<Vec<String>> = values.iter().map(|value| literal_text(value)).collect();
        let Some(texts) = texts else {
            return;
        };
        let name = ident.unraw().to_string();
        if name == "_" || !restates(&name, &prose(&texts.join("\n"))) {
            return;
        }
        let line = first.span().start().line;
        if is_allowed_on_line_or_previous(&self.lines, line, NAME) {
            return;
        }
        self.diagnostics.push(Diagnostic {
            file: self.path.to_path_buf(),
            line,
            kind: NAME,
            message: format!("doc comment for `{name}` only restates its name; {HINT}"),
        });
    }
}

fn doc_value(attr: &syn::Attribute) -> Option<&syn::Expr> {
    let syn::Meta::NameValue(meta) = &attr.meta else {
        return None;
    };
    let is_outer_doc = matches!(attr.style, syn::AttrStyle::Outer) && meta.path.is_ident("doc");
    is_outer_doc.then_some(&meta.value)
}

fn literal_text(value: &syn::Expr) -> Option<String> {
    match value {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) => Some(text.value()),
        _ => None,
    }
}

fn prose(comment: &str) -> String {
    let lines: Vec<&str> = comment
        .lines()
        .map(|line| {
            let trimmed = line.trim_start();
            trimmed.strip_prefix('*').unwrap_or(trimmed)
        })
        .collect();
    lines.join(" ")
}

#[cfg(test)]
mod tests;
