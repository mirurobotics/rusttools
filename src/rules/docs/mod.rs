pub fn is_outer(attr: &&syn::Attribute) -> bool {
    matches!(attr.style, syn::AttrStyle::Outer)
}

pub fn doc_value(attr: &syn::Attribute) -> Option<&syn::Expr> {
    let syn::Meta::NameValue(meta) = &attr.meta else {
        return None;
    };
    meta.path.is_ident("doc").then_some(&meta.value)
}

pub fn literal_text(value: &syn::Expr) -> Option<String> {
    match value {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) => Some(text.value()),
        _ => None,
    }
}
