//! `logcraft --version` prints `logcraft <crate version>` and exits 0.
//! Issue #48: the release smoke tests for every distribution channel rely on this output.

use std::process::{Command, Stdio};

#[test]
fn version_flag_prints_name_and_crate_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_logcraft"))
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn logcraft");

    assert!(
        output.status.success(),
        "exit status: {:?}, stderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout is utf-8");
    assert_eq!(stdout, format!("logcraft {}\n", env!("CARGO_PKG_VERSION")));
}
