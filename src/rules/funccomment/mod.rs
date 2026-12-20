// internal crates
use crate::rules::{
    comments::{comments, Comment, CommentStyle},
    has_allow_marker, Diagnostic, Input, ALLOW_MARKER,
};

// external crates
use proc_macro2::LineColumn;
use syn::visit::Visit;

const NAME: &str = "funccomment";
const MESSAGE: &str = "comment inside a function body; make the code clear instead";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let mut visitor = BodyVisitor { bodies: Vec::new() };
    visitor.visit_file(input.ast);
    let in_body: Vec<Comment> = comments(input.source)
        .into_iter()
        .filter(|comment| matches!(comment.style, CommentStyle::Line | CommentStyle::Block))
        .filter(|comment| visitor.is_in_body(comment))
        .collect();
    in_body
        .chunk_by(is_continuation)
        .filter(|group| !is_suppressed(group))
        .filter_map(first_unmarked)
        .filter(|comment| !is_safety_comment(&comment.text))
        .map(|comment| Diagnostic {
            file: input.path.to_path_buf(),
            line: comment.start.line,
            kind: NAME,
            message: MESSAGE.to_string(),
        })
        .collect()
}

struct BodyVisitor {
    bodies: Vec<(LineColumn, LineColumn)>,
}

impl<'ast> Visit<'ast> for BodyVisitor {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.add_body(&node.block);
        syn::visit::visit_item_fn(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.add_body(&node.block);
        syn::visit::visit_impl_item_fn(self, node);
    }

    fn visit_trait_item_fn(&mut self, node: &'ast syn::TraitItemFn) {
        if let Some(block) = &node.default {
            self.add_body(block);
        }
        syn::visit::visit_trait_item_fn(self, node);
    }
}

impl BodyVisitor {
    fn add_body(&mut self, block: &syn::Block) {
        let braces = &block.brace_token.span;
        self.bodies
            .push((braces.open().start(), braces.close().start()));
    }

    fn is_in_body(&self, comment: &Comment) -> bool {
        let start = comment.start;
        self.bodies
            .iter()
            .any(|(open, close)| *open < start && start < *close)
    }
}

fn is_continuation(above: &Comment, below: &Comment) -> bool {
    let above_end = above.start.line + above.text.matches('\n').count();
    above_end + 1 == below.start.line && above.is_own_line && below.is_own_line
}

fn is_suppressed(group: &[Comment]) -> bool {
    group
        .iter()
        .any(|comment| has_allow_marker(&comment.text, NAME))
}

fn first_unmarked(group: &[Comment]) -> Option<&Comment> {
    group
        .iter()
        .find(|comment| !comment.text.contains(ALLOW_MARKER))
}

fn is_safety_comment(text: &str) -> bool {
    let body = text.trim_start_matches(['/', '*', '!', ' ']);
    body.starts_with("SAFETY:")
}

#[cfg(test)]
mod tests;
