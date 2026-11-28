//! Checks the command-line interface of the built binary.

use std::process::{Command, Output};

const NAME: &str = env!("CARGO_PKG_NAME");

fn binary(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_anonsurfd"))
        .args(arguments)
        .output()
        .expect("the binary runs")
}

fn stdout(arguments: &[&str]) -> String {
    String::from_utf8(binary(arguments).stdout).expect("output is UTF-8")
}

#[test]
fn version_prints_the_name_and_the_makefile_version() {
    let version = option_env!("PROJECT_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"));
    let expected = format!("{NAME} {version}\n");
    assert_eq!(stdout(&["--version"]), expected);
    assert_eq!(stdout(&["-v"]), expected);
}

#[test]
fn help_prints_the_usage() {
    assert!(stdout(&["--help"]).starts_with("Usage:"));
    assert!(stdout(&[]).starts_with("Usage:"));
}

#[test]
fn unknown_option_exits_non_zero() {
    let output = binary(&["--no-such-option"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("unknown option:"));
}

#[test]
fn running_is_not_implemented_yet() {
    let output = binary(&["start"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).ends_with("not implemented yet\n"));
}
