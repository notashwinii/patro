use std::process::{Command, Output};

use unicode_width::UnicodeWidthStr;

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
fn default_command_renders_the_current_dual_month() {
    let output = run_command(&mut patro_command());

    assert!(output.status.success());
    assert!(output.stderr.is_empty());

    let stdout = String::from_utf8(output.stdout).expect("calendar output should be UTF-8");
    assert!(stdout.contains("SUN"));
    assert!(stdout.contains('─'));
    assert!(stdout.lines().count() >= 10);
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
fn status_emits_one_ansi_free_plain_text_line() {
    let output = run_command(patro_command().args(["--color", "always", "status"]));

    assert!(output.status.success());
    assert!(output.stderr.is_empty());

    let stdout = String::from_utf8(output.stdout).expect("status output should be UTF-8");
    assert!(stdout.ends_with('\n'));
    assert_eq!(stdout.lines().count(), 1);
    assert!(stdout.contains('·'));
    assert!(!stdout.contains('\u{1b}'));
}

#[test]
fn explicit_text_status_uses_the_plain_protocol() {
    let output = run_command(patro_command().args(["status", "--output", "text"]));

    assert!(output.status.success());
    assert!(output.stderr.is_empty());

    let stdout = String::from_utf8(output.stdout).expect("status output should be UTF-8");
    assert!(stdout.ends_with('\n'));
    assert_eq!(stdout.lines().count(), 1);
    assert!(stdout.contains('·'));
    assert!(!stdout.contains('\u{1b}'));
}

#[test]
fn status_waybar_emits_one_valid_json_object() {
    let output = run_command(patro_command().args(["status", "--output", "waybar"]));

    assert!(output.status.success());
    assert!(output.stderr.is_empty());

    let stdout = String::from_utf8(output.stdout).expect("Waybar output should be UTF-8");
    assert!(stdout.ends_with('\n'));
    assert_eq!(stdout.lines().count(), 1);
    assert!(stdout.starts_with("{\"text\":"));

    let payload: serde_json::Value =
        serde_json::from_str(stdout.trim_end()).expect("Waybar output should be valid JSON");
    let object = payload
        .as_object()
        .expect("Waybar payload should be an object");
    assert_eq!(object.len(), 3);
    assert_eq!(object["class"], "patro");
    assert!(
        object["text"]
            .as_str()
            .is_some_and(|text| text.contains('·'))
    );
    assert!(
        object["tooltip"]
            .as_str()
            .is_some_and(|tooltip| tooltip.contains('\n'))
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

#[test]
fn calendar_renders_a_requested_bs_month() {
    let output = run_command(patro_command().args(["cal", "2083", "4", "--today", "2026-08-13"]));

    assert!(output.status.success());
    assert!(output.stderr.is_empty());

    let stdout = String::from_utf8(output.stdout).expect("calendar output should be UTF-8");
    assert!(stdout.starts_with("  श्रावण २०८३ · Shrawan 2083\n  Jul 17–Aug 16, 2026\n\n"));
    assert!(stdout.contains("●२८"));
    assert!(stdout.contains("Aug 13"));
}

#[test]
fn compact_calendar_uses_gregorian_day_numbers() {
    let output = run_command(patro_command().args([
        "cal",
        "2083",
        "4",
        "--compact",
        "--today",
        "2026-08-13",
    ]));

    assert!(output.status.success());
    assert!(output.stderr.is_empty());

    let stdout = String::from_utf8(output.stdout).expect("calendar output should be UTF-8");
    assert!(stdout.contains("●२८"));
    assert!(!stdout.contains("Aug 13"));
}

#[test]
fn calendar_handles_a_gregorian_year_transition() {
    let output = run_command(patro_command().args(["cal", "2081", "9", "--today", "2025-01-01"]));

    assert!(output.status.success());
    assert!(output.stderr.is_empty());

    let stdout = String::from_utf8(output.stdout).expect("calendar output should be UTF-8");
    assert!(stdout.contains("Dec 16, 2024–Jan 13, 2025"));
    assert!(stdout.contains("●१७"));
}

#[test]
fn calendar_requires_both_year_and_month_when_either_is_specified() {
    let output = run_command(patro_command().args(["cal", "2083"]));

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .expect("error output should be UTF-8")
            .contains("provide both BS_YEAR and BS_MONTH, or neither")
    );
}

#[test]
fn calendar_chooses_compact_layout_for_a_constrained_width() {
    let output = run_command(patro_command().args([
        "cal",
        "2083",
        "4",
        "--width",
        "70",
        "--today",
        "2026-08-13",
    ]));

    assert!(output.status.success());
    assert!(output.stderr.is_empty());

    let stdout = String::from_utf8(output.stdout).expect("calendar output should be UTF-8");
    assert!(stdout.contains("●२८"));
    assert!(!stdout.contains("Aug 13"));
}

#[test]
fn calendar_never_exceeds_an_explicit_supported_width() {
    for width in [45, 49, 50, 56, 57, 63, 64, 70, 71, 80] {
        let width_argument = width.to_string();
        let output = run_command(patro_command().args([
            "--color",
            "never",
            "cal",
            "2083",
            "4",
            "--today",
            "2026-08-13",
            "--width",
            &width_argument,
        ]));

        assert!(output.status.success(), "calendar should fit width {width}");
        assert!(output.stderr.is_empty());

        let stdout = String::from_utf8(output.stdout).expect("calendar output should be UTF-8");
        let line_widths = stdout
            .lines()
            .map(UnicodeWidthStr::width)
            .collect::<Vec<_>>();
        assert!(
            line_widths.iter().all(|&line_width| line_width <= width),
            "requested width {width}, line widths: {line_widths:?}"
        );

        if width < 71 {
            assert!(!stdout.contains("Aug 13"));
        } else {
            assert!(stdout.contains("Aug 13"));
        }
    }
}

#[test]
fn interactive_calendar_requires_terminal_input_and_output() {
    let output = run_command(patro_command().args(["cal", "--interactive"]));

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .expect("error output should be UTF-8")
            .contains("--interactive requires both stdin and stdout to be terminals")
    );
}

#[test]
fn interactive_calendar_rejects_a_fixed_width_override() {
    let output = run_command(patro_command().args(["cal", "--interactive", "--width", "70"]));

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .expect("error output should be UTF-8")
            .contains("--width cannot be used with --interactive")
    );
}

