// standard crates
use std::ffi::OsStr;
use std::fs;

// internal crates
use crate::llvmcov::{
    report::{Function, Position, Region, SourceFile},
    *,
};

// external crates
use tempfile::tempdir;

const REPORT: &str = r#"{
  "data": [
    {
      "files": [
        {
          "filename": "/repo/src/app/mod.rs",
          "summary": {
            "regions": { "count": 2, "covered": 1, "notcovered": 1, "percent": 50.0 }
          }
        }
      ],
      "functions": [
        {
          "name": "app::run",
          "count": 7,
          "filenames": ["/repo/src/app/mod.rs"],
          "regions": [
            [3, 5, 9, 2, 7, 0, 0, 0],
            [4, 8, 4, 12, 0, 0, 0, 0],
            [5, 1, 5, 6, 7, 0, 0, 3]
          ]
        }
      ],
      "totals": {}
    }
  ],
  "type": "llvm.coverage.json.export",
  "version": "2.0.1"
}"#;

#[test]
fn measure_fails_when_cargo_llvm_cov_fails() {
    let root = tempdir().unwrap();

    let error = measure(root.path(), &[]).unwrap_err();

    assert!(error.contains("cargo llvm-cov failed"), "{error}");
}

#[test]
fn llvm_cov_command_appends_llvm_cov_args() {
    let root = Path::new("repo");
    let manifest = root.join("Cargo.toml");
    let head = ["llvm-cov", "--json", "--manifest-path"].map(OsStr::new);
    let cases: [(&str, &[&str]); 2] = [
        ("no args", &[]),
        ("test args", &["--package", "app", "--", "--skip", "foo"]),
    ];
    for (name, llvm_cov_args) in cases {
        let llvm_cov_args: Vec<String> = llvm_cov_args.iter().map(|arg| arg.to_string()).collect();
        let mut args = [head.as_slice(), &[manifest.as_os_str()]].concat();
        args.extend(llvm_cov_args.iter().map(OsStr::new));

        let command = llvm_cov_command(root, &llvm_cov_args);

        let actual = (
            command.get_program(),
            command.get_args().collect::<Vec<_>>(),
            command.get_current_dir(),
        );
        assert_eq!((OsStr::new("cargo"), args, Some(root)), actual, "{name}");
    }
}

#[test]
fn parse_report_reads_files_and_functions() {
    let filename = PathBuf::from("/repo/src/app/mod.rs");
    let expected = Export {
        files: vec![SourceFile {
            filename: filename.clone(),
        }],
        functions: vec![Function {
            filenames: vec![filename],
            regions: vec![
                region(3, 5, true, true),
                region(4, 8, true, false),
                region(5, 1, false, true),
            ],
        }],
    };

    assert_eq!(expected, parse_report(REPORT.as_bytes()).unwrap());
}

#[test]
fn parse_report_fails_on_invalid_json() {
    assert!(parse_report(b"not json").is_err());
}

