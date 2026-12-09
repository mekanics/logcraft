//! `bundle` with `commit: true` refuses to commit next to unrelated dirty files.

use std::collections::BTreeMap;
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

/// `git` output as bytes, for paths that need not be UTF-8.
fn git_bytes(dir: &Path, args: &[&str]) -> Vec<u8> {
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
    output.stdout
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

/// Every file and directory under `dir` (outside `.git`), with file bytes.
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    fn walk(root: &Path, at: &Path, out: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
        for item in fs::read_dir(at).unwrap() {
            let path = item.unwrap().path();
            let rel = path.strip_prefix(root).unwrap().to_path_buf();
            if rel == Path::new(".git") {
                continue;
            }
            if fs::symlink_metadata(&path).unwrap().is_dir() {
                out.insert(rel, None);
                walk(root, &path, out);
            } else {
                out.insert(rel, Some(fs::read(&path).unwrap()));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// #137 R4 (T137-10): a staged rename onto the changelog path also deletes its source.
/// The destination is a path bundle writes, but the source is an unrelated change that
/// the release commit must not carry.
#[test]
fn bundle_commit_refuses_a_staged_rename_whose_source_is_unrelated() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join(".changelogs")).unwrap();
    fs::write(
        root.join(".changelogs/config.yml"),
        "current_version: \"0.9.0\"\ncommit: true\nchangelog_path: CHANGE LOG.md\n",
    )
    .unwrap();
    fs::write(
        root.join(".changelogs/20260101000001-a.yml"),
        "title: Add feature A\ntype: feat\nbump: minor\n",
    )
    .unwrap();
    fs::write(root.join("old with spaces.txt"), "old notes\n").unwrap();
    git(root, &["init", "-q"]);
    git(root, &["config", "user.email", "test@example.com"]);
    git(root, &["config", "user.name", "Test"]);
    git(root, &["config", "commit.gpgsign", "false"]);
    git(root, &["config", "core.hooksPath", "/dev/null"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "init"]);
    git(root, &["mv", "old with spaces.txt", "CHANGE LOG.md"]);
    let status = git(root, &["status", "--porcelain"]);
    assert_eq!(status, "R  \"old with spaces.txt\" -> \"CHANGE LOG.md\"\n");
    let head = git(root, &["rev-parse", "HEAD"]);
    let before = snapshot(root);

    let output = run(root, &["bundle"]);

    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("unrelated dirty files: old with spaces.txt"),
        "got: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        git(root, &["rev-parse", "HEAD"]),
        head,
        "nothing is committed"
    );
    assert_eq!(
        git(root, &["status", "--porcelain"]),
        status,
        "the index is unchanged"
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
}

/// #137 AC10: the release commit records both sides of the move with the actual entry name.
/// Converting the path to display text for `git add` would replace its non-UTF-8 byte.
#[cfg(unix)]
#[test]
fn bundle_commit_records_a_prerelease_move_with_a_non_utf8_name() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir(root.join(".changelogs")).unwrap();
    fs::write(
        root.join(".changelogs/config.yml"),
        "current_version: \"0.9.0\"\ncommit: true\n",
    )
    .unwrap();
    fs::write(
        root.join(".changelogs")
            .join(OsStr::from_bytes(b"change-\xff.yml")),
        "title: Add feature A\ntype: feat\nbump: minor\n",
    )
    .unwrap();
    git(root, &["init", "-q"]);
    git(root, &["config", "user.email", "test@example.com"]);
    git(root, &["config", "user.name", "Test"]);
    git(root, &["config", "commit.gpgsign", "false"]);
    git(root, &["config", "core.hooksPath", "/dev/null"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "init"]);

    let output = run(root, &["bundle", "--pre", "rc"]);

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        git_bytes(
            root,
            &[
                "diff-tree",
                "--no-commit-id",
                "--name-status",
                "-r",
                "-M",
                "--diff-filter=R",
                "-z",
                "HEAD",
            ]
        ),
        b"R100\0.changelogs/change-\xff.yml\0.changelogs/prerelease/change-\xff.yml\0"
    );
    assert_eq!(git_bytes(root, &["status", "--porcelain", "-z"]), b"");
}

/// #137 R4 (T137-10): git paths are bytes. A rename source of raw `\xff.txt` is not the
/// configured changelog `\u{FFFD}.txt`, so the release commit must not carry its deletion.
#[cfg(unix)]
#[test]
fn bundle_commit_refuses_a_rename_source_that_only_decodes_to_the_changelog_path() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join(".changelogs")).unwrap();
    fs::write(
        root.join(".changelogs/config.yml"),
        "commit: true\nversion_files: [package.json]\nchangelog_path: \"\u{FFFD}.txt\"\n",
    )
    .unwrap();
    fs::write(
        root.join(".changelogs/20260101000001-a.yml"),
        "title: Add feature A\ntype: feat\nbump: minor\n",
    )
    .unwrap();
    let raw = root.join(OsStr::from_bytes(b"\xff.txt"));
    fs::write(&raw, "{\n  \"name\": \"x\",\n  \"version\": \"0.9.0\"\n}\n").unwrap();
    git(root, &["init", "-q"]);
    git(root, &["config", "user.email", "test@example.com"]);
    git(root, &["config", "user.name", "Test"]);
    git(root, &["config", "commit.gpgsign", "false"]);
    git(root, &["config", "core.hooksPath", "/dev/null"]);
    // The fixture must not depend on the user's or system `core.quotePath`.
    git(root, &["config", "core.quotePath", "true"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "init"]);
    let moved = Command::new("git")
        .arg("mv")
        .arg(&raw)
        .arg("package.json")
        .current_dir(root)
        .status()
        .expect("spawn git");
    assert!(moved.success());
    let status = git_bytes(root, &["status", "--porcelain", "-z"]);
    assert_eq!(
        status,
        b"R  package.json\0\xff.txt\0",
        "a staged rename of raw \\xff.txt, got: {}",
        String::from_utf8_lossy(&status)
    );
    let head = git(root, &["rev-parse", "HEAD"]);
    let before = snapshot(root);

    let output = run(root, &["bundle"]);

    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("unrelated dirty files"),
        "got: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        git(root, &["rev-parse", "HEAD"]),
        head,
        "nothing is committed"
    );
    assert_eq!(
        git_bytes(root, &["status", "--porcelain", "-z"]),
        status,
        "the index is unchanged"
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
}

