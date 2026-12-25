// standard crates
use std::fs;

// internal crates
use crate::llvmcov::{files::*, report::SourceFile};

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
    let path = write_source(src.path());
    let run = |covered: &[bool]| function(&path, RUN_LINE, covered);
    let stop = function(&path, STOP_LINE, &[true]);
    let check = function(&path, CHECK_LINE, &[true, true]);
    let cases = [
        ("no functions", vec![], 0, 0),
        ("functions summed", vec![run(&[true, false]), stop], 3, 2),
        ("inline test", vec![run(&[true, false]), check], 2, 1),
        (
            "generic instantiations",
            vec![run(&[true, false, false]), run(&[true, true, false])],
            3,
            2,
        ),
    ];
    for (name, functions, count, covered) in cases {
        let expected = vec![coverage_of(&path, count, covered)];

        let actual = file_coverages(src.path(), &export(&[&path], functions)).unwrap();

        assert_eq!(expected, actual, "{name}");
    }
}

#[test]
fn file_coverages_ignores_non_code_regions() {
    let src = tempdir().unwrap();
    let path = write_source(src.path());
    let mut run = function(&path, RUN_LINE, &[true, true]);
    run.regions[1].is_code = false;

    let actual = file_coverages(src.path(), &export(&[&path], vec![run])).unwrap();

    assert_eq!(vec![coverage_of(&path, 1, 1)], actual);
}

#[test]
fn file_coverages_skips_files_outside_src() {
    let root = tempdir().unwrap();
    let src = root.path().join("src");
    let path = write_source(&src);
    let outside = root.path().join("tests/app.rs");
    let functions = vec![
        function(&path, RUN_LINE, &[true]),
        function(&outside, STOP_LINE, &[true]),
    ];

    let actual = file_coverages(&src, &export(&[&path, &outside], functions)).unwrap();

    assert_eq!(vec![coverage_of(&path, 1, 1)], actual);
}

#[test]
fn file_coverages_fails_when_source_is_unreadable() {
    let src = tempdir().unwrap();
    let missing = src.path().join("missing.rs");

    let result = file_coverages(src.path(), &export(&[&missing], vec![]));

    assert!(result.is_err());
}

fn write_source(src: &Path) -> PathBuf {
    fs::create_dir_all(src).unwrap();
    let path = src.join("app.rs");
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
            is_code: true,
            is_covered,
        })
        .collect();
    Function {
        filenames: vec![filename.to_path_buf()],
        regions,
    }
}

fn coverage_of(filename: &Path, count: u64, covered: u64) -> FileCoverage {
    FileCoverage {
        filename: filename.to_path_buf(),
        regions: Regions { count, covered },
    }
}
