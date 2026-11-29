// internal crates
use crate::rules::funcorder::tests::*;

#[test]
fn method_above_own_type_caller_reported() {
    let source = "\
impl Parser {
    const LIMIT: u8 = 1;

    fn helper(&self) {}

    fn limit() -> u8 {
        1
    }

    fn run(&self) -> u8 {
        self.helper();
        Self::limit()
    }
}
";
    assert_eq!(
        messages(source),
        vec![
            "function `Parser::helper` should be below its last caller `Parser::run`",
            "function `Parser::limit` should be below its last caller `Parser::run`",
        ]
    );
}

#[test]
fn trait_impl_calling_inherent_method_comes_first() {
    let source = "\
impl Parser {
    fn helper(&self) {}
}

impl Clone for Parser {
    fn clone(&self) -> Self {
        self.helper();
        Parser
    }
}
";
    assert_eq!(lines(source), vec![2]);
}

#[test]
fn free_function_called_from_method_reported() {
    let source = "\
fn helper() {}

impl Parser {
    fn run(&self) {
        helper();
    }
}
";
    assert_eq!(lines(source), vec![1]);
}

#[test]
fn methods_resolve_through_own_receiver_only() {
    let source = "\
fn helper() {}

impl Lexer {
    fn helper(&self) {}

    fn other(&self, parser: &Parser) {
        parser.helper();
        Parser::helper(parser);
        Lexer::helper(self);
    }
}

impl Parser {
    fn run(&self) {
        self.helper();
    }
}
";
    assert!(lines(source).is_empty());
}

#[test]
fn impl_for_non_path_type_skipped() {
    let source = "\
fn helper() {}

impl Trait for &Parser {
    fn run(&self) {
        helper();
    }
}
";
    assert!(lines(source).is_empty());
}
