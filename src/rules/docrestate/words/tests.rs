// internal crates
use crate::rules::docrestate::words::*;

#[test]
fn has_single_quoted_finds_quoted_text() {
    let quoted = [
        "is 'a'",
        "'a' value",
        "is 'max size'",
        "is {'a'}",
        "it's 'a'",
    ];
    let unquoted = ["it's Bob's", "is '' empty", "is 'open", "tail '"];
    assert!(quoted.iter().all(|text| has_single_quoted(text)));
    assert!(!unquoted.iter().any(|text| has_single_quoted(text)));
}

#[test]
fn split_name_splits_words() {
    assert_eq!(split_name("Run"), vec!["run"]);
    assert_eq!(split_name("new_client"), vec!["new", "client"]);
    assert_eq!(split_name("MAX_SIZE"), vec!["max", "size"]);
    assert_eq!(split_name("_private"), vec!["private"]);
    assert_eq!(split_name("Base64Encode"), vec!["base", "64", "encode"]);
}

#[test]
fn split_name_keeps_acronyms_whole() {
    assert_eq!(split_name("HTTPServer"), vec!["http", "server"]);
    assert_eq!(split_name("GetUserID"), vec!["get", "user", "id"]);
    assert_eq!(split_name("UserIDs"), vec!["user", "ids"]);
    assert_eq!(split_name("URLs"), vec!["urls"]);
    assert_eq!(split_name("IDsFor"), vec!["ids", "for"]);
    assert_eq!(split_name("CPUUsage"), vec!["cpu", "usage"]);
}

#[test]
fn inflects_matches_word_forms() {
    let pairs = [
        ("run", "run"),
        ("runs", "run"),
        ("closes", "close"),
        ("closing", "close"),
        ("parsed", "parse"),
        ("loading", "load"),
        ("entries", "entry"),
        ("copied", "copy"),
        ("settings", "setting"),
        ("matches", "match"),
        ("boxes", "box"),
        ("loaded", "load"),
        ("used", "use"),
    ];
    let unmatched: Vec<_> = pairs
        .iter()
        .filter(|(word, base)| !inflects(word, base))
        .collect();
    assert!(unmatched.is_empty(), "{unmatched:?}");
}

#[test]
fn inflects_rejects_other_words() {
    let pairs = [
        ("string", "str"),
        ("str", "string"),
        ("card", "car"),
        ("yes", "y"),
        ("user", "use"),
        ("config", "configuration"),
    ];
    let matched: Vec<_> = pairs
        .iter()
        .filter(|(word, base)| inflects(word, base))
        .collect();
    assert!(matched.is_empty(), "{matched:?}");
}
