// standard crates
use std::path::Path;

// internal crates
use crate::rules::{mapkey::*, Limits};

#[test]
fn built_in_key_reported_with_message_at_map_line() {
    let source = "\
type Names = std::
    collections::
    HashMap<
        String,
        u8,
    >;
";
    let expected = "`HashMap` is keyed by a plain `String`; \
                    name the key type, such as `type DeviceID = String`";
    let diagnostics = check(source);
    assert_eq!(vec![3], lines(&diagnostics));
    assert_eq!(expected, diagnostics[0].message);
}

#[test]
fn message_names_map_and_key_without_reference() {
    let expected = "`BTreeMap` is keyed by a plain `str`; \
                    name the key type, such as `type DeviceID = String`";
    let diagnostics = check("type Names<'a> = BTreeMap<&'a str, u8>;\n");
    assert_eq!(vec![1], lines(&diagnostics));
    assert_eq!(expected, diagnostics[0].message);
}

#[test]
fn every_built_in_key_reported() {
    let cases = [
        "String", "str", "char", "bool", "isize", "usize", "i8", "i16", "i32", "i64", "i128",
        "u128", "u64", "u32", "u16", "u8",
    ];
    for key in cases {
        let diagnostics = check(&format!("type Table = HashMap<{key}, Device>;\n"));
        assert_eq!(vec![1], lines(&diagnostics), "{key}");
    }
}

#[test]
fn maps_with_built_in_keys_reported() {
    let cases = [
        "BTreeMap<String, Device>",
        "HashMap<&str, Device>",
        "HashMap<&'a str, Device>",
        "HashMap<&&str, Device>",
        "HashMap<std::string::String, Device>",
        "HashMap<'a, String, Device>",
        "HashMap<String, Device, State>",
        "Option<HashMap<String, Device>>",
    ];
    for map in cases {
        let diagnostics = check(&format!("type Table<'a> = {map};\n"));
        assert_eq!(vec![1], lines(&diagnostics), "{map}");
    }
}

#[test]
fn other_types_not_reported() {
    let cases = [
        "HashMap<DeviceID, String>",
        "HashMap<&DeviceID, String>",
        "HashMap<K, String>",
        "BTreeMap<PathBuf, String>",
        "HashMap<(String, u8), String>",
        "HashMap<_, String>",
        "HashMap<'a>",
        "HashMap",
        "HashSet<String>",
        "BTreeSet<String>",
        "IndexMap<String, u8>",
    ];
    for map in cases {
        let diagnostics = check(&format!("type Table<'a, K> = {map};\n"));
        assert!(diagnostics.is_empty(), "{map}");
    }
}

#[test]
fn maps_reported_wherever_types_are_written() {
    let source = "\
struct Fleet {
    devices: HashMap<String, Device>,
}
fn group(
    devices: &HashMap<String, Device>,
) -> BTreeMap<u8, Device> {
    let groups: HashMap<char, Device> = HashMap::new();
    let totals = BTreeMap::<bool, u8>::new();
    devices.iter().collect::<HashMap<&str, Device>>()
}
";
    assert_eq!(vec![2, 5, 6, 7, 8, 9], lines(&check(source)));
}

#[test]
fn nested_maps_each_reported() {
    let source = "\
type Outer = HashMap<
    String,
    BTreeMap<u8, Device>,
>;
type Inner = HashMap<DeviceID, HashMap<String, Device>>;
";
    assert_eq!(vec![1, 3, 5], lines(&check(source)));
}

#[test]
fn map_inside_macro_not_reported() {
    let source = "\
fn run() {
    let tables = vec![HashMap::<String, u8>::new()];
}
";
    assert!(check(source).is_empty());
}

#[test]
fn allow_marker_on_or_above_map_line_suppresses() {
    let source = "\
type First = HashMap<String, u8>; // lint:allow(mapkey)

// lint:allow(mapkey)
type Second = HashMap<String, u8>;
type Third = HashMap<String, u8>;
";
    assert_eq!(vec![5], lines(&check(source)));
}

#[test]
fn distant_or_other_allow_marker_does_not_suppress() {
    let source = "\
// lint:allow(mapkey)

type First = HashMap<String, u8>;
// lint:allow(retvals)
type Second = HashMap<String, u8>;
";
    assert_eq!(vec![3, 5], lines(&check(source)));
}

fn check(source: &str) -> Vec<Diagnostic> {
    let ast = syn::parse_file(source).unwrap();
    let limits = Limits::default();
    super::check(&Input {
        path: Path::new("src/run.rs"),
        source,
        ast: &ast,
        limits: &limits,
    })
}

fn lines(diagnostics: &[Diagnostic]) -> Vec<usize> {
    diagnostics.iter().map(|diag| diag.line).collect()
}
