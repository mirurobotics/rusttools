// internal crates
use crate::normalizer::context::*;

#[test]
fn source_file_context_uses_module_path() {
    let ctx = FileContext::from_path(Path::new("daemon/src/http/deployments.rs"));
    assert_eq!(ctx.module_path, vec!["http", "deployments"]);
    assert!(!ctx.is_test_path);
}

#[test]
fn relative_source_file_context_uses_base_dir() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("src/http/deployments.rs");
    let base_dir = dir.path().join("src/http");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "fn main() {}\n").unwrap();

    let ctx =
        FileContext::from_path_relative_to(Some(base_dir.as_path()), Path::new("deployments.rs"));
    assert_eq!(ctx.module_path, vec!["http", "deployments"]);
    assert!(!ctx.is_test_path);
}

#[test]
fn mod_file_context_uses_parent_module_path() {
    let ctx = FileContext::from_path(Path::new("daemon/src/storage/mod.rs"));
    assert_eq!(ctx.module_path, vec!["storage"]);
    assert!(!ctx.is_test_path);
}

#[test]
fn relative_mod_file_context_uses_parent_module_path() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("src/storage/mod.rs");
    let base_dir = dir.path().join("src/storage");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "pub struct Storage;\n").unwrap();

    let ctx = FileContext::from_path_relative_to(Some(base_dir.as_path()), Path::new("mod.rs"));
    assert_eq!(ctx.module_path, vec!["storage"]);
    assert!(!ctx.is_test_path);
}

#[test]
fn tests_directory_is_marked_test_path() {
    let ctx = FileContext::from_path(Path::new("daemon/tests/server/handlers.rs"));
    assert_eq!(ctx.module_path, vec!["server", "handlers"]);
    assert!(ctx.is_test_path);
}

#[test]
fn main_file_context_clears_module_path() {
    let ctx = FileContext::from_path(Path::new("daemon/src/main.rs"));
    assert!(ctx.module_path.is_empty());
    assert!(!ctx.is_test_path);
}

#[test]
fn non_source_path_context_is_empty() {
    let ctx = FileContext::from_path(Path::new("README.md"));
    assert!(ctx.module_path.is_empty());
    assert!(!ctx.is_test_path);
}

#[test]
fn paths_without_a_source_file_keep_their_folders() {
    let cases = [
        ("no parts below src", "daemon/src", Vec::new()),
        ("folder below src", "daemon/src/http", vec!["http"]),
    ];
    for (name, path, expected) in cases {
        let ctx = FileContext::from_path_relative_to(None, Path::new(path));
        assert_eq!(ctx.module_path, expected, "{name}");
    }
}

#[test]
fn resolve_absolute_path_handles_super_chains() {
    let ctx = FileContext {
        module_path: vec!["server".to_string(), "handlers".to_string()],
        is_test_path: false,
    };

    let path = vec![
        "super".to_string(),
        "super".to_string(),
        "errors".to_string(),
        "Trace".to_string(),
    ];

    assert_eq!(
        resolve_absolute_path(&ctx, &path),
        Some(vec!["errors".to_string(), "Trace".to_string()])
    );
}

#[test]
fn resolve_absolute_path_rejects_non_internal_roots() {
    let ctx = FileContext {
        module_path: vec!["http".to_string()],
        is_test_path: false,
    };

    assert_eq!(
        resolve_absolute_path(&ctx, &["tokio".to_string(), "fs".to_string()]),
        None
    );
}

#[test]
fn resolve_absolute_path_rejects_paths_without_an_anchor() {
    let ctx = FileContext {
        module_path: vec!["http".to_string()],
        is_test_path: false,
    };

    for path in [Vec::new(), vec!["crate".to_string()]] {
        assert_eq!(resolve_absolute_path(&ctx, &path), None, "{path:?}");
    }
}

#[test]
fn resolve_absolute_path_rejects_too_many_supers() {
    let ctx = FileContext {
        module_path: vec!["http".to_string()],
        is_test_path: false,
    };

    assert_eq!(
        resolve_absolute_path(&ctx, &["super".to_string(), "super".to_string()]),
        None
    );
}
