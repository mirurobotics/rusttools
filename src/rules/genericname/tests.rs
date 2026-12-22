// standard crates
use std::fs;
use std::path::Path;

// internal crates
use crate::rules::{genericname::*, Limits};

// external crates
use tempfile::tempdir;

const GENERIC_MANIFEST: &str = "[package]\nname = \"utils\"\n";

#[test]
fn package_reported_with_message() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("Cargo.toml"), GENERIC_MANIFEST).unwrap();
    let expected = "package name `utils` is generic; name it for what it holds";
    let source = "\nfn run() {}\n";
    let diagnostics = check(&dir.path().join("src/lib.rs"), source);
    assert_eq!(lines(&diagnostics), vec![1]);
    assert_eq!(messages(&diagnostics), vec![expected]);
}

#[test]
fn package_reported_at_main_only_without_lib() {
    let dir = tempdir().unwrap();
    let lib_path = dir.path().join("src/lib.rs");
    let main_path = dir.path().join("src/main.rs");
    fs::write(dir.path().join("Cargo.toml"), GENERIC_MANIFEST).unwrap();
    assert_eq!(lines(&check(&main_path, "")), vec![1]);

    fs::create_dir(dir.path().join("src")).unwrap();
    fs::write(&lib_path, "").unwrap();
    assert_eq!(lines(&check(&lib_path, "")), vec![1]);
    assert!(check(&main_path, "").is_empty());
}

#[test]
fn package_not_reported_at_other_files() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("Cargo.toml"), GENERIC_MANIFEST).unwrap();
    for file in ["src/run.rs", "tests/lib.rs", "tests/main.rs"] {
        let diagnostics = check(&dir.path().join(file), "");
        assert!(diagnostics.is_empty(), "{file}");
    }
}

#[test]
fn package_without_generic_name_not_reported() {
    let cases = [
        ("longer name", "[package]\nname = \"string-utils\"\n"),
        ("unparseable", "[package\n"),
        ("no package", "[workspace]\n"),
        ("no name", "[package]\nversion = \"0.1.0\"\n"),
        ("non-string name", "[package]\nname = 1\n"),
    ];
    for (name, manifest) in cases {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("Cargo.toml"), manifest).unwrap();
        let diagnostics = check(&dir.path().join("src/lib.rs"), "");
        assert!(diagnostics.is_empty(), "{name}");
    }
}

#[test]
fn package_without_manifest_not_reported() {
    let dir = tempdir().unwrap();
    assert!(check(&dir.path().join("src/lib.rs"), "").is_empty());
}

#[test]
fn path_without_package_dir_not_reported() {
    assert!(check(Path::new("lib.rs"), "").is_empty());
}

#[test]
fn allow_marker_on_first_line_suppresses_package() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("Cargo.toml"), GENERIC_MANIFEST).unwrap();
    let path = dir.path().join("src/lib.rs");
    let marker = "// lint:allow(genericname)\n";
    assert!(check(&path, marker).is_empty());
    assert_eq!(lines(&check(&path, &format!("\n{marker}"))), vec![1]);
}

#[test]
fn module_reported_with_message() {
    let expected = "module name `helpers` is generic; name it for what it holds";
    let diagnostics = check_module("mod helpers;\n");
    assert_eq!(messages(&diagnostics), vec![expected]);
}

#[test]
fn every_generic_module_name_reported() {
    let source = "\
mod util;
mod utils;
mod helper;
pub mod helpers;
pub(crate) mod common {}
mod misc;
";
    let diagnostics = check_module(source);
    assert_eq!(lines(&diagnostics), vec![1, 2, 3, 4, 5, 6]);
}

#[test]
fn nested_and_test_modules_reported() {
    let source = "\
mod parser {
    mod util {
        mod misc {}
    }
}
#[cfg(test)]
mod common;
";
    assert_eq!(lines(&check_module(source)), vec![2, 3, 7]);
}

#[test]
fn longer_module_names_and_other_items_not_reported() {
    let source = "\
mod string_utils;
mod utility;
mod common_types;
use crate::utils;
fn helper() {
    let misc = 1;
}
";
    assert!(check_module(source).is_empty());
}

#[test]
fn allow_marker_on_or_above_module_line_suppresses() {
    let source = "\
mod util; // lint:allow(genericname)
mod parser;
// lint:allow(genericname)
mod common;
mod misc;
";
    assert_eq!(lines(&check_module(source)), vec![5]);
}

#[test]
fn distant_or_other_allow_marker_does_not_suppress() {
    let source = "\
// lint:allow(genericname)
mod parser;
mod util;
// lint:allow(funclen)
mod common;
";
    assert_eq!(lines(&check_module(source)), vec![3, 5]);
}

fn check_module(source: &str) -> Vec<Diagnostic> {
    check(Path::new("src/run.rs"), source)
}

fn check(path: &Path, source: &str) -> Vec<Diagnostic> {
    let ast = syn::parse_file(source).unwrap();
    let limits = Limits::default();
    super::check(&Input {
        path,
        source,
        ast: &ast,
        limits: &limits,
    })
}

fn lines(diagnostics: &[Diagnostic]) -> Vec<usize> {
    diagnostics.iter().map(|diag| diag.line).collect()
}

fn messages(diagnostics: &[Diagnostic]) -> Vec<&str> {
    let messages = diagnostics.iter().map(|diag| diag.message.as_str());
    messages.collect()
}
