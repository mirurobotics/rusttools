// internal crates
use crate::rules::ALLOW_MARKER;

/// A single `use` statement (possibly spanning multiple lines).
#[derive(Debug, Clone)]
pub struct UseStatement {
    /// Full text including the trailing semicolon and newline(s)
    pub text: String,
    /// 1-based line number where this statement starts
    pub line: usize,
    /// First path segment after `use` (e.g. "std", "crate", "tokio")
    pub root_crate: String,
    /// Full path used for alphabetical sorting (e.g. "crate::app::state::AppState")
    pub sort_key: String,
    /// Any attribute lines preceding this use (e.g. `#[allow(unused_imports)]`)
    pub attrs: Vec<String>,
}

/// An item in the import block.
#[derive(Debug, Clone)]
pub enum ImportBlockItem {
    Comment {
        text: String,
        #[allow(dead_code)] // used for diagnostics and tests
        line: usize,
    },
    Use(UseStatement),
    BlankLine {
        #[allow(dead_code)] // used for diagnostics and tests
        line: usize,
    },
}

/// The parsed import block at the top of a file.
#[derive(Debug)]
pub struct ImportBlock {
    pub items: Vec<ImportBlockItem>,
    /// 1-based line number of the first line IN the import block
    pub start_line: usize,
    /// 1-based line number of the first line AFTER the import block
    pub end_line: usize,
}

impl ImportBlock {
    pub fn use_statements(&self) -> Vec<&UseStatement> {
        self.items
            .iter()
            .filter_map(|item| match item {
                ImportBlockItem::Use(stmt) => Some(stmt),
                _ => None,
            })
            .collect()
    }
}

/// Parse the import block from the top of a Rust source file.
pub fn parse(content: &str) -> ImportBlock {
    let lines: Vec<&str> = content.lines().collect();
    let mut items = Vec::new();
    let mut i = skip_leading_prelude(&lines);
    let start_line = i + 1;

    while let Some(next) = parse_block_item(&lines, i, &mut items) {
        i = next;
    }

    while matches!(items.last(), Some(ImportBlockItem::BlankLine { .. })) {
        items.pop();
    }

    ImportBlock {
        items,
        start_line,
        end_line: i + 1,
    }
}

fn parse_block_item(lines: &[&str], i: usize, items: &mut Vec<ImportBlockItem>) -> Option<usize> {
    let line = *lines.get(i)?;
    let trimmed = line.trim();

    if trimmed.is_empty() {
        items.push(ImportBlockItem::BlankLine { line: i + 1 });
        return Some(i + 1);
    }

    if trimmed.starts_with("//") {
        if !is_group_header_comment(trimmed) {
            return None;
        }
        items.push(ImportBlockItem::Comment {
            text: line.to_string(),
            line: i + 1,
        });
        return Some(i + 1);
    }

    let use_index = find_use_below_attrs(lines, i)?;
    let ParsedUse { stmt, next } = parse_use_statement(lines, i, use_index);
    items.push(ImportBlockItem::Use(stmt));
    Some(next)
}

fn find_use_below_attrs(lines: &[&str], start: usize) -> Option<usize> {
    let is_attr = |line: &&&str| line.trim().starts_with("#[");
    let use_index = start + lines[start..].iter().take_while(is_attr).count();
    let trimmed = lines.get(use_index)?.trim();
    (trimmed.starts_with("use ") || trimmed.starts_with("pub use ")).then_some(use_index)
}

struct ParsedUse {
    stmt: UseStatement,
    next: usize,
}

fn parse_use_statement(lines: &[&str], attrs_start: usize, start: usize) -> ParsedUse {
    let first_line = lines[start];
    let mut text = String::new();
    let mut brace_depth: i32 = 0;
    let mut i = start;

    loop {
        let line = lines[i];
        text.push_str(line);
        text.push('\n');

        brace_depth += brace_delta(line);
        i += 1;

        if line.trim().ends_with(';') && brace_depth <= 0 {
            break;
        }
        if i >= lines.len() {
            break;
        }
    }

    let sort_key = extract_sort_key(first_line);
    let stmt = UseStatement {
        text,
        line: start + 1,
        root_crate: sort_key.split("::").next().unwrap_or("").to_string(),
        sort_key,
        attrs: lines[attrs_start..start]
            .iter()
            .map(|attr| attr.to_string())
            .collect(),
    };
    ParsedUse { stmt, next: i }
}

fn brace_delta(line: &str) -> i32 {
    line.chars()
        .map(|character| match character {
            '{' => 1,
            '}' => -1,
            _ => 0,
        })
        .sum()
}

fn skip_leading_prelude(lines: &[&str]) -> usize {
    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        if trimmed.is_empty() || is_module_declaration(trimmed) || is_allow_marker(trimmed) {
            i += 1;
            continue;
        }
        break;
    }
    i
}

fn is_module_declaration(trimmed: &str) -> bool {
    let Some(stmt) = trimmed.strip_suffix(';') else {
        return false;
    };

    let parts: Vec<&str> = stmt.split_whitespace().collect();
    match parts.as_slice() {
        ["mod", _] => true,
        [visibility, "mod", _] => visibility.starts_with("pub"),
        _ => false,
    }
}

fn is_allow_marker(trimmed: &str) -> bool {
    trimmed.starts_with("//") && trimmed.contains(ALLOW_MARKER)
}

fn is_group_header_comment(trimmed: &str) -> bool {
    let lowered = trimmed.to_lowercase();
    lowered.starts_with("// standard")
        || lowered.starts_with("// internal")
        || lowered.starts_with("// external")
        || lowered.starts_with("// std ")
}

fn extract_sort_key(line: &str) -> String {
    line.trim()
        .trim_start_matches("pub ")
        .trim_start_matches("use ")
        .trim_end_matches(';')
        .trim_end_matches('{')
        .trim_end_matches("::")
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests;
