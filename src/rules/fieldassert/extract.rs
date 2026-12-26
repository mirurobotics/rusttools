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
            let segments = &path.path.segments;
            let only_segment = segments.first().filter(|_| segments.len() == 1);
            only_segment.map(|segment| segment.ident.to_string())
        }

        _ => None,
    }
}

#[cfg(test)]
#[path = "extract_tests.rs"]
mod tests;
