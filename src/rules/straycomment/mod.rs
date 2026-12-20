// internal crates
use crate::rules::{
    comments::{
        comments, first_unmarked, is_continuation, is_suppressed, tokens, Comment, DocKind,
        FnBodies, Token, TokenKind,
    },
    Diagnostic, Input,
};

const NAME: &str = "straycomment";
const MESSAGE: &str =
    "comment is not attached to code; remove it or move it directly above the code it describes";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let bodies = FnBodies::new(input.ast);
    let tokens = code_tokens(input);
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

fn code_tokens(input: &Input) -> Vec<Token> {
    let mut tokens = tokens(input.source);
    if input.ast.shebang.is_some() {
        tokens.retain(|token| token.start.line > 1);
    }
    tokens
}

fn is_stray(group: &[Comment], tokens: &[Token]) -> bool {
    let first_line = group[0].start.line;
    let last_line = group[group.len() - 1].end_line();
    let is_header = tokens
        .first()
        .is_none_or(|token| token.start.line > first_line);
    let below = tokens.partition_point(|token| token.start.line <= last_line);
    let is_above_code = tokens
        .get(below)
        .is_some_and(|token| is_code_at(token, last_line + 1));
    !is_header && !is_above_code
}

fn is_code_at(token: &Token, line: usize) -> bool {
    token.kind != TokenKind::Closer && token.start.line == line
}

#[cfg(test)]
mod tests;
