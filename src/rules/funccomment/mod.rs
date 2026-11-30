mod comments;

// internal crates
use crate::rules::funccomment::comments::{comments, Comment};
use crate::rules::{is_allowed_on_line_or_previous, Diagnostic, Input, ALLOW_MARKER};

// external crates
use proc_macro2::LineColumn;
use syn::visit::Visit;

const NAME: &str = "funccomment";
const MESSAGE: &str = "comment inside a function body; make the code clear instead";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let mut visitor = BodyVisitor { bodies: Vec::new() };
    visitor.visit_file(input.ast);
    let lines: Vec<&str> = input.source.lines().collect();
    comments(input.source)
        .into_iter()
        .filter(|comment| visitor.is_in_body(comment) && !is_directive(&comment.text))
        .map(|comment| comment.start.line)
        .filter(|line| !is_allowed_on_line_or_previous(&lines, *line, NAME))
        .map(|line| Diagnostic {
            file: input.path.to_path_buf(),
            line,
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
        self.bodies.push((braces.open().start(), braces.close().start()));
    }

    fn is_in_body(&self, comment: &Comment) -> bool {
        let start = comment.start;
        self.bodies
            .iter()
            .any(|(open, close)| *open < start && start < *close)
    }
}

fn is_directive(text: &str) -> bool {
    let body = text.trim_start_matches(['/', '*', '!', ' ']);
    text.contains(ALLOW_MARKER) || body.starts_with("SAFETY:")
}

#[cfg(test)]
mod tests;
