//! This repository's AGENTS.md changelog section is `logcraft agents` output. Issue #102.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

const START: &str = "<!-- logcraft agents: start -->\n";
const END: &str = "<!-- logcraft agents: end -->\n";

/// T-B10: the text between the markers equals `agents --command "cargo run --"` run in the repo root.
#[test]
fn agents_md_matches_generated_instructions() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let agents_md = fs::read_to_string(root.join("AGENTS.md")).expect("read AGENTS.md");
    let start = agents_md
        .find(START)
        .expect("AGENTS.md has the start marker on its own line")
        + START.len();
    let end = start
        + agents_md[start..]
            .find(END)
            .expect("AGENTS.md has the end marker after the start marker");
    let committed = &agents_md[start..end];

    let output = Command::new(env!("CARGO_BIN_EXE_logcraft"))
        .args(["agents", "--command", "cargo run --"])
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
        .expect("spawn logcraft");
    assert!(
        output.status.success(),
        "agents failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let generated = String::from_utf8(output.stdout).expect("stdout is utf-8");

    assert_eq!(
        committed, generated,
        "AGENTS.md is stale: replace the text between the markers with the output of \
         `cargo run -q -- agents --command \"cargo run --\"`"
    );
}
