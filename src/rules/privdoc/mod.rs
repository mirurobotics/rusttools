// standard crates
use std::path::Path;

// internal crates
use crate::rules::{is_allowed_on_line_or_previous, Diagnostic, Input};

// external crates
use syn::spanned::Spanned;
use syn::visit::Visit;

const NAME: &str = "privdoc";
const MESSAGE: &str = "doc comment outside the exported API; only `pub` items may be documented";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let mut visitor = DocVisitor {
        path: input.path,
        lines: input.source.lines().collect(),
        is_parent_pub: false,
        diagnostics: Vec::new(),
    };
    visitor.visit_file(input.ast);
    visitor.diagnostics
}

struct DocVisitor<'a> {
    path: &'a Path,
    lines: Vec<&'a str>,
    is_parent_pub: bool,
    diagnostics: Vec<Diagnostic>,
}

impl<'ast> Visit<'ast> for DocVisitor<'_> {
    fn visit_item_const(&mut self, node: &'ast syn::ItemConst) {
        self.check_docs(&node.attrs, is_pub(&node.vis));
    }

    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        let is_exported = is_pub(&node.vis);
        self.check_docs(&node.attrs, is_exported);
        for variant in &node.variants {
            self.check_docs(&variant.attrs, is_exported);
            for field in &variant.fields {
                self.check_docs(&field.attrs, is_exported);
            }
        }
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.check_docs(&node.attrs, is_pub(&node.vis));
    }

    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        self.check_docs(&node.attrs, is_pub(&node.vis));
        syn::visit::visit_item_mod(self, node);
    }

    fn visit_item_static(&mut self, node: &'ast syn::ItemStatic) {
        self.check_docs(&node.attrs, is_pub(&node.vis));
    }

    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        self.is_parent_pub = is_pub(&node.vis);
        self.check_docs(&node.attrs, self.is_parent_pub);
        syn::visit::visit_item_struct(self, node);
    }

    fn visit_item_trait(&mut self, node: &'ast syn::ItemTrait) {
        self.is_parent_pub = is_pub(&node.vis);
        self.check_docs(&node.attrs, self.is_parent_pub);
        syn::visit::visit_item_trait(self, node);
    }

    fn visit_item_type(&mut self, node: &'ast syn::ItemType) {
        self.check_docs(&node.attrs, is_pub(&node.vis));
    }

    fn visit_item_union(&mut self, node: &'ast syn::ItemUnion) {
        self.is_parent_pub = is_pub(&node.vis);
        self.check_docs(&node.attrs, self.is_parent_pub);
        syn::visit::visit_item_union(self, node);
    }

    fn visit_field(&mut self, node: &'ast syn::Field) {
        self.check_docs(&node.attrs, self.is_parent_pub && is_pub(&node.vis));
    }

    fn visit_trait_item_const(&mut self, node: &'ast syn::TraitItemConst) {
        self.check_docs(&node.attrs, self.is_parent_pub);
    }

    fn visit_trait_item_fn(&mut self, node: &'ast syn::TraitItemFn) {
        self.check_docs(&node.attrs, self.is_parent_pub);
    }

    fn visit_trait_item_type(&mut self, node: &'ast syn::TraitItemType) {
        self.check_docs(&node.attrs, self.is_parent_pub);
    }

    fn visit_impl_item_const(&mut self, node: &'ast syn::ImplItemConst) {
        self.check_docs(&node.attrs, is_pub(&node.vis));
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.check_docs(&node.attrs, is_pub(&node.vis));
    }

    fn visit_impl_item_type(&mut self, node: &'ast syn::ImplItemType) {
        self.check_docs(&node.attrs, is_pub(&node.vis));
    }
}

impl DocVisitor<'_> {
    fn check_docs(&mut self, attrs: &[syn::Attribute], is_exported: bool) {
        if is_exported {
            return;
        }
        let Some(doc) = attrs.iter().find(|attr| is_doc_comment(attr)) else {
            return;
        };
        let line = doc.span().start().line;
        if is_allowed_on_line_or_previous(&self.lines, line, NAME) {
            return;
        }
        self.diagnostics.push(Diagnostic {
            file: self.path.to_path_buf(),
            line,
            kind: NAME,
            message: MESSAGE.to_string(),
        });
    }
}

fn is_pub(vis: &syn::Visibility) -> bool {
    matches!(vis, syn::Visibility::Public(_))
}

fn is_doc_comment(attr: &syn::Attribute) -> bool {
    matches!(&attr.meta, syn::Meta::NameValue(meta) if meta.path.is_ident("doc"))
}

#[cfg(test)]
mod tests;
