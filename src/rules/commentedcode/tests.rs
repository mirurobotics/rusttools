// standard crates
use std::path::{Path, PathBuf};

// internal crates
use crate::rules::{commentedcode::*, Limits};

#[test]
fn commented_let_reports_violation() {
    let violations: Vec<_> = check("fn f() {}\n// let x = 1;\n")
        .into_iter()
        .map(|diag| (diag.file, diag.line, diag.kind, diag.message))
        .collect();
    let expected = (
        PathBuf::from("src/lib.rs"),
        2,
        "commentedcode",
        String::from("commented-out code; delete it instead"),
    );
    assert_eq!(violations, vec![expected]);
}

#[test]
fn doc_comments_not_reported() {
    let source = "//! let x = 1;\n/// let y = 2;\nfn f() {}\n/** let z = 3; */\nfn g() {}\n";
    assert!(lines(source).is_empty());
}

#[test]
fn trailing_comment_not_reported() {
    assert!(lines("fn f() {\n    let x = 1; // let y = 2;\n}\n").is_empty());
}

#[test]
fn code_in_multiline_string_not_reported() {
    let source = "const TEXT: &str = \"first\n// let x = 1;\n\";\n";
    assert!(lines(source).is_empty());
}

#[test]
fn allow_marker_suppresses_group() {
    let source = "// let x = 1;\n// lint:allow(commentedcode)\n";
    assert!(lines(source).is_empty());
}

#[test]
fn blank_line_ends_comment_group() {
    let source = "// lint:allow(commentedcode)\n\n// let x = 1;\n";
    assert_eq!(lines(source), vec![3]);
}

#[test]
fn other_allow_marker_splits_run() {
    let source = "// lint:allow(filelen)\n//   run();\n";
    assert_eq!(lines(source), vec![2]);
}

#[test]
fn run_split_by_marker_reported_once() {
    let source = "// let x = 1;\n// lint:allow(filelen)\n// let y = 2;\n";
    assert_eq!(lines(source), vec![1]);
}

#[test]
fn code_run_reported_once_at_first_line() {
    let source = "// let x = 1;\n// x += 1;\n// let y = x;\n";
    assert_eq!(lines(source), vec![1]);
}

#[test]
fn code_run_reported_at_first_non_blank_line() {
    assert_eq!(lines("//\n// let x = 1;\n"), vec![2]);
}

#[test]
fn code_line_after_prose_reported() {
    assert_eq!(lines("// The old way:\n//cleanup();\n"), vec![2]);
}

#[test]
fn code_block_after_prose_reported() {
    let source = "// The old way:\n// if ready {\n//     run();\n// }\n";
    assert_eq!(lines(source), vec![2]);
}

#[test]
fn code_block_between_prose_reported() {
    let source = "// Before:\n// let total = sum(\n//     items,\n// );\n// Now cached.\n";
    assert_eq!(lines(source), vec![2]);
}

#[test]
fn code_with_trailing_comment_between_prose_reported() {
    let source = concat!(
        "// Before:\n// cleanup(); // old\n// Now cached.\n\n",
        "// Before:\n// run(); /* old */\n// Now cached.\n",
    );
    assert_eq!(lines(source), vec![2, 6]);
}

#[test]
fn code_block_with_trailing_comment_reported() {
    let source = concat!(
        "// Before:\n// if ready {\n//     run();\n// } // old\n// Now cached.\n\n",
        "// Before:\n// if ready {\n//     run();\n// } /* old */\n// Now cached.\n",
    );
    assert_eq!(lines(source), vec![2, 8]);
}

#[test]
fn code_line_with_tail_between_prose_reported() {
    let source = "// Before:\n// let x = 1; x\n// Now cached.\n";
    assert_eq!(lines(source), vec![2]);
}

#[test]
fn code_block_ending_in_brace_between_prose_reported() {
    let source = "// Before:\n// if ready {\n//     run();\n// }\n// Now automatic.\n";
    assert_eq!(lines(source), vec![2]);
}

#[test]
fn code_after_prose_ending_in_semicolons_reported() {
    let source = "// See the note below;\n// it is long;\n// let x = 1;\n";
    assert_eq!(lines(source), vec![3]);
}

#[test]
fn statement_cut_at_line_end_after_prose_reported() {
    let source = "// Before:\n// let total =\n//     sum(items);\n";
    assert_eq!(lines(source), vec![2]);
}

#[test]
fn indented_example_after_prose_not_reported() {
    let source = "// Use it like so:\n//\n//     let client = new();\n//\tclient.run();\n";
    assert!(lines(source).is_empty());
}

#[test]
fn tab_after_comment_space_counts_as_indented() {
    let source = "// Use it like so:\n// \tclient.run();\n";
    assert!(lines(source).is_empty());
}

#[test]
fn block_comment_code_reported_at_opener() {
    let source = "fn f() {}\n/*\nlet x = 1;\nrun(x);\n*/\n";
    assert_eq!(lines(source), vec![2]);
}

#[test]
fn block_comment_code_after_prose_not_reported() {
    assert!(lines("/* old way:\ncleanup();\n*/\n").is_empty());
}

#[test]
fn block_comment_after_prose_line_not_reported() {
    assert!(lines("// Before:\n/* run(); */\n").is_empty());
}

#[test]
fn items_macros_and_expression_statements_reported() {
    let source = "// fn old() {}\n\n// use std::fs;\n\n// println!(\"x\");\n\n// x = 1;\n";
    assert_eq!(lines(source), vec![1, 3, 5, 7]);
}

#[test]
fn control_flow_reported() {
    let source = concat!(
        "// if ready {}\n\n// match state {}\n\n// unsafe { run(); }\n\n",
        "// for x in xs {}\n\n// while busy {}\n\n// loop {}\n",
    );
    assert_eq!(lines(source), vec![1, 3, 5, 7, 9, 11]);
}

#[test]
fn bare_block_of_code_reported() {
    assert_eq!(lines("// {\n//     run();\n// }\n"), vec![1]);
}

#[test]
fn trailing_expression_after_code_reported() {
    let source = "// let total =\n//     sum(items);\n// total\n";
    assert_eq!(lines(source), vec![1]);
}

#[test]
fn bare_expressions_not_reported() {
    let source = "// deprecated\n\n// x.y\n\n// foo()\n\n// break\n\n// return x\n";
    assert!(lines(source).is_empty());
}

#[test]
fn blocks_without_code_not_reported() {
    assert!(lines("// {}\n\n// {name}\n").is_empty());
}

#[test]
fn labeled_prose_not_reported() {
    assert!(lines("// TODO: fix\n\n// SAFETY: valid\n").is_empty());
}

#[test]
fn fields_variants_and_match_arms_not_reported() {
    let source = "// name: String,\n\n// Ready,\n\n// Some(x) => x,\n";
    assert!(lines(source).is_empty());
}

fn lines(source: &str) -> Vec<usize> {
    check(source).into_iter().map(|diag| diag.line).collect()
}

fn check(source: &str) -> Vec<Diagnostic> {
    let ast = syn::parse_file(source).unwrap();
    let limits = Limits::default();
    super::check(&Input {
        path: Path::new("src/lib.rs"),
        source,
        ast: &ast,
        limits: &limits,
    })
}
