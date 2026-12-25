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

        let Some(root_idx) = components
            .iter()
            .rposition(|part| part == "src" || part == "tests")
        else {
            return Self {
                module_path: Vec::new(),
                is_test_path: false,
            };
        };

        let is_test_path = components[root_idx] == "tests";
        let module_path = to_module_path(&components[root_idx + 1..]);

        Self {
            module_path,
            is_test_path,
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
    if path.is_empty() {
        return None;
    }

    let mut idx = 0usize;
    let mut absolute = Vec::new();

    match path[0].as_str() {
        "crate" => {
            idx = 1;
        }
        "super" => {
            absolute = ctx.module_path.clone();
            while idx < path.len() && path[idx] == "super" {
                absolute.pop()?;
                idx += 1;
            }
        }
        "self" => {
            absolute = ctx.module_path.clone();
            while idx < path.len() && path[idx] == "self" {
                idx += 1;
            }
        }
        _ => return None,
    }

    absolute.extend(path[idx..].iter().cloned());
    if absolute.is_empty() {
        return None;
    }

    Some(absolute)
}

#[cfg(test)]
#[path = "context_tests.rs"]
mod tests;
