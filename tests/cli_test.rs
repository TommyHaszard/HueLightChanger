use std::process::Command;

#[test]
fn test_help_flag() {
    let output = Command::new("cargo")
        .args(["run", "--", "--help"])
        .output()
        .expect("Failed to execute");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("--list"));
    assert!(stdout.contains("--on"));
    assert!(stdout.contains("--off"));
    assert!(stdout.contains("--brightness"));
    assert!(stdout.contains("--color"));
}

#[test]
fn test_no_config_error() {
    let output = Command::new("cargo")
        .args(["run", "--", "--list", "--config", "/nonexistent/path"])
        .output()
        .expect("Failed to execute");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Config not found") || stderr.contains("error"));
    assert!(!output.status.success());
}

#[test]
fn test_version_flag() {
    let output = Command::new("cargo")
        .args(["run", "--", "--version"])
        .output()
        .expect("Failed to execute");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("light_changer") || stdout.contains("0.1.0"));
}
