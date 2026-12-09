//! `bundle` with `commit: true` refuses to commit next to unrelated dirty files.

use std::fs;
use std::path::Path;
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

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("spawn git");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

/// `git status --porcelain` prints an unstaged change as ` M <path>`. The leading space is
/// part of the status, so `.CHANGELOG.md` must not be read as `CHANGELOG.md`, which bundle
/// writes, and let an unrelated dirty file into the release commit.
#[test]
fn bundle_commit_refuses_an_unstaged_file_listed_first_by_git_status() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join(".changelogs")).unwrap();
    fs::write(
        root.join(".changelogs/config.yml"),
        "current_version: \"0.9.0\"\ncommit: true\n",
    )
    .unwrap();
    fs::write(
        root.join(".changelogs/20260101000001-a.yml"),
        "title: Add feature A\ntype: feat\nbump: minor\n",
    )
    .unwrap();
    fs::write(root.join(".CHANGELOG.md"), "notes\n").unwrap();
    git(root, &["init", "-q"]);
    git(root, &["config", "user.email", "test@example.com"]);
    git(root, &["config", "user.name", "Test"]);
    git(root, &["config", "commit.gpgsign", "false"]);
    git(root, &["config", "core.hooksPath", "/dev/null"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "init"]);
    fs::write(root.join(".CHANGELOG.md"), "notes, edited\n").unwrap();
    assert_eq!(git(root, &["status", "--porcelain"]), " M .CHANGELOG.md\n");

    let output = run(root, &["bundle"]);

    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("unrelated dirty files: .CHANGELOG.md"),
        "got: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(git(root, &["log", "-1", "--format=%s"]).trim(), "init");
    assert_eq!(git(root, &["status", "--porcelain"]), " M .CHANGELOG.md\n");
    assert!(!root.join("CHANGELOG.md").exists());
}
