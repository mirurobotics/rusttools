// internal crates
use crate::rules::{is_allowed_on_line_or_previous, Diagnostic, Input, Limits};

// external crates
use syn::spanned::Spanned;
use syn::visit::Visit;

const NAME: &str = "doclen";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let mut visitor = DocVisitor {
        docs: Vec::new(),
        owner: 0,
        is_module_owner: true,
    };
    visitor.visit_file(input.ast);
    let lines: Vec<&str> = input.source.lines().collect();
    visitor
        .docs
        .chunk_by(is_same_doc)
        .filter_map(|group| over_limit(group, input.limits))
        .filter(|(line, _)| !is_allowed_on_line_or_previous(&lines, *line, NAME))
        .map(|(line, message)| Diagnostic {
            file: input.path.to_path_buf(),
            line,
            kind: NAME,
            message,
        })
        .collect()
}

struct Doc {
    owner: usize,
    line: usize,
    placement: DocPlacement,
    text: String,
}

#[derive(PartialEq)]
enum DocPlacement {
    Outer,
    Inner,
    Module,
}

struct DocVisitor {
    docs: Vec<Doc>,
    owner: usize,
    is_module_owner: bool,
}

impl<'ast> Visit<'ast> for DocVisitor {
    fn visit_item(&mut self, node: &'ast syn::Item) {
        self.enter_owner(matches!(node, syn::Item::Mod(_)));
        syn::visit::visit_item(self, node);
    }

    fn visit_impl_item(&mut self, node: &'ast syn::ImplItem) {
        self.enter_owner(false);
        syn::visit::visit_impl_item(self, node);
    }

    fn visit_trait_item(&mut self, node: &'ast syn::TraitItem) {
        self.enter_owner(false);
        syn::visit::visit_trait_item(self, node);
    }

    fn visit_foreign_item(&mut self, node: &'ast syn::ForeignItem) {
        self.enter_owner(false);
        syn::visit::visit_foreign_item(self, node);
    }

    fn visit_field(&mut self, node: &'ast syn::Field) {
        self.enter_owner(false);
        syn::visit::visit_field(self, node);
    }

    fn visit_variant(&mut self, node: &'ast syn::Variant) {
        self.enter_owner(false);
        syn::visit::visit_variant(self, node);
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        for attr in node.attrs.iter().filter(is_outer) {
            self.visit_attribute(attr);
        }
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        for attr in node.attrs.iter().filter(is_outer) {
            self.visit_attribute(attr);
        }
    }

    fn visit_trait_item_fn(&mut self, node: &'ast syn::TraitItemFn) {
        for attr in node.attrs.iter().filter(is_outer) {
            self.visit_attribute(attr);
        }
    }

    fn visit_attribute(&mut self, node: &'ast syn::Attribute) {
        let Some(text) = doc_text(node) else {
            return;
        };
        let placement = match node.style {
            syn::AttrStyle::Outer => DocPlacement::Outer,
            syn::AttrStyle::Inner(_) if self.is_module_owner => DocPlacement::Module,
            syn::AttrStyle::Inner(_) => DocPlacement::Inner,
        };
        self.docs.push(Doc {
            owner: self.owner,
            line: node.span().start().line,
            placement,
            text,
        });
    }
}

impl DocVisitor {
    fn enter_owner(&mut self, is_module: bool) {
        self.owner += 1;
        self.is_module_owner = is_module;
    }
}

fn is_outer(attr: &&syn::Attribute) -> bool {
    matches!(attr.style, syn::AttrStyle::Outer)
}

fn doc_text(attr: &syn::Attribute) -> Option<String> {
    let syn::Meta::NameValue(meta) = &attr.meta else {
        return None;
    };
    if !meta.path.is_ident("doc") {
        return None;
    }
    match &meta.value {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) => Some(text.value()),
        _ => None,
    }
}

fn is_same_doc(above: &Doc, below: &Doc) -> bool {
    above.owner == below.owner && above.placement == below.placement
}

fn over_limit(group: &[Doc], limits: &Limits) -> Option<(usize, String)> {
    let limit = match group[0].placement {
        DocPlacement::Module => limits.doclen_module,
        DocPlacement::Outer | DocPlacement::Inner => limits.doclen,
    };
    let count = prose_line_count(group);
    if limit == 0 || count <= limit {
        return None;
    }
    let message = format!("doc comment is {count} lines (limit {limit})");
    Some((group[0].line, message))
}

fn prose_line_count(group: &[Doc]) -> usize {
    let prose: Vec<bool> = group
        .iter()
        .flat_map(|doc| doc.text.split('\n'))
        .map(is_prose)
        .collect();
    let first = prose.iter().position(|is_line_prose| *is_line_prose);
    let last = prose.iter().rposition(|is_line_prose| *is_line_prose);
    match (first, last) {
        (Some(first), Some(last)) => last - first + 1,
        _ => 0,
    }
}

fn is_prose(line: &str) -> bool {
    !line
        .trim_matches(|symbol: char| symbol.is_whitespace() || symbol == '*')
        .is_empty()
}

#[cfg(test)]
mod tests;
