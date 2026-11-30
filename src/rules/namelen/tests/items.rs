// internal crates
use crate::rules::namelen::tests::*;

#[test]
fn item_names_over_30_chars_reported() {
    let source = "\
const CONSTANT_NAME_EXACTLY_AT_LIMIT: u8 = 0;
const CONSTANT_NAME_JUST_PAST_THE_CAP: u8 = 0;
static STATIC_NAME_THAT_IS_FAR_TOO_LONG: u8 = 0;
type TypeAliasThatIsFarTooLongToRead = u8;
struct StructNameThatIsFarTooLongToRead {
    field_name_that_is_far_too_long: u8,
}
struct Pair(u8);
enum EnumTypeNameThatIsFarTooLongToRead {
    VariantNameThatIsFarTooLongToRead { field_name_that_is_far_too_long: u8 },
}
union UnionNameThatIsFarTooLongToRead {
    value: u8,
}
mod module_name_over_thirty_chars_long {}
";
    assert_eq!(lines(source), vec![2, 3, 4, 5, 6, 9, 10, 10, 12]);
}

#[test]
fn item_names_up_to_30_chars_not_reported() {
    let source = "\
static STATIC_NAME_UNDER_THE_CAP: u8 = 0;
type TypeAliasNameUnderTheCap = u8;
struct StructNameUnderTheCap {
    field_name_under_the_cap: u8,
}
enum EnumTypeNameUnderTheCap {
    VariantNameUnderTheCap { field_name_under_the_cap: u8 },
}
union UnionTypeNameUnderTheCap {
    value: u8,
}
trait TraitTypeNameUnderTheCap {
    fn trait_method_under_the_cap(&self);
}
impl Pair {
    const LIMIT: u8 = 1;
    fn impl_method_under_the_cap(&self) {}
}
fn function_name_under_the_cap() {}
";
    assert!(lines(source).is_empty());
}

#[test]
fn function_names_over_30_chars_reported() {
    let source = "\
trait TraitNameThatIsFarTooLongToRead {
    fn trait_method_that_is_far_too_long(&self);
}
impl Pair {
    fn impl_method_that_is_far_too_long(&self) {}
}
fn function_name_that_is_far_too_long() {}
";
    assert_eq!(lines(source), vec![1, 2, 5, 7]);
}

#[test]
fn trait_impl_method_names_not_checked() {
    let source = "\
trait Visitor {
    fn visit_angle_bracketed_generic_arguments(&self);
}
impl Visitor for Pair {
    fn visit_angle_bracketed_generic_arguments(&self) {
        let local_name_over_limit = 1;
    }
}
impl Pair {
    const ASSOC_CONST_NAME_OVER_THE_THIRTY_CAP: u8 = 1;
    fn impl_method_that_is_far_too_long(&self) {}
}
";
    assert_eq!(lines(source), vec![2, 6, 11]);
}

#[test]
fn test_names_over_50_chars_reported() {
    let source = "\
#[test]
fn test_name_that_sits_right_on_the_fifty_chars_limit() {}

#[tokio::test]
async fn test_name_that_goes_just_past_the_fifty_chars_limit() {}

fn plain_function_with_long_test_style_name() {}
";
    assert_eq!(lines(source), vec![5, 7]);
}