/// #137 R4 (T137-10): `git add` refuses a destination git ignores, and it runs only after
/// the changelog and version files were written and the entries moved. With
/// `.changelogs/prerelease/` ignored, the prerelease is refused before any write.
#[test]
fn bundle_commit_refuses_a_prerelease_move_into_an_ignored_directory() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir(root.join(".changelogs")).unwrap();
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
    fs::write(root.join(".gitignore"), ".changelogs/prerelease/\n").unwrap();
    git(root, &["init", "-q"]);
    git(root, &["config", "user.email", "test@example.com"]);
    git(root, &["config", "user.name", "Test"]);
    git(root, &["config", "commit.gpgsign", "false"]);
    git(root, &["config", "core.hooksPath", "/dev/null"]);
    git(root, &["config", "core.quotePath", "true"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "init"]);
    let head = git(root, &["rev-parse", "HEAD"]);
    let before = snapshot(root);

    let output = run(root, &["bundle", "--pre", "rc"]);

    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(
            "Git error: .changelogs/prerelease/20260101000001-a.yml is ignored by git; \
             remove the ignore rule for .changelogs/prerelease/ or set commit: false"
        ),
        "got: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        git(root, &["rev-parse", "HEAD"]),
        head,
        "nothing is committed"
    );
    assert_eq!(
        git(root, &["status", "--porcelain"]),
        "",
        "the index is unchanged"
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
}

/// A git repository with every file under `dir` committed, and a fixed `core.quotePath`.
fn commit_all(root: &Path) {
    git(root, &["init", "-q"]);
    git(root, &["config", "user.email", "test@example.com"]);
    git(root, &["config", "user.name", "Test"]);
    git(root, &["config", "commit.gpgsign", "false"]);
    git(root, &["config", "core.hooksPath", "/dev/null"]);
    git(root, &["config", "core.quotePath", "true"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "init"]);
}

/// #137 T137-16 (T137-10): a final `--keep` moves carried entries back to `.changelogs/`,
/// and the release commit records each move as a rename.
#[test]
fn bundle_commit_records_a_final_keep_move_back_as_a_rename() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join(".changelogs/prerelease")).unwrap();
    fs::write(
        root.join(".changelogs/config.yml"),
        "current_version: \"0.10.0-rc.1\"\ncommit: true\n",
    )
    .unwrap();
    fs::write(
        root.join(".changelogs/prerelease/20260101000001-a.yml"),
        "title: Add feature A\ntype: feat\nbump: minor\n",
    )
    .unwrap();
    commit_all(root);

    let output = run(root, &["bundle", "--keep"]);

    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        git(root, &["log", "-1", "--format=%s"]).trim(),
        "chore: release 0.10.0"
    );
    let stat = git(root, &["show", "--stat", "--format=", "-M", "HEAD"]);
    assert!(
        stat.lines()
            .any(|line| line.contains("=>") && line.contains("20260101000001-a.yml")),
        "the move back must be recorded as a rename, got:\n{stat}"
    );
    assert_eq!(git(root, &["status", "--porcelain"]), "", "nothing left");
}

/// #137 T137-16 (R4): `git add` refuses an ignored destination only after the release was
/// written and the entries moved, so a final `--keep` whose move-back target git ignores is
/// refused before any write.
#[test]
fn bundle_commit_refuses_a_final_keep_move_back_into_an_ignored_path() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join(".changelogs/prerelease")).unwrap();
    fs::write(
        root.join(".changelogs/config.yml"),
        "current_version: \"0.10.0-rc.1\"\ncommit: true\n",
    )
    .unwrap();
    fs::write(
        root.join(".changelogs/prerelease/20260101000001-a.yml"),
        "title: Add feature A\ntype: feat\nbump: minor\n",
    )
    .unwrap();
    fs::write(
        root.join(".gitignore"),
        ".changelogs/*.yml\n!.changelogs/config.yml\n",
    )
    .unwrap();
    commit_all(root);
    let head = git(root, &["rev-parse", "HEAD"]);
    let before = snapshot(root);

    let output = run(root, &["bundle", "--keep"]);

    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(
            "Git error: .changelogs/20260101000001-a.yml is ignored by git; \
             remove the ignore rule for .changelogs/ or set commit: false"
        ),
        "got: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        git(root, &["rev-parse", "HEAD"]),
        head,
        "nothing is committed"
    );
    assert_eq!(
        git(root, &["status", "--porcelain"]),
        "",
        "the index is unchanged"
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
}
