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

struct CommentLine<'a> {
    number: usize,
    text: &'a str,
    is_indented: bool,
}

fn is_own_line_plain(comment: &Comment) -> bool {
    comment.doc == DocKind::Plain && comment.is_own_line
}

fn find_code(group: &[Comment]) -> Option<usize> {
    group
        .split(|comment| comment.text.contains(ALLOW_MARKER))
        .map(|run| run.iter().map(comment_line).collect::<Vec<CommentLine>>())
        .find_map(|run| code_start(&run))
}

fn comment_line(comment: &Comment) -> CommentLine<'_> {
    let body = comment.body();
    match comment.shape {
        CommentShape::Line => CommentLine {
            number: comment.start.line,
            text: body.strip_prefix(' ').unwrap_or(body),
            is_indented: is_indented(body),
        },
        CommentShape::Block => CommentLine {
            number: comment.start.line,
            text: body,
            is_indented: true,
        },
    }
}

fn is_indented(text: &str) -> bool {
    text.starts_with('\t') || text.starts_with("  ")
}

fn code_start(run: &[CommentLine]) -> Option<usize> {
    let joined = run
        .iter()
        .map(|line| line.text)
        .collect::<Vec<&str>>()
        .join("\n");
    let line = if is_code(&joined) {
        run.iter().find(|line| !line.text.trim().is_empty())
    } else {
        run.iter()
            .find(|line| !line.is_indented && is_code(line.text))
    };
    line.map(|line| line.number)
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
