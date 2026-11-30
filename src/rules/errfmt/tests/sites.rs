// internal crates
use crate::rules::errfmt::tests::*;

#[test]
fn err_messages_checked() {
    let source = "\
fn run(path: &str) -> Result<(), String> {
    Err(\"Bad\")?;
    Err(\"Bad\".to_string())?;
    Err(\"Bad\".into())?;
    Err(format!(\"Bad {path}\"))?;
    Err(format!(\"Bad {path}\").into())?;
    Err(format!(
        \"Bad {}\",
        path
    ))
}
";
    assert_eq!(lines(source), vec![2, 3, 4, 5, 6, 8]);
}

#[test]
fn map_err_closure_messages_checked() {
    let source = "\
fn run(raw: &str) -> Result<u8, String> {
    raw.parse::<u8>().map_err(|error| format!(\"Bad number: {error}\"))?;
    raw.parse::<u8>().map_err(|_| \"Bad number\".to_string())?;
    raw.parse::<u8>().map_err(|error| {
        format!(\"Bad number: {error}\")
    })?;
    raw.parse::<u8>().map_err(Wrapper)
}
";
    assert_eq!(lines(source), vec![2, 3]);
}

#[test]
fn error_attribute_messages_checked() {
    let source = "\
#[derive(Debug, thiserror::Error)]
enum RunError {
    #[error(\"Could not run\")]
    Run,
    #[error(\"could not read {0}.\")]
    Read(String),
    #[error(transparent)]
    Io(std::io::Error),
    #[doc = \"Bad.\"]
    #[allow(dead_code)]
    #[other(\"Bad.\")]
    Other,
}
";
    assert_eq!(lines(source), vec![3, 5]);
}

#[test]
fn err_messages_inside_macros_checked() {
    let source = "\
#[test]
fn run_fails() {
    assert_eq!(run(), Err(\"Bad\".to_string()));
    assert!(matches!(run(), Err(_)));
}
";
    assert_eq!(lines(source), vec![3]);
}

#[test]
fn other_strings_not_checked() {
    let source = "\
fn run(message: String) -> Result<String, String> {
    let text = format!(\"Bad.\");
    println!(\"Bad.\");
    Some(\"Bad.\").ok_or(\"Bad.\")?;
    other_err(\"Bad.\");
    (other_err)(\"Bad.\");
    Err(format!())?;
    unparsed!(Err(\"Bad.\") =>);
    Err(String::from(\"Bad.\"))?;
    Err(message)?;
    Ok(\"Bad.\".to_string())
}
";
    assert!(lines(source).is_empty());
}
