//! `gen` and `init` link new files to their JSON Schema with a `yaml-language-server`
//! modeline, and files without one keep loading. Issue #101.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::Value;
use tempfile::TempDir;

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_logcraft"))
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn logcraft")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is utf-8")
}

fn list_json(dir: &Path) -> Value {
    let output = run(dir, &["list", "--format", "json"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    serde_json::from_slice(&output.stdout).expect("list prints JSON")
}

fn modeline(schema: &str) -> String {
    format!(
        "# yaml-language-server: $schema=https://raw.githubusercontent.com/mekanics/logcraft/v{}/schemas/{schema}",
        env!("CARGO_PKG_VERSION")
    )
}

fn entry_files(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir.join(".changelogs"))
        .expect("read .changelogs")
        .map(|entry| entry.expect("dir entry").path())
        .filter(|path| {
            path.extension().and_then(|ext| ext.to_str()) == Some("yml")
                && path.file_name().and_then(|name| name.to_str()) != Some("config.yml")
        })
        .collect()
}

/// T-A7: `gen` writes the entry modeline, pinned to this binary's tag, and the entry still loads.
#[test]
fn gen_writes_the_entry_schema_modeline_and_the_entry_lists() {
    let dir = TempDir::new().unwrap();
    let output = run(
        dir.path(),
        &["gen", "--title", "t", "--type", "fix", "--author", "a"],
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));

    let files = entry_files(dir.path());
    assert_eq!(files.len(), 1, "expected one entry file, found {files:?}");
    let content = fs::read_to_string(&files[0]).unwrap();
    assert_eq!(
        content.lines().next(),
        Some(modeline("entry.schema.json").as_str()),
        "got:\n{content}"
    );

    let listed = list_json(dir.path());
    let entries = listed["entries"].as_array().expect("entries is an array");
    assert_eq!(entries.len(), 1, "{listed}");
    assert_eq!(entries[0]["title"], "t");
    assert_eq!(entries[0]["type"], "fix");
    assert_eq!(entries[0]["author"], "a");
}

/// T-A8: `init` writes the config modeline, not the entry one, and the config still loads.
#[test]
fn init_writes_the_config_schema_modeline_and_the_config_loads() {
    let dir = TempDir::new().unwrap();
    let output = run(dir.path(), &["init"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));

    let content = fs::read_to_string(dir.path().join(".changelogs/config.yml")).unwrap();
    assert_eq!(
        content.lines().next(),
        Some(modeline("config.schema.json").as_str()),
        "got:\n{content}"
    );

    let output = run(dir.path(), &["list"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

/// T-A9: an entry written by hand without a modeline still lists and passes `check`.
#[test]
fn entry_without_a_modeline_still_loads_and_checks() {
    let dir = TempDir::new().unwrap();
    let changelogs = dir.path().join(".changelogs");
    fs::create_dir_all(&changelogs).unwrap();
    fs::write(
        changelogs.join("20260101000000-by-hand.yml"),
        "title: Written by hand\ntype: fix\nbump: patch\n",
    )
    .unwrap();

    let listed = list_json(dir.path());
    let entries = listed["entries"].as_array().expect("entries is an array");
    assert_eq!(entries.len(), 1, "{listed}");
    assert_eq!(entries[0]["title"], "Written by hand");

    let output = run(dir.path(), &["check"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}
