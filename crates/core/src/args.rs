//! Command-line handling shared by every binary: the help, the version, or
//! the program itself.
//!
//! Copyright (c) 2026, Apache-2.0 licence

use std::env;
use std::process::ExitCode;

/// The version the Makefile passes in, or Cargo's 0.0.0 for a plain `cargo build`.
pub const VERSION: &str = match option_env!("PROJECT_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};

/// What the command line asks for.
#[derive(Debug, PartialEq)]
pub enum Request {
    Help,
    Version,
    Run(Vec<String>),
    UnknownOption(String),
}

/// Answers the help and the version for the binary `name`, and hands every
/// other request to `run`.
pub fn dispatch(name: &str, run: impl FnOnce(&[String]) -> ExitCode) -> ExitCode {
    match parse(env::args().skip(1).collect()) {
        Request::Help => {
            println!("{}", help(name));
            ExitCode::SUCCESS
        }
        Request::Version => {
            println!("{name} {VERSION}");
            ExitCode::SUCCESS
        }
        Request::Run(arguments) => run(&arguments),
        Request::UnknownOption(option) => {
            eprintln!("unknown option: {option}");
            eprintln!("{}", help(name));
            ExitCode::FAILURE
        }
    }
}

/// Works out the request from the arguments, program name excluded.
pub fn parse(arguments: Vec<String>) -> Request {
    let Some(first) = arguments.first() else {
        return Request::Help;
    };
    match first.as_str() {
        "-h" | "--help" => Request::Help,
        "-v" | "--version" => Request::Version,
        option if option.starts_with('-') => Request::UnknownOption(option.to_owned()),
        _ => Request::Run(arguments),
    }
}

pub fn help(name: &str) -> String {
    format!(
        "Usage: {name} [option] [argument...]\n\
         \n\
         Options:\n  \
         -h, --help       show this help and exit\n  \
         -v, --version    show the version and exit"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arguments(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn no_arguments_asks_for_help() {
        assert_eq!(parse(arguments(&[])), Request::Help);
    }

    #[test]
    fn options_are_recognised() {
        assert_eq!(parse(arguments(&["-h"])), Request::Help);
        assert_eq!(parse(arguments(&["--help"])), Request::Help);
        assert_eq!(parse(arguments(&["-v"])), Request::Version);
        assert_eq!(parse(arguments(&["--version"])), Request::Version);
    }

    #[test]
    fn unknown_option_is_reported() {
        assert_eq!(
            parse(arguments(&["--no-such-option"])),
            Request::UnknownOption("--no-such-option".to_owned())
        );
    }

    #[test]
    fn other_arguments_go_to_the_program() {
        assert_eq!(
            parse(arguments(&["one", "-two"])),
            Request::Run(arguments(&["one", "-two"]))
        );
    }

    #[test]
    fn help_names_the_binary() {
        assert!(help("surfer").starts_with("Usage: surfer "));
    }
}
