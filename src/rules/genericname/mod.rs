// standard crates
use std::path::Path;

// internal crates
use crate::rules::{is_allowed_on_line_or_previous, Diagnostic, Input};

// external crates
use syn::visit::Visit;

pub const NAME: &str = "genericname";
const GENERIC_NAMES: &[&str] = &["util", "utils", "helper", "helpers", "common", "misc"];
const HINT: &str = "name it for what it holds";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let mut visitor = NameVisitor {
        path: input.path,
        lines: input.source.lines().collect(),
        diagnostics: Vec::new(),
    };
    if let Some(name) = package_name(input.path) {
        visitor.check_name("package", &name, 1);
    }
    visitor.visit_file(input.ast);
    visitor.diagnostics
}

fn package_name(path: &Path) -> Option<String> {
    let package_dir = path.ancestors().nth(2)?;
    if !is_package_reported_at(path) {
        return None;
    }
    let content = std::fs::read_to_string(package_dir.join("Cargo.toml")).ok()?;
    let manifest: toml::Table = toml::from_str(&content).ok()?;
    let name = manifest.get("package")?.get("name")?.as_str()?;
    Some(name.to_string())
}

fn is_package_reported_at(path: &Path) -> bool {
    path.ends_with("src/lib.rs")
        || (path.ends_with("src/main.rs") && !path.with_file_name("lib.rs").exists())
}

struct NameVisitor<'a> {
    path: &'a Path,
    lines: Vec<&'a str>,
    diagnostics: Vec<Diagnostic>,
}

impl<'ast> Visit<'ast> for NameVisitor<'_> {
    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        let line = node.ident.span().start().line;
        self.check_name("module", &node.ident.to_string(), line);
        syn::visit::visit_item_mod(self, node);
    }
}

impl NameVisitor<'_> {
    fn check_name(&mut self, target: &str, name: &str, line: usize) {
        if !GENERIC_NAMES.contains(&name)
            || is_allowed_on_line_or_previous(&self.lines, line, NAME)
        {
            return;
        }
        self.diagnostics.push(Diagnostic {
            file: self.path.to_path_buf(),
            line,
            kind: NAME,
            message: format!("{target} name `{name}` is generic; {HINT}"),
        });
    }
}

#[cfg(test)]
mod tests;
