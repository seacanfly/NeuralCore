use std::process::Command;

fn binary() -> Command {
    Command::new(env!("CARGO_BIN_EXE_neuralcore"))
}

#[test]
fn health_command_returns_ready_status() {
    let output = binary()
        .args(["health", "cli-test"])
        .output()
        .expect("launch CLI");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 stdout");
    assert_eq!(stdout.trim(), "status=ready instance=cli-test version=0.1.0");
}

#[test]
fn unsupported_command_returns_exit_code_two() {
    let output = binary()
        .arg("unknown")
        .output()
        .expect("launch CLI");

    assert_eq!(output.status.code(), Some(2));
    assert!(!output.stderr.is_empty());
}

#[test]
fn invalid_instance_name_returns_exit_code_two() {
    let output = binary()
        .args(["health", ""])
        .output()
        .expect("launch CLI");

    assert_eq!(output.status.code(), Some(2));
    assert!(!output.stderr.is_empty());
}
