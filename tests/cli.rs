use std::process::{Command, Output};

fn patro_command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_patro"))
}

fn run_command(command: &mut Command) -> Output {
    command
        .output()
        .expect("Patro binary should run in integration tests")
}

#[test]
fn help_is_successful_and_written_to_stdout() {
    let output = run_command(patro_command().arg("--help"));

    assert!(output.status.success());
    assert!(output.stderr.is_empty());

    let stdout = String::from_utf8(output.stdout).expect("help output should be UTF-8");
    assert!(stdout.starts_with("A dual Bikram Sambat and Gregorian calendar"));
    assert!(stdout.contains("Usage: patro"));
}

#[test]
fn version_is_successful_and_written_to_stdout() {
    let output = run_command(patro_command().arg("--version"));

    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(output.stdout, b"patro 0.1.0\n");
}

#[test]
fn invalid_arguments_fail_and_write_diagnostics_to_stderr() {
    let output = run_command(patro_command().arg("--not-an-option"));

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());

    let stderr = String::from_utf8(output.stderr).expect("error output should be UTF-8");
    assert!(stderr.contains("unexpected argument '--not-an-option' found"));
}

#[test]
fn default_command_shows_the_local_dual_date() {
    let output = run_command(&mut patro_command());

    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert!(!output.stdout.is_empty());
}

#[test]
fn today_renders_a_specific_dual_date() {
    let output = run_command(patro_command().args(["today", "--date", "2026-08-13"]));

    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).expect("date output should be UTF-8"),
        "  श्रावण २८, २०८३\n  Shrawan 28, 2083 · Thursday, 13 August 2026\n"
    );
}

#[test]
fn invalid_explicit_date_is_a_runtime_error() {
    let output = run_command(patro_command().args(["today", "--date", "2026-02-30"]));

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .expect("error output should be UTF-8")
            .contains("not a Gregorian date in YYYY-MM-DD form")
    );
}
