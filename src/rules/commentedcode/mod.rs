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

struct Line<'a> {
    number: usize,
    text: &'a str,
    is_indented: bool,
}

fn is_own_line_plain(comment: &Comment) -> bool {
    comment.doc == DocKind::Plain && comment.is_own_line
}

fn find_code(group: &[Comment]) -> Option<usize> {
    group
        .split(is_marker)
        .map(|run| run.iter().flat_map(comment_lines).collect::<Vec<Line>>())
        .find_map(|run| code_line(&run))
}

fn is_marker(comment: &Comment) -> bool {
    comment.text.contains(ALLOW_MARKER)
}

fn comment_lines(comment: &Comment) -> Vec<Line<'_>> {
    let body = comment.body();
    match comment.shape {
        CommentShape::Line => vec![Line {
            number: comment.start.line,
            text: body.strip_prefix(' ').unwrap_or(body),
            is_indented: is_indented(body),
        }],
        CommentShape::Block => block_lines(comment),
    }
}

fn block_lines(comment: &Comment) -> Vec<Line<'_>> {
    let texts: Vec<&str> = comment.body().split('\n').collect();
    let indent = common_indent(&texts[1..]);
    let prefix = &indent[..indent.len().min(comment.start.column)];
    texts
        .into_iter()
        .enumerate()
        .map(|(index, raw)| {
            let text = raw.strip_prefix(prefix).unwrap_or(raw);
            Line {
                number: comment.start.line + index,
                text,
                is_indented: is_indented(text),
            }
        })
        .collect()
}

fn common_indent<'a>(texts: &[&'a str]) -> &'a str {
    texts
        .iter()
        .copied()
        .filter(|text| !text.trim().is_empty())
        .map(|text| &text[..text.len() - text.trim_start_matches([' ', '\t']).len()])
        .reduce(|common, indent| {
            let shared = common
                .bytes()
                .zip(indent.bytes())
                .take_while(|(left, right)| left == right)
                .count();
            &common[..shared]
        })
        .unwrap_or("")
}

fn is_indented(text: &str) -> bool {
    text.starts_with('\t') || text.starts_with("  ")
}

fn code_line(run: &[Line]) -> Option<usize> {
    let joined = run
        .iter()
        .map(|line| line.text)
        .collect::<Vec<&str>>()
        .join("\n");
    let line = if is_code(&joined) {
        run.iter().find(|line| !line.text.trim().is_empty())
    } else {
        run.iter().find(|line| !line.is_indented && is_code(line.text))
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
        syn::Stmt::Local(_) | syn::Stmt::Item(_) | syn::Stmt::Macro(_) => true,
        syn::Stmt::Expr(expr, Some(_)) => is_action(expr) || is_block_statement(expr),
        syn::Stmt::Expr(expr, None) => is_block_statement(expr),
    }
}

fn is_action(expr: &syn::Expr) -> bool {
    if let syn::Expr::Binary(binary) = expr {
        return is_compound_assign(&binary.op);
    }
    matches!(
        expr,
        syn::Expr::Assign(_)
            | syn::Expr::Await(_)
            | syn::Expr::Break(_)
            | syn::Expr::Call(_)
            | syn::Expr::Continue(_)
            | syn::Expr::Macro(_)
            | syn::Expr::MethodCall(_)
            | syn::Expr::Return(_)
            | syn::Expr::Try(_)
    )
}

fn is_compound_assign(op: &syn::BinOp) -> bool {
    matches!(
        op,
        syn::BinOp::AddAssign(_)
            | syn::BinOp::SubAssign(_)
            | syn::BinOp::MulAssign(_)
            | syn::BinOp::DivAssign(_)
            | syn::BinOp::RemAssign(_)
            | syn::BinOp::BitXorAssign(_)
            | syn::BinOp::BitAndAssign(_)
            | syn::BinOp::BitOrAssign(_)
            | syn::BinOp::ShlAssign(_)
            | syn::BinOp::ShrAssign(_)
    )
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
