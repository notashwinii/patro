use std::{
    env,
    path::Path,
    process::{Command, Output},
};

const WAYBAR_CONFIG: &str = include_str!("../integrations/waybar.jsonc");
const POLYBAR_CONFIG: &str = include_str!("../integrations/polybar.ini");
const I3BLOCKS_CONFIG: &str = include_str!("../integrations/i3blocks.conf");
const TMUX_CONFIG: &str = include_str!("../integrations/tmux.conf");
const SKETCHYBAR_SCRIPT: &str = include_str!("../integrations/sketchybar.sh");

#[test]
fn integration_files_reference_only_portable_patro_commands() {
    let waybar: serde_json::Value =
        serde_json::from_str(WAYBAR_CONFIG).expect("Waybar configuration should be valid JSON");
    let module = &waybar["custom/patro"];
    assert_eq!(module["exec"], "patro status --output waybar");
    assert_eq!(module["return-type"], "json");
    assert_eq!(module["interval"], 60);

    assert!(POLYBAR_CONFIG.contains("exec = patro status"));
    assert!(POLYBAR_CONFIG.contains("interval = 60"));
    assert!(I3BLOCKS_CONFIG.contains("command=patro status"));
    assert!(I3BLOCKS_CONFIG.contains("interval=60"));
    assert!(TMUX_CONFIG.contains("#(patro status)"));
    assert!(SKETCHYBAR_SCRIPT.contains("$(patro status)"));

    for configuration in [
        WAYBAR_CONFIG,
        POLYBAR_CONFIG,
        I3BLOCKS_CONFIG,
        TMUX_CONFIG,
        SKETCHYBAR_SCRIPT,
    ] {
        assert!(!configuration.contains("/home/"));
    }
}

#[test]
fn documented_status_commands_work_from_path() {
    let plain = run_from_path("patro status");
    assert!(plain.status.success());
    assert!(plain.stderr.is_empty());
    let plain_text = String::from_utf8(plain.stdout).expect("plain output should be UTF-8");
    assert_eq!(plain_text.lines().count(), 1);
    assert!(!plain_text.contains('\u{1b}'));

    let waybar = run_from_path("patro status --output waybar");
    assert!(waybar.status.success());
    assert!(waybar.stderr.is_empty());
    let waybar_text = String::from_utf8(waybar.stdout).expect("Waybar output should be UTF-8");
    assert_eq!(waybar_text.lines().count(), 1);
    let payload: serde_json::Value =
        serde_json::from_str(waybar_text.trim_end()).expect("Waybar output should be valid JSON");
    assert_eq!(payload["class"], "patro");
}

#[test]
fn sketchybar_wrapper_has_valid_posix_shell_syntax() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("integrations/sketchybar.sh");
    let output = Command::new("sh")
        .args(["-n", script.to_str().expect("workspace path is UTF-8")])
        .output()
        .expect("POSIX shell should be available on supported platforms");

    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}

fn run_from_path(command: &str) -> Output {
    let binary_directory = Path::new(env!("CARGO_BIN_EXE_patro"))
        .parent()
        .expect("test binary has a parent directory");
    let inherited_path = env::var_os("PATH").unwrap_or_default();
    let path = env::join_paths(
        std::iter::once(binary_directory.to_path_buf()).chain(env::split_paths(&inherited_path)),
    )
    .expect("test PATH entries are valid");

    Command::new("sh")
        .args(["-c", command])
        .env("PATH", path)
        .output()
        .expect("documented command should run from PATH")
}
