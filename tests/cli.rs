use std::process::{Command, Output};

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_azalea"))
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .args(args)
        .output()
        .expect("failed to execute Azalea")
}

#[test]
fn displays_help_and_version_without_initializing_a_window() {
    let help = invoke(&["--help"]);
    assert!(help.status.success());
    assert!(help.stderr.is_empty());
    assert!(
        String::from_utf8(help.stdout)
            .unwrap()
            .contains("Usage: azalea")
    );

    let version = invoke(&["--version"]);
    assert!(version.status.success());
    assert!(version.stderr.is_empty());
    assert_eq!(
        version.stdout,
        format!("azalea {}\n", env!("CARGO_PKG_VERSION")).as_bytes()
    );
}

#[test]
fn reports_invalid_arguments_before_app_startup() {
    for (args, diagnostic) in [
        (["-image.png"].as_slice(), "Unknown option"),
        (["--", ""].as_slice(), "cannot be empty"),
        (["--help", "one.png"].as_slice(), "by itself"),
    ] {
        let output = invoke(args);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains(diagnostic), "{stderr}");
        assert!(stderr.contains("azalea --help"), "{stderr}");
    }
}

#[test]
fn help_and_version_fail_cleanly_when_output_cannot_be_written() {
    for option in ["--help", "--version"] {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let output = Command::new(env!("CARGO_BIN_EXE_azalea"))
            .arg(option)
            .stdout(writer)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&output.stderr).contains("Could not write Azalea output"));
    }
}
