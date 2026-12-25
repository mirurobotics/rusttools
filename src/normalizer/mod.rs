mod context;
mod render;
mod resolve;

// standard crates
use std::path::Path;

// internal crates
use crate::normalizer::{
    render::{render_anchor, render_original as render_original_impl},
    resolve::{collect_groups, resolve_statements},
};
use crate::parser::UseStatement;

#[derive(Debug)]
pub struct NormalizationDiagnostic {
    pub line: usize,
    pub kind: &'static str,
    pub message: String,
}

#[derive(Debug)]
pub struct RenderedStatement {
    pub line: usize,
    pub text: String,
}

pub fn diagnostics(file: &Path, uses: &[&UseStatement]) -> Vec<NormalizationDiagnostic> {
    let resolutions = resolve_statements(file, uses);
    let mut diagnostics = Vec::new();

    for resolution in &resolutions {
        if resolution.statement.root_crate == "super" && resolution.entries.is_some() {
            diagnostics.push(NormalizationDiagnostic {
                line: resolution.statement.line,
                kind: "relative-super-import",
                message: "prefer absolute `crate::...` imports over `super::...` in source files"
                    .to_string(),
            });
        }

        let Some(entries) = &resolution.entries else {
            continue;
        };

        if entries.len() > 1 {
            diagnostics.push(NormalizationDiagnostic {
                line: resolution.statement.line,
                kind: "multi-anchor-internal-import",
                message:
                    "split grouped `crate::{...}` imports into one statement per top-level anchor"
                        .to_string(),
            });
        }
    }

    let groups = collect_groups(&resolutions);
    for (anchor, group) in groups {
        if group.lines.len() <= 1 {
            continue;
        }

        for line in group.lines {
            diagnostics.push(NormalizationDiagnostic {
                line,
                kind: "split-internal-imports",
                message: format!("merge `crate::{anchor}` imports into a single grouped use"),
            });
        }
    }

    diagnostics.sort_by_key(|diagnostic| diagnostic.line);
    diagnostics
}

pub fn normalize(file: &Path, uses: &[&UseStatement]) -> Vec<RenderedStatement> {
    let mut rendered = Vec::new();
    let resolutions = resolve_statements(file, uses);
    let groups = collect_groups(&resolutions);

    for resolution in &resolutions {
        if resolution.entries.is_none() {
            rendered.push(RenderedStatement {
                line: resolution.statement.line,
                text: render_original_impl(resolution.statement),
            });
        }
    }

    for (anchor, group) in groups {
        if !group.needs_rewrite && group.lines.len() == 1 {
            let stmt = group.originals[0];
            rendered.push(RenderedStatement {
                line: stmt.line,
                text: render_original_impl(stmt),
            });
            continue;
        }

        rendered.push(RenderedStatement {
            line: group.first_line,
            text: render_anchor(&anchor, &group.tree),
        });
    }

    rendered.sort_by_key(|stmt| stmt.line);
    rendered
}

pub fn render_original(stmt: &UseStatement) -> String {
    render_original_impl(stmt)
}

#[cfg(test)]
mod tests;
