// internal crates
use crate::rules::{has_allow_marker, ALLOW_MARKER};

// external crates
use proc_macro2::{LineColumn, Span, TokenStream, TokenTree};
use syn::visit::Visit;

pub struct Comment {
    pub start: LineColumn,
    pub shape: CommentShape,
    pub doc: DocKind,
    pub text: String,
    pub is_own_line: bool,
}

pub enum CommentShape {
    Line,
    Block,
}

#[derive(PartialEq)]
pub enum DocKind {
    Plain,
    Outer,
    Inner,
}

pub struct Token {
    pub start: LineColumn,
    pub end: LineColumn,
    pub kind: TokenKind,
}

#[derive(PartialEq)]
pub enum TokenKind {
    Literal,
    Closer,
    Other,
}

pub fn comments(source: &str) -> Vec<Comment> {
    let chars = code_chars(source);
    let mut comments = Vec::new();
    let mut index = 0;
    while let Some((start, _)) = chars.get(index) {
        let end = comment_end(&chars, index);
        if end > index {
            let text: String = chars
                .iter()
                .take(end)
                .skip(index)
                .map(|pair| pair.1)
                .collect();
            comments.push(Comment {
                start: *start,
                shape: comment_shape(&text),
                doc: doc_kind(&text),
                text,
                is_own_line: is_own_line(&chars, index, end),
            });
        }
        index = end.max(index + 1);
    }
    comments
}

fn code_chars(source: &str) -> Vec<(LineColumn, char)> {
    let mut chars = source_chars(source);
    let literals = tokens(source)
        .into_iter()
        .filter(|token| token.kind == TokenKind::Literal);
    for Token { start, end, .. } in literals {
        let first = chars.partition_point(|pair| pair.0 < start);
        let is_doc_comment = chars.get(first).is_some_and(|pair| pair.1 == '/');
        if is_doc_comment {
            continue;
        }
        let literal = chars.iter_mut().skip(first);
        for pair in literal.take_while(|pair| pair.0 < end) {
            pair.1 = '_';
        }
    }
    chars
}

fn source_chars(source: &str) -> Vec<(LineColumn, char)> {
    let mut chars = Vec::new();
    for (line_index, line) in source.split('\n').enumerate() {
        for (column, symbol) in line.chars().chain(['\n']).enumerate() {
            let position = LineColumn {
                line: line_index + 1,
                column,
            };
            chars.push((position, symbol));
        }
    }
    chars
}

pub fn tokens(source: &str) -> Vec<Token> {
    let stream = source.parse::<TokenStream>().unwrap_or_default();
    let mut tokens = Vec::new();
    collect_tokens(stream, &mut tokens);
    tokens
}

fn collect_tokens(stream: TokenStream, tokens: &mut Vec<Token>) {
    for tree in stream {
        match tree {
            TokenTree::Group(group) => {
                tokens.push(Token::new(group.span_open(), TokenKind::Other));
                collect_tokens(group.stream(), tokens);
                tokens.push(Token::new(group.span_close(), TokenKind::Closer));
            }
            TokenTree::Literal(literal) => {
                tokens.push(Token::new(literal.span(), TokenKind::Literal));
            }
            leaf => tokens.push(Token::new(leaf.span(), TokenKind::Other)),
        }
    }
}

fn comment_end(chars: &[(LineColumn, char)], start: usize) -> usize {
    match pair_at(chars, start) {
        ['/', '/'] => line_end(chars, start),
        ['/', '*'] => block_end(chars, start),
        _ => start,
    }
}

fn line_end(chars: &[(LineColumn, char)], start: usize) -> usize {
    let is_in_line = |pair: &&(LineColumn, char)| pair.1 != '\n';
    start + chars.iter().skip(start).take_while(is_in_line).count()
}

