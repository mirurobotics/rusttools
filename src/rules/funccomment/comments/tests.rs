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
fn comments_alone_on_their_line_marked() {
    let source = "\
fn run() {
    // alone
    let value = 1; // trailing
    /* leading */ let other = 2;
    let text = \"x\"; /* after literal */
    /* block */
}
";
    let own_line: Vec<bool> = comments(source)
        .iter()
        .map(|comment| comment.is_own_line)
        .collect();
    assert_eq!(own_line, vec![true, false, false, false, true]);
}

fn found(source: &str) -> Vec<String> {
    let all_comments = comments(source);
    all_comments
        .into_iter()
        .map(|comment| format!("{}:{}", comment.start.line, comment.text))
        .collect()
}
