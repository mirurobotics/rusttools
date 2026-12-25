// internal crates
use crate::normalizer::resolve::ImportNode;
use crate::parser::UseStatement;

pub(crate) fn render_anchor(anchor: &str, tree: &ImportNode) -> String {
    if tree.self_import && tree.renames.is_empty() && !tree.glob && tree.children.is_empty() {
        return format!("use crate::{anchor};\n");
    }

    if !tree.self_import && tree.renames.len() == 1 && !tree.glob && tree.children.is_empty() {
        let alias = tree.renames.iter().next().unwrap_or(&String::new()).clone();
        return format!("use crate::{anchor} as {alias};\n");
    }

    if !tree.self_import && tree.renames.is_empty() && tree.glob && tree.children.is_empty() {
        return format!("use crate::{anchor}::*;\n");
    }

    if let Some(entry) = render_only_child(tree) {
        return format!("use crate::{anchor}::{entry};\n");
    }

    format!(
        "use crate::{anchor}::{{{}}};\n",
        render_group_parts(tree).join(", ")
    )
}

pub(crate) fn render_original(stmt: &UseStatement) -> String {
    let mut rendered = String::new();
    for attr in &stmt.attrs {
        rendered.push_str(attr);
        rendered.push('\n');
    }
    rendered.push_str(&stmt.text);
    rendered
}

fn render_group_parts(tree: &ImportNode) -> Vec<String> {
    let mut parts = Vec::new();

    if tree.self_import {
        parts.push("self".to_string());
    }
    for alias in &tree.renames {
        parts.push(format!("self as {alias}"));
    }
    if tree.glob {
        parts.push("*".to_string());
    }

    for (segment, child) in &tree.children {
        parts.extend(render_child_entries(segment, child));
    }

    parts
}

fn render_child_entries(segment: &str, node: &ImportNode) -> Vec<String> {
    if node.children.is_empty() && !node.glob {
        let mut parts = Vec::new();
        if node.self_import {
            parts.push(segment.to_string());
        }
        for alias in &node.renames {
            parts.push(format!("{segment} as {alias}"));
        }
        if !parts.is_empty() {
            return parts;
        }
    }

    if !node.self_import && node.renames.is_empty() && node.glob && node.children.is_empty() {
        return vec![format!("{segment}::*")];
    }

    if let Some(entry) = render_only_child(node) {
        return vec![format!("{segment}::{entry}")];
    }

    let parts = render_group_parts(node);
    vec![format!("{segment}::{{{}}}", parts.join(", "))]
}

fn render_only_child(node: &ImportNode) -> Option<String> {
    match render_group_parts(node).as_slice() {
        [part] if !node.children.is_empty() => Some(part.clone()),
        _ => None,
    }
}

#[cfg(test)]
#[path = "render_tests.rs"]
mod tests;
