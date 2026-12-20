// external crates
use proc_macro2::{LineColumn, TokenStream, TokenTree};

pub struct Comment {
    pub start: LineColumn,
    pub style: CommentStyle,
    pub text: String,
    pub is_own_line: bool,
}

#[derive(PartialEq)]
pub enum CommentStyle {
    Line,
    Block,
    OuterLineDoc,
    InnerLineDoc,
    OuterBlockDoc,
    InnerBlockDoc,
}

pub fn comments(source: &str) -> Vec<Comment> {
    let chars = code_chars(source);
    let mut comments = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        let end = comment_end(&chars, index);
        if end > index {
            let text: String = chars[index..end].iter().map(|pair| pair.1).collect();
            comments.push(Comment {
                start: chars[index].0,
                style: comment_style(&text),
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
    for (start, end) in literal_spans(source) {
        let first = chars.partition_point(|pair| pair.0 < start);
        let is_doc_comment = chars.get(first).is_some_and(|pair| pair.1 == '/');
        if is_doc_comment {
            continue;
        }
        for pair in chars[first..].iter_mut().take_while(|pair| pair.0 < end) {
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

fn literal_spans(source: &str) -> Vec<(LineColumn, LineColumn)> {
    let tokens = source.parse::<TokenStream>().unwrap_or_default();
    let mut spans = Vec::new();
    collect_literal_spans(tokens, &mut spans);
    spans
}

fn collect_literal_spans(tokens: TokenStream, spans: &mut Vec<(LineColumn, LineColumn)>) {
    for token in tokens {
        match token {
            TokenTree::Literal(literal) => {
                let span = literal.span();
                spans.push((span.start(), span.end()));
            }
            TokenTree::Group(group) => collect_literal_spans(group.stream(), spans),
            _ => {}
        }
    }
}

fn comment_end(chars: &[(LineColumn, char)], start: usize) -> usize {
    match pair_at(chars, start) {
        ('/', '/') => line_end(chars, start),
        ('/', '*') => block_end(chars, start),
        _ => start,
    }
}

fn line_end(chars: &[(LineColumn, char)], start: usize) -> usize {
    let is_in_line = |pair: &&(LineColumn, char)| pair.1 != '\n';
    start + chars[start..].iter().take_while(is_in_line).count()
}

fn block_end(chars: &[(LineColumn, char)], start: usize) -> usize {
    let mut depth = 0;
    let mut index = start;
    while index < chars.len() {
        index += match pair_at(chars, index) {
            ('/', '*') => {
                depth += 1;
                2
            }
            ('*', '/') => {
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

fn pair_at(chars: &[(LineColumn, char)], index: usize) -> (char, char) {
    let symbol_at = |offset: usize| chars.get(index + offset).map_or(' ', |pair| pair.1);
    (symbol_at(0), symbol_at(1))
}

fn comment_style(text: &str) -> CommentStyle {
    let symbol_at = |index: usize| text.chars().nth(index);
    match (symbol_at(1), symbol_at(2), symbol_at(3)) {
        (Some('/'), Some('!'), _) => CommentStyle::InnerLineDoc,
        (Some('/'), Some('/'), Some('/')) => CommentStyle::Line,
        (Some('/'), Some('/'), _) => CommentStyle::OuterLineDoc,
        (Some('/'), _, _) => CommentStyle::Line,
        (_, Some('!'), _) => CommentStyle::InnerBlockDoc,
        (_, Some('*'), Some('*' | '/')) => CommentStyle::Block,
        (_, Some('*'), _) => CommentStyle::OuterBlockDoc,
        _ => CommentStyle::Block,
    }
}

fn is_own_line(chars: &[(LineColumn, char)], start: usize, end: usize) -> bool {
    let before = chars[..start]
        .iter()
        .rev()
        .take_while(|pair| pair.1 != '\n');
    let after = chars[end..].iter().take_while(|pair| pair.1 != '\n');
    before.chain(after).all(|pair| pair.1.is_whitespace())
}

#[cfg(test)]
mod tests;
