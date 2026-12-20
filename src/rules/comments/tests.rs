// internal crates
use crate::rules::comments::*;

#[test]
fn line_and_block_comments_found() {
    let source = "\
// leading
fn run() {} // trailing
/* block */ fn other() {}
/* outer /* nested */
   still outer */
";
    let expected = vec![
        "1:// leading",
        "2:// trailing",
        "3:/* block */",
        "4:/* outer /* nested */\n   still outer */",
    ];
    assert_eq!(found(source), expected);
}

#[test]
fn comment_markers_in_literals_ignored() {
    let source = "\
fn run() {
    let url = \"http://example.com\";
    let raw = r#\"/* not a comment */\"#;
    let bytes = b\"//\";
    let text = \"first
// still in the string\";
    let after = 1; // real
}
";
    assert_eq!(found(source), vec!["7:// real"]);
}

#[test]
fn unterminated_block_comment_runs_to_end() {
    let source = "\
fn run() {}
/* open
";
    assert_eq!(found(source), vec!["2:/* open\n\n"]);
}

#[test]
fn comment_shapes_and_doc_kinds_classified() {
    let source = "\
//! inner line
/*! inner block */
//// extra slashes
///outer
///
/*** extra stars */
/**/
/** outer block */
// plain line
/* plain block */
fn run() {}
";
    let kinds: Vec<&str> = comments(source).iter().map(kind).collect();
    let expected = vec![
        "line inner",
        "block inner",
        "line",
        "line outer",
        "line outer",
        "block",
        "block",
        "block outer",
        "line",
        "block",
    ];
    assert_eq!(kinds, expected);
}

#[test]
fn own_line_comments_marked() {
    let source = "\
fn run() {
    // alone
    let value = 1; // trailing
    /* leading */ let other = 2;
    \"x\" // after literal
    /* block */
}
";
    let own_line: Vec<bool> = comments(source)
        .iter()
        .map(|comment| comment.is_own_line)
        .collect();
    assert_eq!(own_line, vec![true, false, false, false, true]);
}

#[test]
fn continuation_needs_adjacent_own_line_comments() {
    let source = "\
fn run() {
    // first
    // adjacent

    // after gap
    let value = 1; // trailing
    /* multi
       line */
    // after block
}
";
    let all_comments = comments(source);
    let continues: Vec<bool> = all_comments
        .windows(2)
        .map(|pair| is_continuation(&pair[0], &pair[1]))
        .collect();
    assert_eq!(continues, vec![true, false, false, false, true]);
}

#[test]
fn allow_marker_suppresses_only_its_rule() {
    let group = comments("// lint:allow(todoissue)\n");
    assert!(is_suppressed(&group, "todoissue"));
    assert!(!is_suppressed(&group, "funccomment"));
}

#[test]
fn body_strips_opener_and_closer() {
    let cases = [
        ("line", "// line", " line"),
        ("outer line doc", "/// outer", " outer"),
        ("inner line doc", "//! inner", " inner"),
        ("block", "/* block */", " block "),
        ("outer block doc", "/** outer */", " outer "),
        ("inner block doc", "/*! inner */", " inner "),
        ("empty block", "/**/", ""),
        ("unterminated block", "/* open", " open\n"),
    ];
    for (name, source, expected) in cases {
        let all_comments = comments(source);
        assert_eq!(all_comments[0].body(), expected, "{name}");
    }
}

fn found(source: &str) -> Vec<String> {
    let all_comments = comments(source);
    all_comments
        .into_iter()
        .map(|comment| format!("{}:{}", comment.start.line, comment.text))
        .collect()
}

fn kind(comment: &Comment) -> &'static str {
    match (&comment.shape, &comment.doc) {
        (CommentShape::Line, DocKind::Plain) => "line",
        (CommentShape::Line, DocKind::Outer) => "line outer",
        (CommentShape::Line, DocKind::Inner) => "line inner",
        (CommentShape::Block, DocKind::Plain) => "block",
        (CommentShape::Block, DocKind::Outer) => "block outer",
        (CommentShape::Block, DocKind::Inner) => "block inner",
    }
}