fn block_end(chars: &[(LineColumn, char)], start: usize) -> usize {
    let mut depth = 0;
    let mut index = start;
    while index < chars.len() {
        index += match pair_at(chars, index) {
            ['/', '*'] => {
                depth += 1;
                2
            }
            ['*', '/'] => {
                depth -= 1;
                2
            }
            _ => 1,
        };
        if depth == 0 {
            return index;
        }
    }
    chars.len()
}

fn pair_at(chars: &[(LineColumn, char)], index: usize) -> [char; 2] {
    let symbol_at = |offset: usize| chars.get(index + offset).map_or(' ', |pair| pair.1);
    [symbol_at(0), symbol_at(1)]
}

fn comment_shape(text: &str) -> CommentShape {
    if text.starts_with("//") {
        return CommentShape::Line;
    }
    CommentShape::Block
}

fn doc_kind(text: &str) -> DocKind {
    let symbol_at = |index: usize| text.chars().nth(index);
    match (symbol_at(1), symbol_at(2), symbol_at(3)) {
        (_, Some('!'), _) => DocKind::Inner,
        (Some('/'), Some('/'), Some('/')) => DocKind::Plain,
        (Some('/'), Some('/'), _) => DocKind::Outer,
        (Some('*'), Some('*'), Some('*' | '/')) => DocKind::Plain,
        (Some('*'), Some('*'), _) => DocKind::Outer,
        _ => DocKind::Plain,
    }
}

fn is_own_line(chars: &[(LineColumn, char)], start: usize, end: usize) -> bool {
    let before = chars
        .iter()
        .take(start)
        .rev()
        .take_while(|pair| pair.1 != '\n');
    let after = chars.iter().skip(end).take_while(|pair| pair.1 != '\n');
    before.chain(after).all(|pair| pair.1.is_whitespace())
}

pub fn is_continuation(above: &Comment, below: &Comment) -> bool {
    above.end_line() + 1 == below.start.line && above.is_own_line && below.is_own_line
}

pub fn is_suppressed(group: &[Comment], rule: &str) -> bool {
    group
        .iter()
        .any(|comment| has_allow_marker(&comment.text, rule))
}

pub fn first_unmarked(group: &[Comment]) -> Option<&Comment> {
    group.iter().find(|comment| !comment.is_allow_marker())
}

pub struct FnBodies {
    bodies: Vec<(LineColumn, LineColumn)>,
}

impl<'ast> Visit<'ast> for FnBodies {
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

impl FnBodies {
    pub fn new(file: &syn::File) -> Self {
        let mut visitor = Self { bodies: Vec::new() };
        visitor.visit_file(file);
        visitor
    }

    fn add_body(&mut self, block: &syn::Block) {
        let braces = &block.brace_token.span;
        self.bodies
            .push((braces.open().start(), braces.close().start()));
    }

    pub fn is_in_body(&self, comment: &Comment) -> bool {
        let start = comment.start;
        self.bodies
            .iter()
            .any(|(open, close)| *open < start && start < *close)
    }
}

impl Token {
    fn new(span: Span, kind: TokenKind) -> Self {
        Self {
            start: span.start(),
            end: span.end(),
            kind,
        }
    }
}

impl Comment {
    pub fn is_own_line_plain(&self) -> bool {
        self.doc == DocKind::Plain && self.is_own_line
    }

    pub fn end_line(&self) -> usize {
        self.start.line + self.text.matches('\n').count()
    }

    pub fn is_allow_marker(&self) -> bool {
        self.text.contains(ALLOW_MARKER)
    }

    pub fn body(&self) -> &str {
        let opener_len = match self.doc {
            DocKind::Plain => "//".len(),
            DocKind::Outer | DocKind::Inner => "//!".len(),
        };
        let body = self.text.get(opener_len..).unwrap_or_default();
        match self.shape {
            CommentShape::Line => body,
            CommentShape::Block => body.strip_suffix("*/").unwrap_or(body),
        }
    }
}

#[cfg(test)]
mod tests;