#[test]
fn parse_report_fails_without_coverage_data() {
    assert!(parse_report(br#"{"data": []}"#).is_err());
}

#[test]
fn module_coverages_reports_each_measured_dir() {
    let root = tempdir().unwrap();
    let src = root.path().join("src");
    write_covgate(&src, "0\n");
    write_covgate(&src.join("app"), "90\n");
    let files = [
        file(src.join("main.rs"), 4, 4),
        file(src.join("app/mod.rs"), 3, 2),
        file(src.join("app/nested/mod.rs"), 3, 1),
    ];
    let expected = vec![
        ModuleCoverage {
            name: "src".to_string(),
            covgate_file: src.join(".covgate"),
            threshold: Some(0.0),
            coverage: 100.0,
        },
        ModuleCoverage {
            name: "app".to_string(),
            covgate_file: src.join("app/.covgate"),
            threshold: Some(90.0),
            coverage: 66.66,
        },
        ModuleCoverage {
            name: "app/nested".to_string(),
            covgate_file: src.join("app/nested/.covgate"),
            threshold: None,
            coverage: 33.33,
        },
    ];

    assert_eq!(expected, module_coverages(&src, &files).unwrap());
}

#[test]
fn module_coverages_ignores_covgate_without_files() {
    let root = tempdir().unwrap();
    let src = root.path().join("src");
    write_covgate(&src.join("docs"), "90\n");
    let expected = vec![ModuleCoverage {
        name: "src".to_string(),
        covgate_file: src.join(".covgate"),
        threshold: None,
        coverage: 100.0,
    }];

    let files = [file(src.join("main.rs"), 4, 4)];

    assert_eq!(expected, module_coverages(&src, &files).unwrap());
}

#[test]
fn module_coverages_fails_without_measured_files() {
    let root = tempdir().unwrap();

    assert!(module_coverages(&root.path().join("src"), &[]).is_err());
}

#[test]
fn module_coverages_fails_on_invalid_threshold() {
    let root = tempdir().unwrap();
    let src = root.path().join("src");
    write_covgate(&src, "abc\n");
    let files = [file(src.join("main.rs"), 4, 4)];

    assert!(module_coverages(&src, &files).is_err());
}

#[test]
fn coverage_by_dir_sums_own_files() {
    let cases = [
        (
            "floor",
            vec![file("/src/a.rs", 3, 2)],
            vec![("/src", 66.66)],
        ),
        (
            "exact",
            vec![file("/src/app/a.rs", 100, 29)],
            vec![("/src/app", 29.0)],
        ),
        (
            "own files only",
            vec![
                file("/src/app/a.rs", 4, 3),
                file("/src/app/b.rs", 4, 0),
                file("/src/app/sub/c.rs", 3, 1),
            ],
            vec![("/src/app", 37.5), ("/src/app/sub", 33.33)],
        ),
        ("no regions", vec![file("/src/app/mod.rs", 0, 0)], vec![]),
    ];
    let src = Path::new("/src");
    for (name, files, expected) in cases {
        let expected: BTreeMap<PathBuf, f64> = expected
            .into_iter()
            .map(|(dir, percent)| (PathBuf::from(dir), percent))
            .collect();
        assert_eq!(expected, coverage_by_dir(src, &files), "{name}");
    }
}

#[test]
fn display_name_is_path_relative_to_src() {
    let src = Path::new("/src");
    let cases = [
        ("src itself", "/src", "src"),
        ("module", "/src/app", "app"),
        ("nested", "/src/rules/funclen", "rules/funclen"),
    ];
    for (name, dir, expected) in cases {
        assert_eq!(expected, display_name(src, Path::new(dir)), "{name}");
    }
}

#[test]
fn read_threshold_parses_first_line() {
    let dir = tempdir().unwrap();
    let cases = [
        ("minimum", "93.33\n", 93.33),
        ("maximum", "100\n", 100.0),
        ("zero", "0\n", 0.0),
        ("padded", "  85 \nignored\n", 85.0),
    ];
    for (name, content, expected) in cases {
        let covgate_file = write_covgate(dir.path(), content);
        let threshold = read_threshold(&covgate_file).unwrap();
        assert_eq!(Some(expected), threshold, "{name}");
    }
}

#[test]
fn read_threshold_fails_on_invalid_content() {
    let dir = tempdir().unwrap();
    for content in ["abc\n", "", "NaN\n", "inf\n", "-1\n", "100.01\n"] {
        let covgate_file = write_covgate(dir.path(), content);
        assert!(read_threshold(&covgate_file).is_err(), "{content:?}");
    }
}

#[test]
fn read_threshold_returns_none_without_file() {
    let dir = tempdir().unwrap();
    let covgate_file = dir.path().join(".covgate");

    assert_eq!(None, read_threshold(&covgate_file).unwrap());
}

#[test]
fn read_threshold_fails_when_covgate_is_unreadable() {
    let dir = tempdir().unwrap();
    let covgate_file = dir.path().join(".covgate");
    fs::create_dir(&covgate_file).unwrap();

    assert!(read_threshold(&covgate_file).is_err());
}

#[test]
fn write_threshold_writes_minimum_line() {
    let dir = tempdir().unwrap();
    let covgate_file = dir.path().join(".covgate");

    write_threshold(&covgate_file, 95.5).unwrap();

    assert_eq!("95.5\n", fs::read_to_string(&covgate_file).unwrap());
}

#[test]
fn write_threshold_fails_when_directory_is_missing() {
    let dir = tempdir().unwrap();
    let covgate_file = dir.path().join("missing/.covgate");

    assert!(write_threshold(&covgate_file, 95.5).is_err());
}

fn region(line: u64, column: u64, is_code: bool, is_covered: bool) -> Region {
    Region {
        start: Position { line, column },
        is_code,
        is_covered,
    }
}

fn file(filename: impl Into<PathBuf>, count: u64, covered: u64) -> FileCoverage {
    FileCoverage {
        filename: filename.into(),
        regions: Regions { count, covered },
    }
}

fn write_covgate(dir: &Path, content: &str) -> PathBuf {
    fs::create_dir_all(dir).unwrap();
    let covgate_file = dir.join(".covgate");
    fs::write(&covgate_file, content).unwrap();
    covgate_file
}