#[test]
fn calendar_rejects_a_terminal_that_is_too_narrow() {
    let output = run_command(patro_command().args(["cal", "2083", "4", "--width", "44"]));

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .expect("error output should be UTF-8")
            .contains("requires at least 45 columns")
    );
}

#[test]
fn explicit_color_policy_controls_ansi_sequences() {
    let always = run_command(patro_command().args([
        "--color",
        "always",
        "cal",
        "2083",
        "4",
        "--today",
        "2026-08-13",
    ]));
    let never = run_command(patro_command().args([
        "--color",
        "never",
        "cal",
        "2083",
        "4",
        "--today",
        "2026-08-13",
    ]));

    assert!(always.status.success());
    assert!(never.status.success());
    assert!(always.stderr.is_empty());
    assert!(never.stderr.is_empty());
    assert!(always.stdout.contains(&0x1b));
    assert!(!never.stdout.contains(&0x1b));
}

#[test]
fn latin_digits_keep_nepali_month_names_and_use_latin_bs_numbers() {
    let output = run_command(patro_command().args([
        "--digits",
        "latin",
        "cal",
        "2083",
        "4",
        "--today",
        "2026-08-13",
    ]));

    assert!(output.status.success());
    assert!(output.stderr.is_empty());

    let stdout = String::from_utf8(output.stdout).expect("calendar output should be UTF-8");
    assert!(stdout.starts_with("  श्रावण 2083 · Shrawan 2083\n"));
    assert!(stdout.contains("●28"));
    assert!(!stdout.contains("●२८"));
}
