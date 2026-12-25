// standard crates
use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

// internal crates
use crate::llvmcov::report::{Export, Function, Position, Region};
use crate::llvmcov::testonly::test_only_lines;

#[derive(Debug, PartialEq)]
pub struct FileCoverage {
    pub filename: PathBuf,
    pub regions: Regions,
}

#[derive(Debug, Default, PartialEq)]
pub struct Regions {
    pub count: u64,
    pub covered: u64,
}

pub fn file_coverages(src: &Path, export: &Export) -> Result<Vec<FileCoverage>, String> {
    let functions = functions_by_file(&export.functions);
    export
        .files
        .iter()
        .map(|file| file.filename.as_path())
        .filter(|filename| filename.starts_with(src))
        .map(|filename| {
            let functions = functions.get(filename).map_or(&[][..], Vec::as_slice);
            file_coverage(filename, functions)
        })
        .collect()
}

fn functions_by_file(functions: &[Function]) -> BTreeMap<&Path, Vec<&Function>> {
    let mut by_file: BTreeMap<&Path, Vec<&Function>> = BTreeMap::new();
    for function in functions {
        if let Some(filename) = function.filenames.first() {
            by_file.entry(filename).or_default().push(function);
        }
    }
    by_file
}

fn file_coverage(filename: &Path, functions: &[&Function]) -> Result<FileCoverage, String> {
    Ok(FileCoverage {
        filename: filename.to_path_buf(),
        regions: regions_outside(&test_only_lines(filename)?, functions),
    })
}

fn regions_outside(excluded: &[RangeInclusive<u64>], functions: &[&Function]) -> Regions {
    let mut by_start: BTreeMap<Position, Regions> = BTreeMap::new();
    for function in functions {
        let Some(start) = function.regions.first().map(|region| region.start) else {
            continue;
        };
        if excluded.iter().any(|lines| lines.contains(&start.line)) {
            continue;
        }
        let instantiation = count_code_regions(&function.regions);
        let merged = by_start.entry(start).or_default();
        merged.count = merged.count.max(instantiation.count);
        merged.covered = merged.covered.max(instantiation.covered);
    }
    Regions {
        count: by_start.values().map(|regions| regions.count).sum(),
        covered: by_start.values().map(|regions| regions.covered).sum(),
    }
}

fn count_code_regions(regions: &[Region]) -> Regions {
    let code = regions.iter().filter(|region| region.is_code);
    Regions {
        count: code.clone().count() as u64,
        covered: code.filter(|region| region.is_covered).count() as u64,
    }
}

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;
