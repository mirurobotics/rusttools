// standard crates
use std::path::Path;

// internal crates
use crate::rules::{is_allowed_on_line_or_previous, macro_args, Diagnostic, Input};

// external crates
use proc_macro2::TokenStream;
use syn::visit::Visit;

pub const NAME: &str = "errfmt";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let mut visitor = MessageVisitor {
        path: input.path,
        lines: input.source.lines().collect(),
        diagnostics: Vec::new(),
    };
    visitor.visit_file(input.ast);
    visitor.diagnostics
}

struct MessageVisitor<'a> {
    path: &'a Path,
    lines: Vec<&'a str>,
    diagnostics: Vec<Diagnostic>,
}

impl<'ast> Visit<'ast> for MessageVisitor<'_> {
    fn visit_attribute(&mut self, node: &'ast syn::Attribute) {
        if let Some(literal) = error_attribute_message(node) {
            self.check_literal(&literal);
        }
    }

    fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
        if let Some(literal) = err_message(node) {
            self.check_literal(&literal);
        }
        syn::visit::visit_expr_call(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        if let Some(literal) = map_err_message(node) {
            self.check_literal(&literal);
        }
        syn::visit::visit_expr_method_call(self, node);
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        if let Some(args) = macro_args(node) {
            self.visit_expr(&args);
        }
    }
}

impl MessageVisitor<'_> {
    fn check_literal(&mut self, literal: &syn::LitStr) {
        let text = literal.value();
        let line = literal.span().start().line;
        if is_allowed_on_line_or_previous(&self.lines, line, NAME) {
            return;
        }
        if is_capitalized(&text) {
            self.report(line, &text, "is capitalized; start it lowercase");
        }
        if has_trailing_punctuation(&text) {
            self.report(line, &text, "ends with punctuation; remove it");
        }
    }

    fn report(&mut self, line: usize, text: &str, problem: &str) {
        self.diagnostics.push(Diagnostic {
            file: self.path.to_path_buf(),
            line,
            kind: NAME,
            message: format!("error string `{}` {problem}", escape_controls(text)),
        });
    }
}

fn error_attribute_message(node: &syn::Attribute) -> Option<syn::LitStr> {
    let syn::Meta::List(list) = &node.meta else {
        return None;
    };
    if !list.path.is_ident("error") {
        return None;
    }
    first_literal(&list.tokens)
}

fn err_message(node: &syn::ExprCall) -> Option<syn::LitStr> {
    let syn::Expr::Path(callee) = node.func.as_ref() else {
        return None;
    };
    if !callee.path.is_ident("Err") {
        return None;
    }
    node.args.first().and_then(message_literal)
}

fn map_err_message(node: &syn::ExprMethodCall) -> Option<syn::LitStr> {
    if node.method != "map_err" {
        return None;
    }
    let Some(syn::Expr::Closure(closure)) = node.args.first() else {
        return None;
    };
    message_literal(&closure.body)
}

fn message_literal(expr: &syn::Expr) -> Option<syn::LitStr> {
    match expr {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(literal),
            ..
        }) => Some(literal.clone()),
        syn::Expr::Macro(node) if node.mac.path.is_ident("format") => {
            first_literal(&node.mac.tokens)
        }
        syn::Expr::MethodCall(call) => message_literal(&call.receiver),
        _ => None,
    }
}

fn first_literal(tokens: &TokenStream) -> Option<syn::LitStr> {
    let first = tokens.clone().into_iter().next()?;
    syn::parse2(first.into()).ok()
}

fn is_capitalized(text: &str) -> bool {
    text.starts_with(char::is_uppercase) && !starts_with_acronym(text)
}

fn starts_with_acronym(text: &str) -> bool {
    let is_acronym_char = |symbol: char| symbol.is_uppercase() || symbol.is_ascii_digit();
    first_word(text).chars().skip(1).any(is_acronym_char)
}

fn first_word(text: &str) -> &str {
    let is_separator = |symbol: char| !symbol.is_alphanumeric();
    text.split(is_separator).next().unwrap_or(text)
}

fn escape_controls(text: &str) -> String {
    let mut escaped = String::new();
    for symbol in text.chars() {
        if symbol.is_control() {
            escaped.extend(symbol.escape_default());
        } else {
            escaped.push(symbol);
        }
    }
    escaped
}

fn has_trailing_punctuation(text: &str) -> bool {
    text.trim_end().ends_with(['.', '!'])
}

#[cfg(test)]
mod tests;
