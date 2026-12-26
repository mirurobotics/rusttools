// internal crates
use crate::rules::{
    comments::{comments, is_continuation, is_suppressed, Comment, CommentShape},
    Diagnostic, Input,
};

// external crates
use proc_macro2::TokenStream;

pub const NAME: &str = "commentedcode";
const MESSAGE: &str = "commented-out code; delete it instead";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let plain_comments: Vec<Comment> = comments(input.source)
        .into_iter()
        .filter(Comment::is_own_line_plain)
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

fn find_code(group: &[Comment]) -> Option<usize> {
    group.split(Comment::is_allow_marker).find_map(code_start)
}

fn code_start(run: &[Comment]) -> Option<usize> {
    let first = if parse(run) == Parsed::Code {
        run.iter()
            .find(|comment| !code_text(comment).trim().is_empty())
    } else {
        run.iter()
            .enumerate()
            .filter(|(_, comment)| can_start_code(comment))
            .find(|(index, _)| run.get(*index..).is_some_and(starts_code))
            .map(|(_, comment)| comment)
    };
    first.map(|comment| comment.start.line)
}

fn starts_code(run: &[Comment]) -> bool {
    (1..)
        .zip(run)
        .filter(|(end, comment)| *end == 1 || *end == run.len() || ends_statement(comment))
        .filter_map(|(end, _)| run.get(..end))
        .map(parse)
        .find(|parsed| *parsed != Parsed::NotCode)
        .is_some_and(|parsed| parsed == Parsed::Code)
}

fn can_start_code(comment: &Comment) -> bool {
    let text = code_text(comment);
    let is_indented = text.starts_with([' ', '\t']);
    let is_blank = text.trim().is_empty();
    matches!(comment.shape, CommentShape::Line) && !is_indented && !is_blank
}

fn ends_statement(comment: &Comment) -> bool {
    let text = code_text(comment);
    let line_comments = text.match_indices("//");
    let block_comments = text.match_indices("/*");
    line_comments
        .chain(block_comments)
        .map(|(index, _)| index)
        .chain([text.len()])
        .filter_map(|end| text.get(..end))
        .any(|code| code.trim_end().ends_with([';', '}']))
}

#[derive(PartialEq)]
enum Parsed {
    Code,
    NotCode,
    FailsBeforeLastLine,
}

fn parse(run: &[Comment]) -> Parsed {
    let text = format!("{{\n{}\n}}", joined(run));
    let Ok(tokens) = text.parse::<TokenStream>() else {
        return Parsed::NotCode;
    };
    let last_code_line = text.lines().count() - 1;
    match syn::parse2::<syn::Block>(tokens) {
        Ok(block) if is_code_block(&block.stmts) => Parsed::Code,
        Err(err) if err.span().start().line < last_code_line => Parsed::FailsBeforeLastLine,
        _ => Parsed::NotCode,
    }
}

fn joined(run: &[Comment]) -> String {
    run.iter().map(code_text).collect::<Vec<_>>().join("\n")
}

fn code_text(comment: &Comment) -> &str {
    let body = comment.body();
    match comment.shape {
        CommentShape::Line => body.strip_prefix(' ').unwrap_or(body),
        CommentShape::Block => body,
    }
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
