// internal crates
use crate::rules::{
    comments::{
        comments, first_unmarked, is_continuation, is_suppressed, BodyVisitor, Comment, DocKind,
    },
    Diagnostic, Input,
};

// external crates
use proc_macro2::{LineColumn, TokenStream, TokenTree};

const NAME: &str = "straycomment";
const MESSAGE: &str =
    "comment is not attached to code; remove it or move it directly above the code it describes";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let bodies = BodyVisitor::new(input.ast);
    let tokens = tokens(input.source);
    let outside: Vec<Comment> = comments(input.source)
        .into_iter()
        .filter(|comment| comment.doc == DocKind::Plain && comment.is_own_line)
        .filter(|comment| !bodies.is_in_body(comment))
        .collect();
    outside
        .chunk_by(is_continuation)
        .filter(|group| is_stray(group, &tokens))
        .filter(|group| !is_suppressed(group, NAME))
        .filter_map(first_unmarked)
        .map(|comment| Diagnostic {
            file: input.path.to_path_buf(),
            line: comment.start.line,
            kind: NAME,
            message: MESSAGE.to_string(),
        })
        .collect()
}

struct Token {
    start: LineColumn,
    is_closer: bool,
}

fn tokens(source: &str) -> Vec<Token> {
    let stream = source.parse::<TokenStream>().unwrap_or_default();
    let mut tokens = Vec::new();
    collect_tokens(stream, &mut tokens);
    tokens
}

fn collect_tokens(stream: TokenStream, tokens: &mut Vec<Token>) {
    for tree in stream {
        match tree {
            TokenTree::Group(group) => {
                tokens.push(Token {
                    start: group.span_open().start(),
                    is_closer: false,
                });
                collect_tokens(group.stream(), tokens);
                tokens.push(Token {
                    start: group.span_close().start(),
                    is_closer: true,
                });
            }
            leaf => tokens.push(Token {
                start: leaf.span().start(),
                is_closer: false,
            }),
        }
    }
}

fn is_stray(group: &[Comment], tokens: &[Token]) -> bool {
    let first_line = group[0].start.line;
    let last_line = group[group.len() - 1].end_line();
    let is_header = tokens.iter().all(|token| token.start.line > first_line);
    let below = tokens
        .iter()
        .filter(|token| token.start.line > last_line)
        .min_by_key(|token| token.start);
    let is_above_code =
        below.is_some_and(|token| !token.is_closer && token.start.line == last_line + 1);
    !is_header && !is_above_code
}

#[cfg(test)]
mod tests;
