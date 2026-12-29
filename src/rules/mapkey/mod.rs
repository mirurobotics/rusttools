// standard crates
use std::path::Path;

// internal crates
use crate::rules::{is_allowed_on_line_or_previous, Diagnostic, Input};

// external crates
use syn::visit::Visit;

pub const NAME: &str = "mapkey";
const MAPS: &[&str] = &["HashMap", "BTreeMap"];
const BUILT_INS: &[&str] = &[
    "String", "str", "char", "bool", "isize", "usize", "i8", "i16", "i32", "i64", "i128", "u8",
    "u16", "u32", "u64", "u128", "f32", "f64",
];
const HINT: &str = "name the key type, such as `type DeviceID = String`";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let mut visitor = MapVisitor {
        path: input.path,
        lines: input.source.lines().collect(),
        diagnostics: Vec::new(),
    };
    visitor.visit_file(input.ast);
    visitor.diagnostics
}

struct MapVisitor<'a> {
    path: &'a Path,
    lines: Vec<&'a str>,
    diagnostics: Vec<Diagnostic>,
}

impl<'ast> Visit<'ast> for MapVisitor<'_> {
    fn visit_path_segment(&mut self, node: &'ast syn::PathSegment) {
        self.check_segment(node);
        syn::visit::visit_path_segment(self, node);
    }
}

impl MapVisitor<'_> {
    fn check_segment(&mut self, segment: &syn::PathSegment) {
        let Some(key) = map_key(segment).and_then(built_in_name) else {
            return;
        };
        let line = segment.ident.span().start().line;
        if is_allowed_on_line_or_previous(&self.lines, line, NAME) {
            return;
        }
        self.diagnostics.push(Diagnostic {
            file: self.path.to_path_buf(),
            line,
            kind: NAME,
            message: format!("`{}` is keyed by a plain `{key}`; {HINT}", segment.ident),
        });
    }
}

fn map_key(segment: &syn::PathSegment) -> Option<&syn::Type> {
    if !MAPS.iter().any(|map| segment.ident == map) {
        return None;
    }
    let syn::PathArguments::AngleBracketed(generics) = &segment.arguments else {
        return None;
    };
    generics.args.iter().find_map(|argument| match argument {
        syn::GenericArgument::Type(key) => Some(key),
        _ => None,
    })
}

fn built_in_name(key: &syn::Type) -> Option<&syn::Ident> {
    match key {
        syn::Type::Reference(reference) => built_in_name(&reference.elem),
        syn::Type::Path(node) => {
            let name = &node.path.segments.last()?.ident;
            let is_built_in = BUILT_INS.iter().any(|built_in| name == built_in);
            is_built_in.then_some(name)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
