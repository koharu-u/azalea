#![cfg(target_os = "linux")]

use std::process::Command;

fn without_display() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_azalea"));
    command
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET");
    command
}

fn assert_startup_failure(command: &mut Command) {
    let output = command.output().expect("failed to execute Azalea");
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert_eq!(output.status.code(), Some(1), "{stderr}");
    let diagnostic = stderr
        .strip_prefix("Azalea could not run.\n")
        .expect("missing startup error message");
    assert!(
        !diagnostic.trim().is_empty(),
        "missing framework diagnostic"
    );
}

#[test]
fn reports_failure_without_a_display_session() {
    assert_startup_failure(&mut without_display());
}

#[test]
fn reports_failure_when_the_wayland_socket_cannot_be_opened() {
    // A socket path under /dev/null cannot resolve to a listening compositor.
    assert_startup_failure(without_display().env("WAYLAND_DISPLAY", "/dev/null/azalea-wayland"));
}
