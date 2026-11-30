/// Walks the expression tree inward to find the root receiver variable of a field
/// access chain. Returns `None` if the expression is not a field access chain
/// (e.g. a plain variable, function call, or literal).
///
/// Examples:
/// - `req.call`            -> Some("req")
/// - `req.inner.call`      -> Some("req")
/// - `req.token.as_deref()`-> Some("req")
/// - `req.items[0]`        -> Some("req")
/// - `&req.call`           -> Some("req")
/// - `result`              -> None (no field access)
/// - `foo()`               -> None (function call)
pub fn root_receiver(expr: &syn::Expr) -> Option<String> {
    root_receiver_inner(expr, false)
}

fn root_receiver_inner(expr: &syn::Expr, seen_field: bool) -> Option<String> {
    match expr {
        syn::Expr::Field(field) => root_receiver_inner(&field.base, true),

        syn::Expr::MethodCall(call) => root_receiver_inner(&call.receiver, seen_field),

        syn::Expr::Index(idx) => root_receiver_inner(&idx.expr, seen_field),

        syn::Expr::Paren(paren) => root_receiver_inner(&paren.expr, seen_field),

        syn::Expr::Reference(reference) => root_receiver_inner(&reference.expr, seen_field),

        syn::Expr::Try(try_expr) => root_receiver_inner(&try_expr.expr, seen_field),

        syn::Expr::Unary(unary) => root_receiver_inner(&unary.expr, seen_field),

        syn::Expr::Path(path) => {
            if !seen_field {
                return None;
            }
            if path.path.segments.len() == 1 {
                Some(path.path.segments[0].ident.to_string())
            } else {
                None
            }
        }

        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let _ = root_receiver(&expr);
    }

    #[test]
    fn test_try_operator_via_block() {
        if let Ok(expr) = syn::parse_str::<syn::Expr>("req.call?") {
            assert_eq!(root_receiver(&expr), Some("req".to_string()));
        }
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

    fn parse_expr(source: &str) -> syn::Expr {
        syn::parse_str::<syn::Expr>(source).unwrap()
    }
}
