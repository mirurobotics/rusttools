mod commentedcode;
mod config;
mod doclen;
mod docrestate;
mod errfmt;
mod funccomment;
mod funcorder;
mod genericname;
mod imports;
mod mapkey;
mod mutableglobal;
mod namelen;
mod nestdepth;
mod privdoc;
mod retvals;
mod rules;
mod straycomment;
mod varname;

// standard crates
use std::fs;

// internal crates
use crate::linter::*;

struct LinterRun {
    exit_code: i32,
    stdout: String,
    stderr: String,
}

fn run_linter(path: Option<&Path>, fix: bool, opts: &LinterOptions) -> LinterRun {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run_with_options(Path::new("."), path, fix, opts, &mut stdout, &mut stderr);
    LinterRun {
        exit_code,
        stdout: String::from_utf8(stdout).unwrap(),
        stderr: String::from_utf8(stderr).unwrap(),
    }
}

fn run_with_options(
    base_dir: &Path,
    path: Option<&Path>,
    fix: bool,
    opts: &LinterOptions,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> i32 {
    let config = match &opts.config {
        Some(file) => Config::from_file(file).unwrap(),
        None => Config::default(),
    };
    let scan = Scan {
        path,
        assert_paths: &opts.assert_paths,
        fix,
    };
    run(base_dir, &scan, &opts.limits, &config, stdout, stderr)
}

fn write_field_asserts_test(dir: &Path) {
    fs::write(
        dir.join("test.rs"),
        r#"
#[test]
fn test_example() {
    let req = get_request();
    assert_eq!(req.call, Call::GetDeployment);
    assert_eq!(req.method, Method::GET);
    assert_eq!(req.path, "/deployments");
    assert_eq!(req.url, "http://mock/deployments");
}
"#,
    )
    .unwrap();
}
