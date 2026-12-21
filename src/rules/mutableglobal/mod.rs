// standard crates
use std::path::Path;

// internal crates
use crate::rules::{is_allowed_on_line_or_previous, Diagnostic, Input};

// external crates
use syn::visit::Visit;

pub const NAME: &str = "mutableglobal";
const HINT: &str = "use a const or a function instead";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let mut visitor = StaticVisitor {
        path: input.path,
        lines: input.source.lines().collect(),
        diagnostics: Vec::new(),
    };
    visitor.visit_file(input.ast);
    visitor.diagnostics
}

struct StaticVisitor<'a> {
    path: &'a Path,
    lines: Vec<&'a str>,
    diagnostics: Vec<Diagnostic>,
}

impl<'ast> Visit<'ast> for StaticVisitor<'_> {
    fn visit_item_static(&mut self, node: &'ast syn::ItemStatic) {
        self.check_static(&node.ident);
        syn::visit::visit_item_static(self, node);
    }
}

impl StaticVisitor<'_> {
    fn check_static(&mut self, ident: &syn::Ident) {
        let line = ident.span().start().line;
        if is_allowed_on_line_or_previous(&self.lines, line, NAME) {
            return;
        }
        self.diagnostics.push(Diagnostic {
            file: self.path.to_path_buf(),
            line,
            kind: NAME,
            message: format!("static `{ident}` is a global variable; {HINT}"),
        });
    }
}

#[cfg(test)]
mod tests;
