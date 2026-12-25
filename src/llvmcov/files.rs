// standard crates
use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

// internal crates
use crate::llvmcov::{testonly::test_only_lines, Export, Function, Position, Region};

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
    export
        .files
        .iter()
        .map(|file| file.filename.as_path())
        .filter(|filename| filename.starts_with(src))
        .map(|filename| file_coverage(filename, &export.functions))
        .collect()
}

fn file_coverage(filename: &Path, functions: &[Function]) -> Result<FileCoverage, String> {
    let source = std::fs::read_to_string(filename)
        .map_err(|error| format!("could not read {}: {error}", filename.display()))?;
    let excluded = test_only_lines(&source)
        .map_err(|error| format!("could not parse {}: {error}", filename.display()))?;
    let own_functions = functions.iter().filter(|function| {
        function
            .filenames
            .first()
            .is_some_and(|main| main == filename)
    });
    Ok(FileCoverage {
        filename: filename.to_path_buf(),
        regions: regions_outside(&excluded, own_functions),
    })
}

fn regions_outside<'a>(
    excluded: &[RangeInclusive<u64>],
    functions: impl Iterator<Item = &'a Function>,
) -> Regions {
    let mut by_start: BTreeMap<Position, Regions> = BTreeMap::new();
    for function in functions {
        let Some(start) = function.regions.first().map(|region| region.start) else {
            continue;
        };
        if excluded.iter().any(|lines| lines.contains(&start.line)) {
            continue;
        }
        let instantiation = count_regions(&function.regions);
        let merged = by_start.entry(start).or_default();
        merged.count = merged.count.max(instantiation.count);
        merged.covered = merged.covered.max(instantiation.covered);
    }
    Regions {
        count: by_start.values().map(|regions| regions.count).sum(),
        covered: by_start.values().map(|regions| regions.covered).sum(),
    }
}

fn count_regions(regions: &[Region]) -> Regions {
    Regions {
        count: regions.len() as u64,
        covered: regions.iter().filter(|region| region.is_covered).count() as u64,
    }
}

#[cfg(test)]
mod tests {
    // standard crates
    use std::fs;

    // internal crates
    use super::*;
    use crate::llvmcov::SourceFile;

    // external crates
    use tempfile::tempdir;

    const SOURCE: &str = "\
fn run() {}
fn stop() {}

#[cfg(test)]
mod tests {
    fn check() {}
}
";
    const RUN_LINE: u64 = 1;
    const STOP_LINE: u64 = 2;
    const CHECK_LINE: u64 = 6;

    #[test]
    fn file_coverages_counts_regions_outside_test_code() {
        let src = tempdir().unwrap();
        let path = write_source(src.path(), "app.rs");
        let run = |covered: &[bool]| function(&path, RUN_LINE, covered);
        let stop = function(&path, STOP_LINE, &[true]);
        let check = function(&path, CHECK_LINE, &[true, true]);
        let cases = [
            ("no functions", vec![], 0, 0),
            ("functions summed", vec![run(&[true, false]), stop], 3, 2),
            ("inline test", vec![run(&[true, false]), check], 2, 1),
            (
                "generic instantiations",
                vec![
                    run(&[true, false, false]),
                    run(&[true, true, false]),
                    run(&[true, false, false]),
                ],
                3,
                2,
            ),
        ];
        for (name, functions, count, covered) in cases {
            let expected = vec![FileCoverage {
                filename: path.clone(),
                regions: Regions { count, covered },
            }];

            let actual = file_coverages(src.path(), &export(&[&path], functions)).unwrap();

            assert_eq!(expected, actual, "{name}");
        }
    }

    #[test]
    fn file_coverages_matches_functions_to_files_in_src() {
        let src = tempdir().unwrap();
        let app = write_source(src.path(), "app.rs");
        let cli = write_source(src.path(), "cli.rs");
        let outside = Path::new("/missing/build.rs");
        let mut run = function(&app, RUN_LINE, &[true]);
        run.filenames.push(cli.clone());
        let functions = vec![run, function(&cli, STOP_LINE, &[true, false])];
        let export = export(&[&app, &cli, outside], functions);

        let files = file_coverages(src.path(), &export).unwrap();

        let counts: Vec<u64> = files.iter().map(|file| file.regions.count).collect();
        assert_eq!(vec![1, 2], counts);
    }

    #[test]
    fn file_coverages_fails_when_source_is_unreadable() {
        let src = tempdir().unwrap();
        let missing = src.path().join("missing.rs");

        let result = file_coverages(src.path(), &export(&[&missing], vec![]));

        assert!(result.is_err());
    }

    fn write_source(src: &Path, name: &str) -> PathBuf {
        let path = src.join(name);
        fs::write(&path, SOURCE).unwrap();
        path
    }

    fn export(filenames: &[&Path], functions: Vec<Function>) -> Export {
        let files = filenames
            .iter()
            .map(|filename| SourceFile {
                filename: filename.to_path_buf(),
            })
            .collect();
        Export { files, functions }
    }

    fn function(filename: &Path, line: u64, covered: &[bool]) -> Function {
        let regions = covered
            .iter()
            .map(|&is_covered| Region {
                start: Position { line, column: 1 },
                is_covered,
            })
            .collect();
        Function {
            filenames: vec![filename.to_path_buf()],
            regions,
        }
    }
}
