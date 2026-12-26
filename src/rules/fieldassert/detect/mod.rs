// standard crates
use std::collections::HashMap;

// internal crates
use crate::rules::{
    fieldassert::extract::root_receiver, has_allow_marker, is_test_fn, Diagnostic, Input,
};

// external crates
use proc_macro2::{TokenStream, TokenTree};

pub const NAME: &str = "field-by-field-assert";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    collect_from_items(&input.ast.items, input, &mut diagnostics);
    diagnostics
}

fn collect_from_items(items: &[syn::Item], input: &Input, diagnostics: &mut Vec<Diagnostic>) {
    for item in items {
        match item {
            syn::Item::Fn(item_fn) if is_test_fn(item_fn) => {
                check_test_fn(item_fn, input, diagnostics);
            }
            syn::Item::Mod(item_mod) => {
                let Some((_, items)) = &item_mod.content else {
                    continue;
                };
                collect_from_items(items, input, diagnostics);
            }
            _ => {}
        }
    }
}

fn check_test_fn(item_fn: &syn::ItemFn, input: &Input, diagnostics: &mut Vec<Diagnostic>) {
    let open_span = item_fn.block.brace_token.span.open();
    let close_span = item_fn.block.brace_token.span.close();
    let start_line = open_span.start().line;
    let end_line = close_span.end().line;

    let fn_start = start_line.saturating_sub(1);
    let mut fn_lines = input.source.lines().take(end_line).skip(fn_start);
    if fn_lines.any(|line| has_allow_marker(line, NAME)) {
        return;
    }

    let mut records: Vec<(String, usize)> = Vec::new();

    collect_assert_eqs_from_stmts(&item_fn.block.stmts, &mut records);

    let mut groups: HashMap<String, Vec<usize>> = HashMap::new();
    for (receiver, line) in records {
        groups.entry(receiver).or_default().push(line);
    }

    for (receiver, line_numbers) in groups {
        if line_numbers.len() >= input.limits.field_assert {
            let first_line = line_numbers.iter().min();
            diagnostics.extend(first_line.map(|line| Diagnostic {
                file: input.path.to_path_buf(),
                line: *line,
                kind: NAME,
                message: format!(
                    "{} assert_eq! calls on fields of `{receiver}` \u{2014} \
                     consider constructing an expected struct",
                    line_numbers.len()
                ),
            }));
        }
    }
}

fn collect_assert_eqs_from_stmts(stmts: &[syn::Stmt], records: &mut Vec<(String, usize)>) {
    for stmt in stmts {
        collect_assert_eqs_from_stmt(stmt, records);
    }
}

fn collect_assert_eqs_from_stmt(stmt: &syn::Stmt, records: &mut Vec<(String, usize)>) {
    match stmt {
        syn::Stmt::Expr(expr, _) => collect_assert_eqs_from_expr(expr, records),
        syn::Stmt::Local(local) => {
            if let Some(init) = &local.init {
                collect_assert_eqs_from_expr(&init.expr, records);
            }
        }
        syn::Stmt::Item(_) => {}
        syn::Stmt::Macro(stmt_macro) => {
            check_macro(&stmt_macro.mac, records);
        }
    }
}

fn collect_assert_eqs_from_expr(expr: &syn::Expr, records: &mut Vec<(String, usize)>) {
    if let Some(block) = inner_block(expr) {
        collect_assert_eqs_from_stmts(&block.stmts, records);
        return;
    }
    match expr {
        syn::Expr::If(expr_if) => {
            collect_assert_eqs_from_stmts(&expr_if.then_branch.stmts, records);
            if let Some((_, else_branch)) = &expr_if.else_branch {
                collect_assert_eqs_from_expr(else_branch, records);
            }
        }
        syn::Expr::Match(expr_match) => {
            for arm in &expr_match.arms {
                collect_assert_eqs_from_expr(&arm.body, records);
            }
        }
        syn::Expr::Macro(expr_macro) => {
            check_macro(&expr_macro.mac, records);
        }
        _ => {}
    }
}

fn inner_block(expr: &syn::Expr) -> Option<&syn::Block> {
    match expr {
        syn::Expr::Block(block) => Some(&block.block),
        syn::Expr::ForLoop(for_loop) => Some(&for_loop.body),
        syn::Expr::While(while_loop) => Some(&while_loop.body),
        syn::Expr::Loop(loop_expr) => Some(&loop_expr.body),
        syn::Expr::Unsafe(unsafe_expr) => Some(&unsafe_expr.block),
        _ => None,
    }
}

fn check_macro(mac: &syn::Macro, records: &mut Vec<(String, usize)>) {
    let is_assert_eq = mac
        .path
        .segments
        .last()
        .is_some_and(|segment| segment.ident == "assert_eq");

    if !is_assert_eq {
        return;
    }

    if let Some(first_arg) = parse_first_arg(&mac.tokens) {
        if let Some(receiver) = root_receiver(&first_arg) {
            let first_segment = mac.path.segments.first();
            let line = first_segment.map(|segment| segment.ident.span().start().line);
            records.extend(line.map(|line| (receiver, line)));
        }
    }
}

fn parse_first_arg(tokens: &TokenStream) -> Option<syn::Expr> {
    let mut first_arg_tokens = TokenStream::new();
    for token in tokens.clone() {
        match &token {
            TokenTree::Punct(punct) if punct.as_char() == ',' => {
                break;
            }
            _ => {
                first_arg_tokens.extend(std::iter::once(token));
            }
        }
    }

    syn::parse2::<syn::Expr>(first_arg_tokens).ok()
}

#[cfg(test)]
mod tests;
