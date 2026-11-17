//! Author resolution: repo-local `user.name`, no blank author, `require_author`.
//! Issue #98.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde::Deserialize;
use tempfile::TempDir;

struct Isolated {
    root: TempDir,
    path: String,
}

impl Isolated {
    fn new() -> Self {
        let root = TempDir::new().unwrap();
        fs::create_dir_all(root.path().join("home")).unwrap();
        fs::write(root.path().join("global.gitconfig"), "").unwrap();
        Self {
            root,
            path: std::env::var("PATH").expect("PATH"),
        }
    }

    fn repo(&self) -> &Path {
        self.root.path()
    }

    /// Child processes see only this sandbox: no inherited git identity.
    fn command(&self, program: &str) -> Command {
        let mut cmd = Command::new(program);
        cmd.env_clear()
            .env("PATH", &self.path)
            .env("HOME", self.root.path().join("home"))
            .env(
                "GIT_CONFIG_GLOBAL",
                self.root.path().join("global.gitconfig"),
            )
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env(
                "GIT_CEILING_DIRECTORIES",
                self.root.path().parent().expect("tempdir parent"),
            )
            .current_dir(self.repo());
        cmd
    }

    fn git(&self, args: &[&str]) {
        let output = self.command("git").args(args).output().expect("spawn git");
        assert!(
            output.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn logcraft(&self, args: &[&str]) -> Output {
        self.command(env!("CARGO_BIN_EXE_logcraft"))
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .expect("spawn logcraft")
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is utf-8")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is utf-8")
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

fn entry_yaml(dir: &Path) -> serde_yaml::Value {
    let files = entry_files(dir);
    assert_eq!(files.len(), 1, "expected one entry file, found {files:?}");
    let content = fs::read_to_string(&files[0]).expect("read entry");
    serde_yaml::from_str(&content).expect("parse entry")
}

/// #98: a repo-local `user.name` is the entry author when nothing else is set.
#[test]
fn repo_local_user_name_is_the_entry_author() {
    let sandbox = Isolated::new();
    sandbox.git(&["init"]);
    sandbox.git(&["config", "user.name", "Local Only"]);

    let output = sandbox.logcraft(&["gen", "--title", "x", "--type", "fix"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let entry = entry_yaml(sandbox.repo());
    assert_eq!(
        entry.get("author").and_then(|value| value.as_str()),
        Some("Local Only"),
        "entry yaml: {entry:?}"
    );
}

/// #98: repo-local `user.name` wins over the global name.
#[test]
fn repo_local_user_name_beats_global() {
    let sandbox = Isolated::new();
    fs::write(
        sandbox.root.path().join("global.gitconfig"),
        "[user]\n\tname = Global Name\n",
    )
    .unwrap();
    sandbox.git(&["init"]);
    sandbox.git(&["config", "user.name", "Local Only"]);

    let output = sandbox.logcraft(&["gen", "--title", "x", "--type", "fix"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let entry = entry_yaml(sandbox.repo());
    assert_eq!(
        entry.get("author").and_then(|value| value.as_str()),
        Some("Local Only"),
        "entry yaml: {entry:?}"
    );
}

/// #98: with no name and no terminal, the entry is written and the author key is absent.
#[test]
fn no_author_anywhere_omits_the_author_key() {
    let sandbox = Isolated::new();
    sandbox.git(&["init"]);

    let output = sandbox.logcraft(&["gen", "--title", "x", "--type", "fix"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let entry = entry_yaml(sandbox.repo());
    assert!(
        entry.get("author").is_none(),
        "author key must be absent, yaml: {entry:?}"
    );
}

/// #98: `require_author` with no name and no terminal exits 2 and writes nothing.
#[test]
fn require_author_without_a_terminal_exits_2_and_writes_nothing() {
    let sandbox = Isolated::new();
    let changelogs = sandbox.repo().join(".changelogs");
    fs::create_dir_all(&changelogs).unwrap();
    fs::write(changelogs.join("config.yml"), "require_author: true\n").unwrap();

    let output = sandbox.logcraft(&["gen", "--title", "x", "--type", "fix"]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        "Error: missing --author (stdin is not a terminal, so logcraft cannot prompt). Re-run with --author \"<NAME>\".\n"
    );
    assert!(
        entry_files(sandbox.repo()).is_empty(),
        "gen must not write an entry when --author is required and missing"
    );
}

/// #98: when git cannot be spawned, gen still exits 0 and omits the author key.
#[test]
fn missing_git_omits_the_author_key() {
    let sandbox = Isolated::new();
    let empty_bin = sandbox.repo().join("empty-bin");
    fs::create_dir_all(&empty_bin).unwrap();

    let output = sandbox
        .command(env!("CARGO_BIN_EXE_logcraft"))
        .env("PATH", &empty_bin)
        .args(["gen", "--title", "x", "--type", "fix"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn logcraft");

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let entry = entry_yaml(sandbox.repo());
    assert!(
        entry.get("author").is_none(),
        "author key must be absent when git is missing, yaml: {entry:?}"
    );
}

/// #98: a whitespace-only `--author` is rejected by clap and writes nothing.
#[test]
fn blank_author_flag_exits_2() {
    let sandbox = Isolated::new();

    let output = sandbox.logcraft(&["gen", "--title", "x", "--type", "fix", "--author", "   "]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("--author"),
        "stderr must name --author, got: {}",
        stderr(&output)
    );
    assert!(
        entry_files(sandbox.repo()).is_empty(),
        "a blank --author must not write an entry"
    );
}

/// #98: a blank `GIT_AUTHOR_NAME` is unset, so the repo-local name is used.
#[test]
fn blank_git_author_name_falls_through_to_repo_local() {
    let sandbox = Isolated::new();
    sandbox.git(&["init"]);
    sandbox.git(&["config", "user.name", "Local Only"]);

    let output = sandbox
        .command(env!("CARGO_BIN_EXE_logcraft"))
        .env("GIT_AUTHOR_NAME", "   ")
        .args(["gen", "--title", "x", "--type", "fix"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn logcraft");

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let entry = entry_yaml(sandbox.repo());
    assert_eq!(
        entry.get("author").and_then(|value| value.as_str()),
        Some("Local Only"),
        "entry yaml: {entry:?}"
    );
}

/// #98: JSON bundle always includes `author`, null when the entry has none.
#[test]
fn bundle_json_author_is_null_when_entry_has_no_author() {
    let sandbox = Isolated::new();
    let changelogs = sandbox.repo().join(".changelogs");
    fs::create_dir_all(&changelogs).unwrap();
    fs::write(
        changelogs.join("config.yml"),
        "current_version: \"1.0.0\"\n",
    )
    .unwrap();
    fs::write(
        changelogs.join("entry.yml"),
        "title: x\ntype: fix\nbump: patch\n",
    )
    .unwrap();

    let output = sandbox.logcraft(&["bundle", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    let mut deserializer = serde_json::Deserializer::from_str(&text);
    let payload = serde_json::Value::deserialize(&mut deserializer).expect("json payload");
    let author = payload["entries"][0]
        .get("author")
        .expect("entries[0] must include an author key");
    assert!(author.is_null(), "author must be null, got: {author}");
}

/// #98: `list` prints `-` in the AUTHOR column when the entry has no author.
#[test]
fn list_prints_dash_when_entry_has_no_author() {
    let sandbox = Isolated::new();
    let changelogs = sandbox.repo().join(".changelogs");
    fs::create_dir_all(&changelogs).unwrap();
    fs::write(
        changelogs.join("entry.yml"),
        "title: x\ntype: fix\nbump: patch\n",
    )
    .unwrap();

    let output = sandbox.logcraft(&["list"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    let mut lines = text.lines();
    let header = lines.next().expect("table header");
    let _rule = lines.next().expect("rule");
    let row = lines.next().expect("entry row");
    let start = header.find("AUTHOR").expect("AUTHOR header");
    let rest = &header[start + "AUTHOR".len()..];
    let next = rest.find(|c: char| !c.is_whitespace());
    let end = next
        .map(|index| start + "AUTHOR".len() + index)
        .unwrap_or(row.len())
        .min(row.len());
    let cell = row[start.min(row.len())..end].trim();
    assert_eq!(cell, "-", "AUTHOR column must be '-', row: {row}");
}
