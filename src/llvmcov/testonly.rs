// standard crates
use std::ops::RangeInclusive;
use std::path::Path;

// external crates
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{Attribute, Meta, Token};

pub fn test_only_lines(path: &Path) -> Result<Vec<RangeInclusive<u64>>, String> {
    let source = std::fs::read_to_string(path)
        .map_err(|error| format!("could not read {}: {error}", path.display()))?;
    let ast = syn::parse_file(&source)
        .map_err(|error| format!("could not parse {}: {error}", path.display()))?;
    let mut visitor = TestOnlyVisitor::default();
    visitor.visit_file(&ast);
    Ok(visitor.lines)
}

#[derive(Default)]
struct TestOnlyVisitor {
    lines: Vec<RangeInclusive<u64>>,
}

impl<'ast> Visit<'ast> for TestOnlyVisitor {
    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        self.add_if_test_only(&node.attrs, node);
        syn::visit::visit_item_mod(self, node);
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.add_if_test_only(&node.attrs, node);
        syn::visit::visit_item_fn(self, node);
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        self.add_if_test_only(&node.attrs, node);
        syn::visit::visit_item_impl(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.add_if_test_only(&node.attrs, node);
        syn::visit::visit_impl_item_fn(self, node);
    }
}

impl TestOnlyVisitor {
    fn add_if_test_only(&mut self, attrs: &[Attribute], item: &impl Spanned) {
        if attrs.iter().any(is_test_only_cfg) {
            let span = item.span();
            let lines = span.start().line as u64..=span.end().line as u64;
            self.lines.push(lines);
        }
    }
}

fn is_test_only_cfg(attr: &Attribute) -> bool {
    attr.path().is_ident("cfg")
        && attr
            .parse_args::<Meta>()
            .is_ok_and(|predicate| requires_test(&predicate))
}

fn requires_test(predicate: &Meta) -> bool {
    match predicate {
        Meta::Path(path) => path.is_ident("test"),
        Meta::List(list) if list.path.is_ident("all") => list
            .parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
            .is_ok_and(|predicates| predicates.iter().any(requires_test)),
        _ => false,
    }
}

#[cfg(test)]
#[path = "testonly_tests.rs"]
mod tests;
