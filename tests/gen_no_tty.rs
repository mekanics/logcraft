//! Without a terminal, `gen` names every missing flag, exits 2, and writes nothing.
//! ADR-013 rule 1; issue #97.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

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

fn gen(dir: &Path, args: &[&str]) -> Output {
    let mut full = vec!["gen", "--author", "Test"];
    full.extend_from_slice(args);
    run(dir, &full)
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is utf-8")
}

fn entry_files(dir: &Path) -> Vec<PathBuf> {
    let changelogs = dir.join(".changelogs");
    if !changelogs.exists() {
        return Vec::new();
    }
    fs::read_dir(&changelogs)
        .expect("read .changelogs")
        .map(|entry| entry.expect("dir entry").path())
        .filter(|path| {
            path.extension().and_then(|ext| ext.to_str()) == Some("yml")
                && path.file_name().and_then(|name| name.to_str()) != Some("config.yml")
        })
        .collect()
}

/// #97: `--type` without `--title`, stdin not a terminal, exits 2, names `--title`, writes no entry.
#[test]
fn missing_title_without_a_terminal_exits_2_and_writes_nothing() {
    let dir = TempDir::new().unwrap();
    let output = gen(dir.path(), &["--type", "fix"]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        "Error: missing --title (stdin is not a terminal, so logcraft cannot prompt). Re-run with --title \"<TITLE>\".\n"
    );
    assert!(
        entry_files(dir.path()).is_empty(),
        "gen must not write an entry when a flag is missing"
    );
}

/// #97: with neither `--title` nor `--type`, fail once and name both, title first.
#[test]
fn missing_title_and_type_are_named_together_in_cli_order() {
    let dir = TempDir::new().unwrap();
    let output = gen(dir.path(), &[]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        "Error: missing --title, --type (stdin is not a terminal, so logcraft cannot prompt). Re-run with --title \"<TITLE>\" --type feat|fix|breaking|chore|docs.\n"
    );
    assert!(entry_files(dir.path()).is_empty());
}

fn entry_bump(dir: &Path) -> String {
    let files = entry_files(dir);
    assert_eq!(files.len(), 1, "expected one entry file, found {files:?}");
    let content = fs::read_to_string(&files[0]).expect("read entry");
    let entry: serde_yaml::Value = serde_yaml::from_str(&content).expect("parse entry");
    entry["bump"]
        .as_str()
        .expect("bump is a string")
        .to_string()
}

/// #97 / D1: `--title` and `--type fix` with no terminal write `bump: patch` and exit 0.
#[test]
fn title_and_builtin_fix_default_bump_to_patch_without_a_terminal() {
    let dir = TempDir::new().unwrap();
    let output = gen(dir.path(), &["--title", "x", "--type", "fix"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(entry_bump(dir.path()), "patch");
}

/// #97: `type_definitions.<type>.bump` wins over the built-in default.
#[test]
fn configured_type_bump_is_written_when_bump_is_omitted() {
    let dir = TempDir::new().unwrap();
    let changelogs = dir.path().join(".changelogs");
    fs::create_dir_all(&changelogs).unwrap();
    fs::write(
        changelogs.join("config.yml"),
        "type_definitions:\n  perf:\n    bump: minor\n",
    )
    .unwrap();

    let output = gen(dir.path(), &["--title", "x", "--type", "perf"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(entry_bump(dir.path()), "minor");
}

/// #97: a custom type with no configured bump is missing `--bump`, not silently `patch`.
#[test]
fn custom_type_without_a_default_bump_names_bump_and_writes_nothing() {
    let dir = TempDir::new().unwrap();
    let output = gen(dir.path(), &["--title", "x", "--type", "perf"]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        "Error: missing --bump (stdin is not a terminal, so logcraft cannot prompt). Re-run with --bump patch|minor|major.\n"
    );
    assert!(entry_files(dir.path()).is_empty());
}

/// #97: exit 2 is only for a missing-flag invocation. `bundle` with nothing to bundle stays exit 1.
#[test]
fn bundle_with_no_entries_exits_1() {
    let dir = TempDir::new().unwrap();
    let output = run(dir.path(), &["bundle"]);
    assert_eq!(output.status.code(), Some(1));
}
