pub fn is_outer(attr: &&syn::Attribute) -> bool {
    matches!(attr.style, syn::AttrStyle::Outer)
}

pub fn is_doc(attr: &&syn::Attribute) -> bool {
    doc_value(attr).is_some()
}

pub fn doc_text(attr: &syn::Attribute) -> Option<String> {
    match doc_value(attr)? {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) => Some(text.value()),
        _ => None,
    }
}

fn doc_value(attr: &syn::Attribute) -> Option<&syn::Expr> {
    let syn::Meta::NameValue(meta) = &attr.meta else {
        return None;
    };
    meta.path.is_ident("doc").then_some(&meta.value)
}
