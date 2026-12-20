pub fn is_outer(attr: &&syn::Attribute) -> bool {
    matches!(attr.style, syn::AttrStyle::Outer)
}

pub fn is_doc(attr: &&syn::Attribute) -> bool {
    matches!(&attr.meta, syn::Meta::NameValue(meta) if meta.path.is_ident("doc"))
}

pub fn doc_text(attr: &syn::Attribute) -> Option<String> {
    let syn::Meta::NameValue(meta) = &attr.meta else {
        return None;
    };
    if !meta.path.is_ident("doc") {
        return None;
    }
    match &meta.value {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) => Some(text.value()),
        _ => None,
    }
}
