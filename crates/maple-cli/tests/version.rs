//! R1-M1 gate test: `maple --version` exists, matches the crate version and
//! the shared maple-core VERSION constant; unknown commands fail.
use std::process::Command;

fn maple() -> Command {
    Command::new(env!("CARGO_BIN_EXE_maple"))
}

#[test]
fn version_matches_core_constant() {
    let out = maple().arg("--version").output().expect("run maple --version");
    assert!(out.status.success(), "--version must exit 0");
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(text.trim(), format!("maple {}", maple_core::VERSION));
    // and the short flag agrees
    let out2 = maple().arg("-V").output().expect("run maple -V");
    assert_eq!(String::from_utf8_lossy(&out2.stdout).trim(), text.trim());
}

#[test]
fn unknown_command_fails() {
    let out = maple().arg("frobnicate").output().expect("run maple frobnicate");
    assert!(!out.status.success(), "unknown command must exit non-zero");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("frobnicate"), "stderr names the command: {err}");
}
