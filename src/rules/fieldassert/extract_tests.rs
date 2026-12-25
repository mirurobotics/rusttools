// internal crates
use crate::rules::fieldassert::extract::*;

#[test]
fn test_simple_field_access() {
    let expr = parse_expr("req.call");
    assert_eq!(root_receiver(&expr), Some("req".to_string()));
}

#[test]
fn test_nested_field_access() {
    let expr = parse_expr("req.inner.call");
    assert_eq!(root_receiver(&expr), Some("req".to_string()));
}

#[test]
fn test_method_on_field() {
    let expr = parse_expr("req.token.as_deref()");
    assert_eq!(root_receiver(&expr), Some("req".to_string()));
}

#[test]
fn test_indexed_field() {
    let expr = parse_expr("req.items[0]");
    assert_eq!(root_receiver(&expr), Some("req".to_string()));
}

#[test]
fn test_reference() {
    let expr = parse_expr("&req.call");
    assert_eq!(root_receiver(&expr), Some("req".to_string()));
}

#[test]
fn test_no_field_access() {
    let expr = parse_expr("result");
    assert_eq!(root_receiver(&expr), None);
}

#[test]
fn test_function_call() {
    let expr = parse_expr("foo()");
    assert_eq!(root_receiver(&expr), None);
}

#[test]
fn test_try_operator() {
    let expr = parse_expr("req.call?");
    assert_eq!(root_receiver(&expr), Some("req".to_string()));
}

#[test]
fn test_method_call_no_field() {
    let expr = parse_expr("foo.bar()");
    assert_eq!(root_receiver(&expr), None);
}

#[test]
fn test_method_call_on_field() {
    let expr = parse_expr("req.field.to_string()");
    assert_eq!(root_receiver(&expr), Some("req".to_string()));
}

#[test]
fn test_parenthesized_and_dereferenced_field() {
    for source in ["(req.call)", "*req.call", "(*req).call"] {
        let expr = parse_expr(source);
        assert_eq!(root_receiver(&expr), Some("req".to_string()), "{source}");
    }
}

#[test]
fn test_field_of_qualified_path() {
    let expr = parse_expr("defaults::REQ.call");
    assert_eq!(root_receiver(&expr), None);
}

fn parse_expr(source: &str) -> syn::Expr {
    syn::parse_str::<syn::Expr>(source).unwrap()
}
