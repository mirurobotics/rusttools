// standard crates
use std::path::PathBuf;

// external crates
use serde::Deserialize;

const CODE_REGION_KIND: u64 = 0;

pub fn parse_report(json: &[u8]) -> Result<Export, String> {
    let report: Report = serde_json::from_slice(json)
        .map_err(|error| format!("could not parse cargo llvm-cov output: {error}"))?;
    report
        .data
        .into_iter()
        .next()
        .ok_or_else(|| "cargo llvm-cov output has no coverage data".to_string())
}

#[derive(Deserialize)]
struct Report {
    data: Vec<Export>,
}

#[derive(Debug, PartialEq, Deserialize)]
pub struct Export {
    pub files: Vec<SourceFile>,
    pub functions: Vec<Function>,
}

#[derive(Debug, PartialEq, Deserialize)]
pub struct SourceFile {
    pub filename: PathBuf,
}

#[derive(Debug, PartialEq, Deserialize)]
pub struct Function {
    pub filenames: Vec<PathBuf>,
    pub regions: Vec<Region>,
}

#[derive(Debug, PartialEq, Deserialize)]
#[serde(from = "[u64; 8]")]
pub struct Region {
    pub start: Position,
    pub is_code: bool,
    pub is_covered: bool,
}

impl From<[u64; 8]> for Region {
    fn from(fields: [u64; 8]) -> Self {
        let [line, column, _, _, execution_count, _, _, kind] = fields;
        Self {
            start: Position { line, column },
            is_code: kind == CODE_REGION_KIND,
            is_covered: execution_count > 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    pub line: u64,
    pub column: u64,
}
