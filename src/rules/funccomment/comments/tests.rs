// internal crates
use crate::rules::funccomment::comments::*;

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
    let slash = '/';
    let bytes = b\"//\";
    let text = \"first
// still in the string\";
    let after = 1; // real
}
";
    assert_eq!(found(source), vec!["8:// real"]);
}

#[test]
fn unterminated_block_comment_runs_to_end() {
    let source = "\
fn run() {}
/* open
";
    assert_eq!(found(source), vec!["2:/* open\n\n"]);
}

fn found(source: &str) -> Vec<String> {
    let all_comments = comments(source);
    all_comments
        .into_iter()
        .map(|comment| format!("{}:{}", comment.start.line, comment.text))
        .collect()
}
