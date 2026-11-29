// internal crates
use crate::rules::errfmt::tests::*;

#[test]
fn allow_marker_on_message_line_suppresses() {
    let source = "\
fn run() -> Result<(), String> {
    Err(\"Bad\".to_string())?; // lint:allow(errfmt)
    Err(\"bad\".to_string())?;
    Err(\"Bad\".to_string())
}
";
    assert_eq!(lines(source), vec![4]);
}

#[test]
fn allow_marker_above_message_line_suppresses() {
    let source = "\
fn run() -> Result<(), String> {
    // lint:allow(errfmt)
    Err(\"Bad\".to_string())?;
    Err(\"Bad\".to_string())
}
";
    assert_eq!(lines(source), vec![4]);
}

#[test]
fn distant_or_other_allow_marker_does_not_suppress() {
    let source = "\
fn run() -> Result<(), String> {
    // lint:allow(errfmt)
    let _unused = 1;
    Err(\"Bad\".to_string())?;
    // lint:allow(funclen)
    Err(\"Bad\".to_string())
}
";
    assert_eq!(lines(source), vec![4, 6]);
}

#[test]
fn allow_marker_follows_message_line_not_call_line() {
    let source = "\
fn run(path: &str) -> Result<(), String> {
    // lint:allow(errfmt)
    Err(format!(
        \"Bad {}\",
        path
    ))?;
    Err(format!(
        // lint:allow(errfmt)
        \"Bad {}\",
        path
    ))
}
";
    assert_eq!(lines(source), vec![4]);
}
