// internal crates
use crate::rules::{is_allowed_on_line_or_previous, Diagnostic, Input, Limits};

// external crates
use syn::spanned::Spanned;
use syn::visit::Visit;

const NAME: &str = "doclen";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let mut visitor = DocVisitor { docs: Vec::new() };
    visitor.visit_file(input.ast);
    let lines: Vec<&str> = input.source.lines().collect();
    visitor
        .docs
        .chunk_by(is_continuation)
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
    start: usize,
    end: usize,
    is_inner: bool,
    text: String,
}

struct DocVisitor {
    docs: Vec<Doc>,
}

impl<'ast> Visit<'ast> for DocVisitor {
    fn visit_attribute(&mut self, node: &'ast syn::Attribute) {
        let Some(text) = doc_text(node) else {
            return;
        };
        let span = node.span();
        self.docs.push(Doc {
            start: span.start().line,
            end: span.end().line,
            is_inner: matches!(node.style, syn::AttrStyle::Inner(_)),
            text,
        });
    }

    fn visit_block(&mut self, _node: &'ast syn::Block) {}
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

fn is_continuation(above: &Doc, below: &Doc) -> bool {
    above.is_inner == below.is_inner && below.start <= above.end + 1
}

fn over_limit(group: &[Doc], limits: &Limits) -> Option<(usize, String)> {
    let limit = if group[0].is_inner {
        limits.doclen_module
    } else {
        limits.doclen
    };
    let count = prose_line_count(group);
    if limit == 0 || count <= limit {
        return None;
    }
    let message = format!("doc comment is {count} lines (limit {limit})");
    Some((group[0].start, message))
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
