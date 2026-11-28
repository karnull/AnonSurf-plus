//! Entry point for Anonsurf+: reads the command line, prints the help
//! or the version, and otherwise runs the program.
//!
//! Copyright (c) 2026, Apache-2.0 licence

use std::process::ExitCode;

use anonsurf_core::args;

const NAME: &str = env!("CARGO_BIN_NAME");

fn main() -> ExitCode {
    args::dispatch(NAME, run)
}

/// The program itself, given every argument when the first is not an option.
fn run(arguments: &[String]) -> ExitCode {
    // TODO add code: for now the program prints its name and arguments
    println!("{NAME}");
    for argument in arguments {
        println!("{argument}");
    }
    ExitCode::SUCCESS
}
