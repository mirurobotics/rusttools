mod app;
mod checker;
mod classifier;
mod config;
mod covgate;
mod covratchet;
mod fixer;
mod lint;
mod linter;
mod llvmcov;
mod normalizer;
mod parser;
mod rules;

// standard crates
use std::process;

// internal crates
use crate::app::{run, Cli};

// external crates
use clap::Parser as ClapParser;

fn main() {
    let cli = Cli::parse();
    let mut stdout = std::io::stdout();
    let mut stderr = std::io::stderr();
    let exit_code = run(&cli, &mut stdout, &mut stderr);
    if exit_code != 0 {
        process::exit(exit_code);
    }
}
