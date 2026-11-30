// internal crates
use crate::rules::errfmt::tests::*;

#[test]
fn capitalized_message_reported() {
    let source = "\
fn run() -> Result<(), String> {
    Err(\"Can't run\".to_string())
}
";
    let expected = "error string `Can't run` is capitalized; start it lowercase";
    assert_eq!(messages(source), vec![expected]);
}

#[test]
fn trailing_punctuation_reported() {
    let source = "\
fn run(flag: bool) -> Result<(), String> {
    if flag {
        return Err(\"could not run.\".to_string());
    }
    Err(\"could not run.\\n\".to_string())?;
    Err(\"could not run!\".to_string())
}
";
    let period = "error string `could not run.` ends with punctuation; remove it";
    let newline = "error string `could not run.\\n` ends with punctuation; remove it";
    let exclamation = "error string `could not run!` ends with punctuation; remove it";
    assert_eq!(messages(source), vec![period, newline, exclamation]);
}

#[test]
fn capitalized_and_punctuated_message_reported_twice() {
    let source = "\
fn run() -> Result<(), String> {
    Err(\"Could not run. \".to_string())
}
";
    assert_eq!(lines(source), vec![2, 2]);
}

#[test]
fn acronyms_and_placeholders_may_start_a_message() {
    let source = "\
fn run(path: &str) -> Result<(), String> {
    Err(\"HTTP request failed\".to_string())?;
    Err(\"JSON: unexpected end\".to_string())?;
    Err(\"IPv4 address missing\".to_string())?;
    Err(\"IDs must be unique\".to_string())?;
    Err(\"UTF-8 decode failed\".to_string())?;
    Err(\"X509 certificate invalid\".to_string())?;
    Err(\"EOF\".to_string())?;
    Err(format!(\"{path} is missing\"))?;
    Err(\"could not run: {}\".to_string())?;
    Err(String::new())
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn capitalized_words_that_are_not_acronyms_reported() {
    let source = "\
fn run() -> Result<(), String> {
    Err(\"A run failed\".to_string())?;
    Err(\"Failed\".to_string())?;
    Err(\"I/O failed\".to_string())
}
";
    assert_eq!(lines(source), vec![2, 3, 4]);
}

#[test]
fn empty_and_lowercase_messages_not_reported() {
    let source = "\
fn run() -> Result<(), String> {
    Err(\"\".to_string())?;
    Err(\"could not run\".to_string())?;
    Err(\"could not run...more\".to_string())
}
";
    assert!(lines(source).is_empty());
}
