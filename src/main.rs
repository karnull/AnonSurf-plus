//! Entry point for Anonsurf+: reads the command line, prints the help
//! or the version, and otherwise runs the program.
//!
//! Copyright (c) 2026, Apache-2.0 licence

use std::env;
use std::process::ExitCode;

const NAME: &str = env!("CARGO_PKG_NAME");

/// The version the Makefile passes in, or Cargo's 0.0.0 for a plain `cargo build`.
const VERSION: &str = match option_env!("PROJECT_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};

/// What the command line asks for.
#[derive(Debug, PartialEq)]
enum Request {
    Help,
    Version,
    Run(Vec<String>),
    UnknownOption(String),
}

fn main() -> ExitCode {
    match parse(env::args().skip(1).collect()) {
        Request::Help => {
            println!("{}", help());
            ExitCode::SUCCESS
        }
        Request::Version => {
            println!("{NAME} {VERSION}");
            ExitCode::SUCCESS
        }
        Request::Run(arguments) => run(&arguments),
        Request::UnknownOption(option) => {
            eprintln!("unknown option: {option}");
            eprintln!("{}", help());
            ExitCode::FAILURE
        }
    }
}

/// Works out the request from the arguments, program name excluded.
fn parse(arguments: Vec<String>) -> Request {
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

fn help() -> String {
    format!(
        "Usage: {NAME} [option] [argument...]\n\
         \n\
         Options:\n  \
         -h, --help       show this help and exit\n  \
         -v, --version    show the version and exit"
    )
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
}
