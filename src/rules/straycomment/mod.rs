// internal crates
use crate::rules::{
    comments::{
        comments, first_unmarked, is_continuation, is_suppressed, tokens, Comment, FnBodies, Token,
        TokenKind,
    },
    Diagnostic, Input,
};

pub const NAME: &str = "straycomment";
const MESSAGE: &str =
    "comment is not attached to code; remove it or move it directly above the code it describes";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let bodies = FnBodies::new(input.ast);
    let tokens = code_tokens(input);
    let outside: Vec<Comment> = comments(input.source)
        .into_iter()
        .filter(Comment::is_own_line_plain)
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

fn code_tokens(input: &Input) -> Vec<Token> {
    let mut tokens = tokens(input.source);
    if input.ast.shebang.is_some() {
        tokens.retain(|token| token.start.line > 1);
    }
    tokens
}

fn is_stray(group: &[Comment], tokens: &[Token]) -> bool {
    let is_header = group.first().is_some_and(|first| is_header(first, tokens));
    let is_attached = group.last().is_some_and(|last| is_attached(last, tokens));
    !is_header && !is_attached
}

fn is_header(comment: &Comment, tokens: &[Token]) -> bool {
    tokens
        .first()
        .is_none_or(|token| token.start.line > comment.start.line)
}

fn is_attached(comment: &Comment, tokens: &[Token]) -> bool {
    let last_line = comment.end_line();
    let below = tokens.partition_point(|token| token.start.line <= last_line);
    tokens
        .get(below)
        .is_some_and(|token| is_code_at(token, last_line + 1))
}

fn is_code_at(token: &Token, line: usize) -> bool {
    token.kind != TokenKind::Closer && token.start.line == line
}

#[cfg(test)]
mod tests;
