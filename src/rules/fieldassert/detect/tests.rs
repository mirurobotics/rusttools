// standard crates
use std::io::Write;
use std::path::Path;

// internal crates
use crate::rules::{fieldassert::detect::*, Limits};

// external crates
use tempfile::NamedTempFile;

#[test]
fn test_flags_four_field_asserts() {
    let src = r#"
#[test]
fn test_example() {
    let req = get_request();
    assert_eq!(req.call, Call::GetDeployment);
    assert_eq!(req.method, Method::GET);
    assert_eq!(req.path, "/deployments");
    assert_eq!(req.url, "http://mock/deployments");
}
"#;
    let file = write_temp_file(src);
    let violations = check_file(file.path(), src, 4);
    assert_eq!(violations.len(), 1);
    assert_eq!(
        violations[0].message,
        "4 assert_eq! calls on fields of `req` \u{2014} \
         consider constructing an expected struct"
    );
}

#[test]
fn test_below_threshold_no_violation() {
    let src = r#"
#[test]
fn test_example() {
    let req = get_request();
    assert_eq!(req.call, Call::GetDeployment);
    assert_eq!(req.method, Method::GET);
    assert_eq!(req.path, "/deployments");
}
"#;
    let file = write_temp_file(src);
    let violations = check_file(file.path(), src, 4);
    assert!(violations.is_empty());
}

#[test]
fn test_different_receivers_not_grouped() {
    let src = r#"
#[test]
fn test_example() {
    assert_eq!(req.call, Call::GetDeployment);
    assert_eq!(req.method, Method::GET);
    assert_eq!(resp.status, 200);
    assert_eq!(resp.body, "ok");
}
"#;
    let file = write_temp_file(src);
    let violations = check_file(file.path(), src, 4);
    assert!(violations.is_empty());
}

#[test]
fn test_escape_hatch_suppresses() {
    let src = r#"
#[test]
fn test_example() {
    // lint:allow(field-by-field-assert)
    let req = get_request();
    assert_eq!(req.call, Call::GetDeployment);
    assert_eq!(req.method, Method::GET);
    assert_eq!(req.path, "/deployments");
    assert_eq!(req.url, "http://mock/deployments");
    assert_eq!(req.body, "{}");
}
"#;
    let file = write_temp_file(src);
    let violations = check_file(file.path(), src, 4);
    assert!(violations.is_empty());
}

#[test]
fn test_non_test_function_ignored() {
    let src = r#"
fn helper() {
    assert_eq!(req.call, Call::GetDeployment);
    assert_eq!(req.method, Method::GET);
    assert_eq!(req.path, "/deployments");
    assert_eq!(req.url, "http://mock/deployments");
    assert_eq!(req.body, "{}");
}
"#;
    let file = write_temp_file(src);
    let violations = check_file(file.path(), src, 4);
    assert!(violations.is_empty());
}

#[test]
fn test_tokio_test_detected() {
    let src = r#"
#[tokio::test]
async fn test_async_example() {
    let req = get_request().await;
    assert_eq!(req.call, Call::GetDeployment);
    assert_eq!(req.method, Method::GET);
    assert_eq!(req.path, "/deployments");
    assert_eq!(req.url, "http://mock/deployments");
}
"#;
    let file = write_temp_file(src);
    let violations = check_file(file.path(), src, 4);
    assert_eq!(violations.len(), 1);
    assert!(violations[0].message.contains("`req`"));
}

#[test]
fn test_nested_mod_tests() {
    let src = r#"
mod tests {
    #[test]
    fn test_nested() {
        assert_eq!(req.call, Call::GetDeployment);
        assert_eq!(req.method, Method::GET);
        assert_eq!(req.path, "/deployments");
        assert_eq!(req.url, "http://mock/deployments");
    }
}
"#;
    let file = write_temp_file(src);
    let violations = check_file(file.path(), src, 4);
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].line, 5);
}

#[test]
fn test_custom_threshold() {
    let src = r#"
#[test]
fn test_example() {
    assert_eq!(req.call, Call::GetDeployment);
    assert_eq!(req.method, Method::GET);
}
"#;
    let file = write_temp_file(src);
    let violations = check_file(file.path(), src, 2);
    assert_eq!(violations.len(), 1);
    assert!(violations[0].message.starts_with("2 assert_eq!"));
}

#[test]
fn test_counts_asserts_in_every_statement() {
    let asserts = "assert_eq!(req.a, 1); assert_eq!(req.b, 2);";
    let cases = [
        ("block", format!("{{ {asserts} }}")),
        ("for", format!("for _ in 0..1 {{ {asserts} }}")),
        ("while", format!("while next() {{ {asserts} }}")),
        ("loop", format!("loop {{ {asserts} }}")),
        ("unsafe", format!("unsafe {{ {asserts} }}")),
        ("let", format!("let done = {{ {asserts} }};")),
        ("after an empty let", format!("let req; {asserts}")),
        (
            "if and else",
            "if ready { assert_eq!(req.a, 1); } else { assert_eq!(req.b, 2); }".to_string(),
        ),
        ("if without else", format!("if ready {{ {asserts} }}")),
        (
            "match arms",
            "match kind { A => assert_eq!(req.a, 1), B => { assert_eq!(req.b, 2); } }".to_string(),
        ),
    ];
    for (name, body) in cases {
        let src = format!("mod other;\n#[test]\nfn test_example() {{\n{body}\n}}\n");
        let violations = check_file(Path::new("nested.rs"), &src, 2);
        assert_eq!(violations.len(), 1, "{name}");
        assert!(violations[0].message.starts_with("2 assert_eq!"), "{name}");
    }
}

#[test]
fn test_ignores_code_without_own_field_asserts() {
    let cases = [
        ("other macro", "assert_ne!(req.a, 1); assert_ne!(req.b, 2);"),
        ("no field", "assert_eq!(a, 1); assert_eq!(a, 2);"),
        (
            "unparsable argument",
            "assert_eq!(req.a => 1); assert_eq!(req.b => 2);",
        ),
        (
            "nested function",
            "fn check() { assert_eq!(req.a, 1); assert_eq!(req.b, 2); }",
        ),
    ];
    for (name, body) in cases {
        let src = format!("#[test]\nfn test_example() {{\n{body}\n}}\n");
        let violations = check_file(Path::new("ignored.rs"), &src, 2);
        assert!(violations.is_empty(), "{name}");
    }
}

#[test]
fn test_parse_first_arg_simple() {
    let tokens: TokenStream = "req.call, Call::GetDeployment".parse().unwrap();
    let expr = parse_first_arg(&tokens).unwrap();
    assert_eq!(root_receiver(&expr), Some("req".to_string()));
}

#[test]
fn test_parse_first_arg_with_nested_comma() {
    let tokens: TokenStream = "req.items, vec![1, 2, 3]".parse().unwrap();
    let expr = parse_first_arg(&tokens).unwrap();
    assert_eq!(root_receiver(&expr), Some("req".to_string()));
}

fn write_temp_file(content: &str) -> NamedTempFile {
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(content.as_bytes()).unwrap();
    file.flush().unwrap();
    file
}

fn check_file(path: &Path, source: &str, threshold: usize) -> Vec<Diagnostic> {
    let ast = syn::parse_file(source).unwrap();
    let limits = Limits {
        field_assert: threshold,
        ..Default::default()
    };
    check(&Input {
        path,
        source,
        ast: &ast,
        limits: &limits,
    })
}
