mod config;
mod errfmt;
mod funcorder;
mod imports;
mod namelen;
mod nestdepth;
mod rules;
mod varname;

// internal crates
use crate::linter::*;

// external crates
use clap::Parser as ClapParser;

#[derive(ClapParser)]
struct LinterCli {
    #[command(flatten)]
    linter: LinterOptions,
}

fn linter_options(flags: &[&str]) -> LinterOptions {
    let args = [["lint-imports"].as_slice(), flags].concat();
    LinterCli::parse_from(args).linter
}

fn run_linter(path: Option<&Path>, fix: bool, opts: &LinterOptions) -> (i32, String, String) {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit_code = run(Path::new("."), path, fix, opts, &mut stdout, &mut stderr);
    (
        exit_code,
        String::from_utf8(stdout).unwrap(),
        String::from_utf8(stderr).unwrap(),
    )
}
