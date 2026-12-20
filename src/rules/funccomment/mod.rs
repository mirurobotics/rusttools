// internal crates
use crate::rules::{
    comments::{
        comments, first_unmarked, is_continuation, is_suppressed, BodyVisitor, Comment, DocKind,
    },
    Diagnostic, Input,
};

const NAME: &str = "funccomment";
const MESSAGE: &str = "comment inside a function body; make the code clear instead";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let visitor = BodyVisitor::new(input.ast);
    let in_body: Vec<Comment> = comments(input.source)
        .into_iter()
        .filter(|comment| comment.doc == DocKind::Plain)
        .filter(|comment| visitor.is_in_body(comment))
        .collect();
    in_body
        .chunk_by(is_continuation)
        .filter(|group| !is_suppressed(group, NAME))
        .filter_map(first_unmarked)
        .filter(|comment| !is_safety_comment(comment.body()))
        .map(|comment| Diagnostic {
            file: input.path.to_path_buf(),
            line: comment.start.line,
            kind: NAME,
            message: MESSAGE.to_string(),
        })
        .collect()
}

fn is_safety_comment(text: &str) -> bool {
    let body = text.trim_start_matches(['/', '*', '!', ' ']);
    body.starts_with("SAFETY:")
}

#[cfg(test)]
mod tests;
