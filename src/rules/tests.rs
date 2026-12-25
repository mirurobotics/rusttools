// internal crates
use crate::rules::*;

// external crates
use tempfile::tempdir;

#[test]
fn check_files_sorts_by_file_then_line() {
    let dir = tempdir().unwrap();
    let a = dir.path().join("a.rs");
    let b = dir.path().join("b.rs");
    std::fs::write(&a, "").unwrap();
    std::fs::write(&b, "").unwrap();
    let limits = Limits::default();
    let rules = [
        Rule {
            name: "late",
            check: late,
        },
        Rule {
            name: "early",
            check: early,
        },
    ];

    let diagnostics = check_files(&[b.clone(), a.clone()], &rules, &limits);

    let order: Vec<_> = diagnostics
        .into_iter()
        .map(|diag| (diag.file, diag.line))
        .collect();
    assert_eq!(order, vec![(a.clone(), 2), (a, 9), (b.clone(), 2), (b, 9)]);
}

#[test]
fn test_is_test_fn_plain() {
    let item: syn::ItemFn = syn::parse_str(
        r#"
                #[test]
                fn my_test() {}
                "#,
    )
    .unwrap();
    assert!(is_test_fn(&item));
}

#[test]
fn test_is_test_fn_tokio() {
    let item: syn::ItemFn = syn::parse_str(
        r#"
                #[tokio::test]
                async fn my_test() {}
                "#,
    )
    .unwrap();
    assert!(is_test_fn(&item));
}

#[test]
fn test_is_test_fn_with_args() {
    let item: syn::ItemFn = syn::parse_str(
        r#"
                #[tokio::test(flavor = "multi_thread")]
                async fn my_test() {}
                "#,
    )
    .unwrap();
    assert!(is_test_fn(&item));
}

#[test]
fn test_is_not_test_fn() {
    let item: syn::ItemFn = syn::parse_str(
        r#"
                fn helper() {}
                "#,
    )
    .unwrap();
    assert!(!is_test_fn(&item));
}

#[test]
fn test_is_not_test_fn_with_other_attrs() {
    let item: syn::ItemFn = syn::parse_str(
        r#"
                #[inline]
                #[allow(dead_code)]
                fn helper() {}
                "#,
    )
    .unwrap();
    assert!(!is_test_fn(&item));
}

fn late(input: &Input) -> Vec<Diagnostic> {
    diagnostic_at(input, 9)
}

fn early(input: &Input) -> Vec<Diagnostic> {
    diagnostic_at(input, 2)
}

fn diagnostic_at(input: &Input, line: usize) -> Vec<Diagnostic> {
    vec![Diagnostic {
        file: input.path.to_path_buf(),
        line,
        kind: "test",
        message: String::new(),
    }]
}
