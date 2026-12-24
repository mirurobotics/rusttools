// standard crates
use std::path::Path;

// internal crates
use crate::rules::{is_allowed_on_line_or_previous, Diagnostic, Input};

// external crates
use syn::visit::Visit;

pub const NAME: &str = "retvals";
const WRAPPERS: &[&str] = &["Result", "Option"];
const HINT: &str = "return a named type for several values";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let mut visitor = FnVisitor {
        path: input.path,
        lines: input.source.lines().collect(),
        diagnostics: Vec::new(),
    };
    visitor.visit_file(input.ast);
    visitor.diagnostics
}

struct FnVisitor<'a> {
    path: &'a Path,
    lines: Vec<&'a str>,
    diagnostics: Vec<Diagnostic>,
}

impl<'ast> Visit<'ast> for FnVisitor<'_> {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.check_signature(&node.sig);
        syn::visit::visit_item_fn(self, node);
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        if node.trait_.is_none() {
            let signatures = node.items.iter().filter_map(|item| match item {
                syn::ImplItem::Fn(method) => Some(&method.sig),
                _ => None,
            });
            for signature in signatures {
                self.check_signature(signature);
            }
        }
        syn::visit::visit_item_impl(self, node);
    }

    fn visit_trait_item_fn(&mut self, node: &'ast syn::TraitItemFn) {
        self.check_signature(&node.sig);
        syn::visit::visit_trait_item_fn(self, node);
    }
}

impl FnVisitor<'_> {
    fn check_signature(&mut self, signature: &syn::Signature) {
        let syn::ReturnType::Type(_, output) = &signature.output else {
            return;
        };
        let line = signature.fn_token.span.start().line;
        if !has_tuple(output) || is_allowed_on_line_or_previous(&self.lines, line, NAME) {
            return;
        }
        self.diagnostics.push(Diagnostic {
            file: self.path.to_path_buf(),
            line,
            kind: NAME,
            message: format!("function `{}` returns a tuple; {HINT}", signature.ident),
        });
    }
}

fn has_tuple(output: &syn::Type) -> bool {
    match output {
        syn::Type::Tuple(tuple) => !tuple.elems.is_empty(),
        syn::Type::Path(node) => node.path.segments.last().is_some_and(is_wrapped_tuple),
        _ => false,
    }
}

fn is_wrapped_tuple(segment: &syn::PathSegment) -> bool {
    let syn::PathArguments::AngleBracketed(generics) = &segment.arguments else {
        return false;
    };
    let has_tuple_argument = generics.args.iter().any(|argument| match argument {
        syn::GenericArgument::Type(inner) => has_tuple(inner),
        _ => false,
    });
    has_tuple_argument && WRAPPERS.iter().any(|wrapper| segment.ident == wrapper)
}

#[cfg(test)]
mod tests;
