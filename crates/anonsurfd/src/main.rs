//! Entry point for the Anonsurf+ root daemon. Answers the help and the version; nothing else
//! is implemented yet.
//!
//! Copyright (c) 2026, Apache-2.0 licence

use std::process::ExitCode;

use anonsurf_core::args;

const NAME: &str = env!("CARGO_BIN_NAME");

fn main() -> ExitCode {
    args::dispatch(NAME, |_| {
        eprintln!("{NAME}: not implemented yet");
        ExitCode::FAILURE
    })
}
