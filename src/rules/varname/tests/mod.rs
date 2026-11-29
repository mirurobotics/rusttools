mod bindings;
mod names;
mod suppression;

// standard crates
use std::path::Path;

// internal crates
use crate::rules::{varname::*, Limits};

fn lines(source: &str) -> Vec<usize> {
    check(source).into_iter().map(|diag| diag.line).collect()
}

fn check(source: &str) -> Vec<Diagnostic> {
    check_file(Path::new("src/lib.rs"), source)
}

fn check_file(path: &Path, source: &str) -> Vec<Diagnostic> {
    let ast = syn::parse_file(source).unwrap();
    let limits = Limits::default();
    super::check(&Input {
        path,
        source,
        ast: &ast,
        limits: &limits,
    })
}
