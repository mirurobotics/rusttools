// standard crates
use std::path::{Component, Path, PathBuf};

#[derive(Debug)]
pub(crate) struct FileContext {
    pub(crate) module_path: Vec<String>,
    pub(crate) is_test_path: bool,
}

impl FileContext {
    pub(crate) fn from_path(file: &Path) -> Self {
        let current_dir = std::env::current_dir().ok();
        Self::from_path_relative_to(current_dir.as_deref(), file)
    }

    pub(crate) fn from_path_relative_to(base_dir: Option<&Path>, file: &Path) -> Self {
        let resolved = resolve_path(base_dir, file);
        Self::from_resolved_path(resolved.as_deref().unwrap_or(file))
    }

    fn from_resolved_path(file: &Path) -> Self {
        let components: Vec<String> = file
            .components()
            .filter_map(|component| match component {
                Component::Normal(value) => value.to_str().map(ToString::to_string),
                _ => None,
            })
            .collect();

        let root_parts = components
            .iter()
            .rposition(|part| part == "src" || part == "tests")
            .and_then(|root_idx| components.get(root_idx..));
        let Some([root, file_parts @ ..]) = root_parts else {
            return Self {
                module_path: Vec::new(),
                is_test_path: false,
            };
        };

        Self {
            module_path: to_module_path(file_parts),
            is_test_path: root == "tests",
        }
    }
}

fn resolve_path(base_dir: Option<&Path>, file: &Path) -> Option<PathBuf> {
    let candidate = if file.is_absolute() {
        file.to_path_buf()
    } else {
        base_dir
            .map(|base| base.join(file))
            .unwrap_or_else(|| file.to_path_buf())
    };

    std::fs::canonicalize(&candidate).ok().or(Some(candidate))
}

fn to_module_path(file_parts: &[String]) -> Vec<String> {
    let mut module_path = file_parts.to_vec();

    let Some(last) = module_path.last().cloned() else {
        return module_path;
    };

    let Some(stem) = last.strip_suffix(".rs") else {
        return module_path;
    };

    match stem {
        "mod" => {
            module_path.pop();
        }
        "lib" | "main" => {
            module_path.clear();
        }
        _ => {
            module_path.pop();
            module_path.push(stem.to_string());
        }
    }

    module_path
}

pub(crate) fn resolve_absolute_path(ctx: &FileContext, path: &[String]) -> Option<Vec<String>> {
    let root = path.first()?;
    let mut root_len = path.iter().take_while(|part| *part == root).count();
    let mut absolute = ctx.module_path.clone();

    match root.as_str() {
        "crate" => {
            root_len = 1;
            absolute.clear();
        }
        "super" => absolute.truncate(absolute.len().checked_sub(root_len)?),
        "self" => {}
        _ => return None,
    }

    absolute.extend(path.iter().skip(root_len).cloned());
    if absolute.is_empty() {
        return None;
    }

    Some(absolute)
}

#[cfg(test)]
#[path = "context_tests.rs"]
mod tests;
