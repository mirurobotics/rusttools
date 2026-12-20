mod commentedcode;
mod config;
mod doclen;
mod docrestate;
mod errfmt;
mod funccomment;
mod funcorder;
mod imports;
mod mutableglobal;
mod namelen;
mod nestdepth;
mod privdoc;
mod rules;
mod straycomment;
mod varname;

// internal crates
use crate::linter::*;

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
