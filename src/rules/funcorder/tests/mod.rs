mod functions;
mod methods;
mod suppression;

// standard crates
use std::path::Path;

// internal crates
use crate::rules::{funcorder::*, Limits};

fn lines(source: &str) -> Vec<usize> {
    check(source).into_iter().map(|diag| diag.line).collect()
}

fn messages(source: &str) -> Vec<String> {
    check(source).into_iter().map(|diag| diag.message).collect()
}

fn check(source: &str) -> Vec<Diagnostic> {
    let ast = syn::parse_file(source).unwrap();
    let limits = Limits::default();
    super::check(&Input {
        path: Path::new("src/lib.rs"),
        source,
        ast: &ast,
        limits: &limits,
    })
}
