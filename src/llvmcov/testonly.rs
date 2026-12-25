// standard crates
use std::ops::RangeInclusive;

// external crates
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{Attribute, Meta, Token};

pub fn test_only_lines(source: &str) -> syn::Result<Vec<RangeInclusive<u64>>> {
    let ast = syn::parse_file(source)?;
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

    fn visit_item_macro(&mut self, node: &'ast syn::ItemMacro) {
        self.add_if_test_only(&node.attrs, node);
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
mod tests {
    use super::*;

    #[test]
    fn test_only_lines_spans_test_items() {
        let cases = [
            (
                "module with attributes",
                "fn run() {}\n\n#[cfg(test)]\n#[allow(dead_code)]\nmod tests {\n    fn check() {}\n}\n",
                3..=7,
            ),
            ("function", "#[cfg(test)]\nfn check() {\n}\n", 1..=3),
            (
                "impl",
                "struct App;\n#[cfg(test)]\nimpl App {\n    fn check() {}\n}\n",
                2..=5,
            ),
            (
                "impl function",
                "struct App;\nimpl App {\n    #[cfg(test)]\n    fn check() {}\n    fn run() {}\n}\n",
                3..=4,
            ),
            (
                "macro",
                "#[cfg(test)]\npaste! {\n    mod tests {}\n}\n",
                1..=4,
            ),
        ];
        for (name, source, expected) in cases {
            assert_eq!(vec![expected], test_only_lines(source).unwrap(), "{name}");
        }
    }

    #[test]
    fn test_only_lines_spans_code_that_requires_test() {
        let predicates = [
            "test",
            "all(test, unix)",
            "all(unix, all(debug_assertions, test))",
        ];
        for predicate in predicates {
            let source = format!("#[cfg({predicate})]\nfn check() {{}}\n");
            assert_eq!(
                vec![1..=2],
                test_only_lines(&source).unwrap(),
                "{predicate}"
            );
        }
    }

    #[test]
    fn test_only_lines_ignores_code_built_without_test() {
        let predicates = [
            "any(test, unix)",
            "not(test)",
            "feature = \"test\"",
            "all(unix, not(test))",
            "all(unix, any(test, debug_assertions))",
        ];
        for predicate in predicates {
            let source = format!("#[cfg({predicate})]\nfn run() {{}}\n");
            assert!(test_only_lines(&source).unwrap().is_empty(), "{predicate}");
        }
    }

    #[test]
    fn test_only_lines_fails_on_unparsable_source() {
        assert!(test_only_lines("fn {").is_err());
    }
}
