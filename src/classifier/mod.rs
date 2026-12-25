// internal crates
use crate::config::Config;
use crate::parser::UseStatement;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ImportGroup {
    Standard = 0,
    Internal = 1,
    External = 2,
}

impl std::fmt::Display for ImportGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ImportGroup::Standard => write!(f, "standard"),
            ImportGroup::Internal => write!(f, "internal"),
            ImportGroup::External => write!(f, "external"),
        }
    }
}

pub struct Classifier {
    internal_crates: Vec<String>,
}

const STANDARD_CRATES: &[&str] = &["std", "core", "alloc"];
const ALWAYS_INTERNAL: &[&str] = &["crate", "super", "self"];

impl Classifier {
    pub fn new(config: &Config) -> Self {
        Self {
            internal_crates: config.internal_crates.clone(),
        }
    }

    pub fn classify(&self, stmt: &UseStatement) -> ImportGroup {
        let root = stmt.root_crate.as_str();

        if STANDARD_CRATES.contains(&root) {
            return ImportGroup::Standard;
        }

        if ALWAYS_INTERNAL.contains(&root) {
            return ImportGroup::Internal;
        }

        if self.internal_crates.iter().any(|name| name == root) {
            return ImportGroup::Internal;
        }

        ImportGroup::External
    }
}

#[cfg(test)]
mod tests;
