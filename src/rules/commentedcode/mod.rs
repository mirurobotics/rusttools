// internal crates
use crate::rules::{
    comments::{comments, is_continuation, is_suppressed, Comment, CommentShape, DocKind},
    Diagnostic, Input, ALLOW_MARKER,
};

const NAME: &str = "commentedcode";
const MESSAGE: &str = "commented-out code; delete it instead";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let plain_comments: Vec<Comment> = comments(input.source)
        .into_iter()
        .filter(is_own_line_plain)
        .collect();
    plain_comments
        .chunk_by(is_continuation)
        .filter(|group| !is_suppressed(group, NAME))
        .filter_map(find_code)
        .map(|line| Diagnostic {
            file: input.path.to_path_buf(),
            line,
            kind: NAME,
            message: MESSAGE.to_string(),
        })
        .collect()
}

fn is_own_line_plain(comment: &Comment) -> bool {
    comment.doc == DocKind::Plain && comment.is_own_line
}

fn find_code(group: &[Comment]) -> Option<usize> {
    group
        .split(|comment| comment.text.contains(ALLOW_MARKER))
        .find_map(code_start)
}

fn code_start(run: &[Comment]) -> Option<usize> {
    let joined = run.iter().map(code_text).collect::<Vec<_>>().join("\n");
    let start = if is_code(&joined) {
        run.iter()
            .find(|comment| !code_text(comment).trim().is_empty())
    } else {
        run.iter()
            .find(|comment| is_judged_alone(comment) && is_code(code_text(comment)))
    };
    start.map(|comment| comment.start.line)
}

fn code_text(comment: &Comment) -> &str {
    let body = comment.body();
    match comment.shape {
        CommentShape::Line => body.strip_prefix(' ').unwrap_or(body),
        CommentShape::Block => body,
    }
}

fn is_judged_alone(comment: &Comment) -> bool {
    let body = comment.body();
    let is_indented = body.starts_with('\t') || body.starts_with("  ");
    matches!(comment.shape, CommentShape::Line) && !is_indented
}

fn is_code(text: &str) -> bool {
    syn::parse_str::<syn::Block>(&format!("{{\n{text}\n}}"))
        .is_ok_and(|block| is_code_block(&block.stmts))
}

fn is_code_block(stmts: &[syn::Stmt]) -> bool {
    let Some((last, earlier)) = stmts.split_last() else {
        return false;
    };
    let is_tail = !earlier.is_empty() && matches!(last, syn::Stmt::Expr(_, None));
    earlier.iter().all(is_code_stmt) && (is_tail || is_code_stmt(last))
}

fn is_code_stmt(stmt: &syn::Stmt) -> bool {
    match stmt {
        syn::Stmt::Local(_)
        | syn::Stmt::Item(_)
        | syn::Stmt::Macro(_)
        | syn::Stmt::Expr(_, Some(_)) => true,
        syn::Stmt::Expr(expr, None) => is_block_statement(expr),
    }
}

fn is_block_statement(expr: &syn::Expr) -> bool {
    if let syn::Expr::Block(block) = expr {
        return is_code_block(&block.block.stmts);
    }
    matches!(
        expr,
        syn::Expr::ForLoop(_)
            | syn::Expr::If(_)
            | syn::Expr::Loop(_)
            | syn::Expr::Match(_)
            | syn::Expr::Unsafe(_)
            | syn::Expr::While(_)
    )
}

#[cfg(test)]
mod tests;
