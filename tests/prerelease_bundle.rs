//! `bundle` ships prereleases, carries their entries in `.changelogs/prerelease/`, and
//! rolls them up into the final release. Issue #137.

use std::collections::BTreeMap;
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

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is utf-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is utf-8")
}

fn assert_exit(output: &Output, code: i32) {
    assert_eq!(
        output.status.code(),
        Some(code),
        "stdout:\n{}\nstderr:\n{}",
        stdout(output),
        stderr(output)
    );
}

/// The refusal every command gives for a `.changelogs/prerelease` that is not a real directory.
const NOT_A_REAL_DIRECTORY: &str = "IO error: .changelogs/prerelease must be a real directory, \
     not a symbolic link or a file; replace it with a directory, then run this again";

fn feat(title: &str) -> String {
    format!("title: {title}\ntype: feat\nbump: minor\n")
}

fn fix(title: &str) -> String {
    format!("title: {title}\ntype: fix\nbump: patch\n")
}

fn write_config(dir: &Path, yaml: &str) {
    let changelogs = dir.join(".changelogs");
    fs::create_dir_all(&changelogs).unwrap();
    fs::write(changelogs.join("config.yml"), yaml).unwrap();
}

fn write_entry(dir: &Path, name: &str, yaml: &str) {
    let changelogs = dir.join(".changelogs");
    fs::create_dir_all(&changelogs).unwrap();
    fs::write(changelogs.join(name), yaml).unwrap();
}

/// An entry already shipped in a prerelease, waiting for the final release.
fn write_carried(dir: &Path, name: &str, yaml: &str) {
    let prerelease = dir.join(".changelogs").join("prerelease");
    fs::create_dir_all(&prerelease).unwrap();
    fs::write(prerelease.join(name), yaml).unwrap();
}

fn write_package_json(dir: &Path, version: &str) -> String {
    let contents = format!("{{\n  \"name\": \"x\",\n  \"version\": \"{version}\"\n}}\n");
    fs::write(dir.join("package.json"), &contents).unwrap();
    contents
}

fn read(dir: &Path, rel: &str) -> String {
    fs::read_to_string(dir.join(rel)).unwrap_or_else(|err| panic!("read {rel}: {err}"))
}

/// Every file, directory and symlink under `dir` (outside `.git`), with file bytes and
/// link targets. Symlinks are not followed, and special files such as FIFOs are not read.
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    fn walk(root: &Path, at: &Path, out: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
        for item in fs::read_dir(at).unwrap() {
            let path = item.unwrap().path();
            let rel = path.strip_prefix(root).unwrap().to_path_buf();
            if rel == Path::new(".git") {
                continue;
            }
            let meta = fs::symlink_metadata(&path).unwrap();
            if meta.is_symlink() {
                let target = fs::read_link(&path).unwrap();
                let link = format!("symlink -> {}", target.display());
                out.insert(rel, Some(link.into_bytes()));
            } else if meta.is_dir() {
                out.insert(rel, None);
                walk(root, &path, out);
            } else if meta.is_file() {
                out.insert(rel, Some(fs::read(&path).unwrap()));
            } else {
                // A FIFO or other special file: reading it could block, so record its kind.
                out.insert(rel, Some(b"special file".to_vec()));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// The body of the `## [version]` section: up to the next release heading.
fn section<'a>(changelog: &'a str, version: &str) -> &'a str {
    let heading = format!("## [{version}]");
    let start = changelog
        .find(&heading)
        .unwrap_or_else(|| panic!("no {heading} in:\n{changelog}"));
    let rest = &changelog[start + heading.len()..];
    let end = rest.find("\n## [").map_or(rest.len(), |i| i + 1);
    &rest[..end]
}

/// The entry titles a section lists, in order.
fn listed(changelog: &str, version: &str) -> Vec<String> {
    section(changelog, version)
        .lines()
        .filter_map(|line| line.strip_prefix("- "))
        .map(String::from)
        .collect()
}

fn sorted(mut items: Vec<String>) -> Vec<String> {
    items.sort();
    items
}

fn names(items: &[&str]) -> Vec<String> {
    sorted(items.iter().map(|s| s.to_string()).collect())
}

/// `.changelogs/prerelease/` file names, sorted.
fn carried_names(dir: &Path) -> Vec<String> {
    let prerelease = dir.join(".changelogs/prerelease");
    sorted(
        fs::read_dir(prerelease)
            .unwrap()
            .map(|item| item.unwrap().file_name().to_string_lossy().into_owned())
            .collect(),
    )
}

/// #137 T137-1: two prereleases ship their own entries, carry them, and the final release
/// lists every entry from both and removes `.changelogs/prerelease/`.
#[test]
fn bundle_pre_ships_prereleases_and_the_final_release_rolls_them_up() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\n");
    write_package_json(root, "0.9.0");
    let a = feat("Add feature A");
    let b = feat("Add feature B");
    write_entry(root, "20260101000001-a.yml", &a);
    write_entry(root, "20260101000002-b.yml", &b);

    let rc1 = run(root, &["bundle", "--pre", "rc"]);
    assert_exit(&rc1, 0);
    let changelog = read(root, "CHANGELOG.md");
    assert_eq!(
        sorted(listed(&changelog, "0.10.0-rc.1")),
        names(&["Add feature A", "Add feature B"])
    );
    assert!(
        read(root, "package.json").contains("\"version\": \"0.10.0-rc.1\""),
        "got: {}",
        read(root, "package.json")
    );
    assert_eq!(read(root, ".changelogs/prerelease/20260101000001-a.yml"), a);
    assert_eq!(read(root, ".changelogs/prerelease/20260101000002-b.yml"), b);
    assert!(!root.join(".changelogs/20260101000001-a.yml").exists());
    assert!(!root.join(".changelogs/20260101000002-b.yml").exists());
    assert!(
        stdout(&rc1).contains("Moved 2 entry file(s) to .changelogs/prerelease/"),
        "got: {}",
        stdout(&rc1)
    );

    write_entry(root, "20260101000003-c.yml", &fix("Fix crash C"));
    let rc2 = run(root, &["bundle", "--pre", "rc"]);
    assert_exit(&rc2, 0);
    let changelog = read(root, "CHANGELOG.md");
    assert_eq!(listed(&changelog, "0.10.0-rc.2"), names(&["Fix crash C"]));
    assert_eq!(
        carried_names(root),
        names(&[
            "20260101000001-a.yml",
            "20260101000002-b.yml",
            "20260101000003-c.yml"
        ])
    );

    let last = run(root, &["bundle"]);
    assert_exit(&last, 0);
    let changelog = read(root, "CHANGELOG.md");
    assert_eq!(
        sorted(listed(&changelog, "0.10.0")),
        names(&["Add feature A", "Add feature B", "Fix crash C"])
    );
    assert!(
        section(&changelog, "0.10.0").contains("### Features")
            && section(&changelog, "0.10.0").contains("### Fixes"),
        "carried and pending entries are grouped by type together, got:\n{changelog}"
    );
    assert!(
        !root.join(".changelogs/prerelease").exists(),
        "the empty prerelease directory must be removed"
    );
    assert!(changelog.contains("## [0.10.0-rc.1]"), "got:\n{changelog}");
    assert!(changelog.contains("## [0.10.0-rc.2]"), "got:\n{changelog}");
    assert!(read(root, "package.json").contains("\"version\": \"0.10.0\""));
}

/// #137 T137-3: with only carried entries, `bundle --pre` has nothing new to ship, while a
/// plain `bundle` releases the final version.
#[test]
fn bundle_with_only_carried_entries_refuses_pre_and_bundles_the_final_release() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "current_version: \"0.10.0-rc.2\"\n");
    write_carried(root, "20260101000001-a.yml", &feat("Add feature A"));
    write_carried(root, "20260101000002-b.yml", &feat("Add feature B"));
    write_carried(root, "20260101000003-c.yml", &fix("Fix crash C"));
    let before = snapshot(root);

    let pre = run(root, &["bundle", "--pre", "rc"]);
    assert_exit(&pre, 1);
    assert!(
        stderr(&pre).contains("No unreleased entries"),
        "got: {}",
        stderr(&pre)
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");

    let plain = run(root, &["bundle"]);
    assert_exit(&plain, 0);
    assert_eq!(
        sorted(listed(&read(root, "CHANGELOG.md"), "0.10.0")),
        names(&["Add feature A", "Add feature B", "Fix crash C"])
    );
    assert!(!root.join(".changelogs/prerelease").exists());
}

/// #137 T137-3 (R5): `bundle --pre` with nothing pending is NoEntries before it reads a
/// malformed carried entry or a missing version file.
#[test]
fn bundle_pre_with_no_pending_entries_is_no_entries_before_reading_anything_else() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\n");
    write_carried(root, "bad.yml", "title: [unclosed\n");

    let output = run(root, &["bundle", "--pre", "rc"]);

    assert_exit(&output, 1);
    assert!(
        stderr(&output).contains("No unreleased entries"),
        "got: {}",
        stderr(&output)
    );
}

/// #137 T137-4: carried entries on a stable `package.json` are refused without changing
/// anything; an explicit version is the escape hatch and rolls up carried + pending.
#[test]
fn bundle_refuses_carried_entries_on_a_stable_version_unless_the_version_is_explicit() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\n");
    write_package_json(root, "1.0.0");
    write_carried(root, "20260101000001-a.yml", &feat("Add feature A"));
    write_entry(root, "20260101000002-c.yml", &fix("Fix crash C"));
    let before = snapshot(root);

    let refused = run(root, &["bundle"]);
    assert_exit(&refused, 1);
    assert!(
        stderr(&refused).contains(".changelogs/prerelease/"),
        "got: {}",
        stderr(&refused)
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");

    let explicit = run(root, &["bundle", "1.1.0"]);
    assert_exit(&explicit, 0);
    assert_eq!(
        sorted(listed(&read(root, "CHANGELOG.md"), "1.1.0")),
        names(&["Add feature A", "Fix crash C"])
    );
    assert!(read(root, "package.json").contains("\"version\": \"1.1.0\""));
    assert!(!root.join(".changelogs/prerelease").exists());
    assert!(!root.join(".changelogs/20260101000002-c.yml").exists());
}

/// #137 T137-6: with no version files, `bundle --pre` reminds the user to record the
/// prerelease in `current_version`, so the next bundle does not fold it into a patch.
#[test]
fn bundle_pre_without_version_files_prints_the_current_version_reminder() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "current_version: \"0.9.0\"\nversion_files: []\n");
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A"));

    let output = run(root, &["bundle", "--pre", "rc"]);

    assert_exit(&output, 0);
    let text = stdout(&output);
    assert_eq!(
        text.lines().last(),
        Some("Set current_version: \"0.10.0-rc.1\" in .changelogs/config.yml"),
        "the reminder is the last line, got:\n{text}"
    );
}

/// #137 T137-7: a prerelease that pyproject.toml cannot spell is refused before
/// `CHANGELOG.md` or an earlier-listed `package.json` is written, and before any move.
#[test]
fn bundle_pre_refused_by_pyproject_writes_nothing() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json, pyproject.toml]\n");
    write_package_json(root, "0.9.0");
    fs::write(
        root.join("pyproject.toml"),
        "[project]\nname = \"x\"\nversion = \"0.9.0\"\n",
    )
    .unwrap();
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A"));
    let before = snapshot(root);

    let output = run(root, &["bundle", "--pre", "rc"]);

    assert_exit(&output, 1);
    assert!(
        stderr(&output).contains("pyproject.toml"),
        "got: {}",
        stderr(&output)
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
}

/// #137 T137-8: an invalid `--pre` identifier, and `--pre` with an explicit version, are
/// usage errors.
#[test]
fn bundle_pre_usage_errors_exit_2() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "current_version: \"0.9.0\"\n");
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A"));
    let before = snapshot(root);

    let bad_id = run(root, &["bundle", "--pre", "1x"]);
    assert_exit(&bad_id, 2);
    assert!(
        stderr(&bad_id).contains("--pre"),
        "got: {}",
        stderr(&bad_id)
    );

    let both = run(root, &["bundle", "1.0.0", "--pre", "rc"]);
    assert_exit(&both, 2);
    assert!(stderr(&both).contains("--pre"), "got: {}", stderr(&both));

    assert_eq!(snapshot(root), before);
}

/// Carried `a`, pending `c`, at current `1.0.0-rc.1`.
fn carried_and_pending(root: &Path) {
    write_config(root, "current_version: \"1.0.0-rc.1\"\n");
    write_carried(root, "20260101000001-a.yml", &feat("Add feature A"));
    write_entry(root, "20260101000002-c.yml", &fix("Fix crash C"));
}

/// #137 T137-9: `--dry-run` describes the moves and changes nothing.
#[test]
fn bundle_pre_dry_run_lists_moves_and_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    carried_and_pending(root);
    let before = snapshot(root);

    let output = run(root, &["bundle", "--pre", "rc", "--dry-run"]);

    assert_exit(&output, 0);
    let text = stdout(&output);
    assert!(
        text.contains("[dry-run] Would move 1 entry file(s) to .changelogs/prerelease/"),
        "got:\n{text}"
    );
    assert!(
        text.contains("\n  .changelogs/20260101000002-c.yml\n"),
        "got:\n{text}"
    );
    assert!(text.contains("## [1.0.0-rc.2]"), "got:\n{text}");
    assert_eq!(snapshot(root), before, "dry-run changes nothing");
}

/// #137 T137-9: `--format json` reports which listed entries are carried and changes nothing.
#[test]
fn bundle_json_marks_carried_entries_and_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    carried_and_pending(root);
    let before = snapshot(root);

    let output = run(root, &["bundle", "--format", "json"]);

    assert_exit(&output, 0);
    let value: Value = serde_json::from_str(stdout(&output).trim_end()).unwrap();
    assert_eq!(value["version"], "1.0.0");
    let carried: BTreeMap<String, bool> = value["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            (
                e["file"].as_str().unwrap().to_string(),
                e["carried"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        carried,
        BTreeMap::from([
            (".changelogs/20260101000002-c.yml".to_string(), false),
            (
                ".changelogs/prerelease/20260101000001-a.yml".to_string(),
                true
            ),
        ])
    );

    let pre = run(root, &["bundle", "--pre", "rc", "--format", "json"]);
    assert_exit(&pre, 0);
    assert_eq!(snapshot(root), before, "json changes nothing");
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

/// #137 T137-10: with `commit: true`, the release commit records every move as a rename.
#[test]
fn bundle_pre_commit_records_moves_as_renames() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\ncommit: true\n");
    write_package_json(root, "0.9.0");
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A"));
    write_entry(root, "20260101000002-b.yml", &feat("Add feature B"));
    git(root, &["init", "-q"]);
    git(root, &["config", "user.email", "test@example.com"]);
    git(root, &["config", "user.name", "Test"]);
    git(root, &["config", "commit.gpgsign", "false"]);
    git(root, &["config", "core.hooksPath", "/dev/null"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "init"]);

    let output = run(root, &["bundle", "--pre", "rc"]);

    assert_exit(&output, 0);
    assert_eq!(
        git(root, &["log", "-1", "--format=%s"]).trim(),
        "chore: release 0.10.0-rc.1"
    );
    let stat = git(root, &["show", "--stat", "--format=", "-M", "HEAD"]);
    for name in ["20260101000001-a.yml", "20260101000002-b.yml"] {
        assert!(
            stat.lines()
                .any(|line| line.contains("=>") && line.contains(name)),
            "{name} must be recorded as a rename, got:\n{stat}"
        );
    }
    assert_eq!(git(root, &["status", "--porcelain"]), "", "nothing left");
}

/// #137 T137-15: a move that would overwrite a file already in `.changelogs/prerelease/`
/// is refused, naming both paths, before anything is written.
#[test]
fn bundle_pre_refuses_to_overwrite_a_carried_entry() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "current_version: \"1.0.0-rc.1\"\n");
    write_carried(root, "20260101000001-a.yml", &feat("Add feature A"));
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A again"));
    let before = snapshot(root);

    let output = run(root, &["bundle", "--pre", "rc"]);

    assert_exit(&output, 1);
    assert!(
        stderr(&output).contains(
            ".changelogs/prerelease/20260101000001-a.yml already exists; cannot move \
             .changelogs/20260101000001-a.yml into .changelogs/prerelease/"
        ),
        "got: {}",
        stderr(&output)
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
}

/// #137 T137-16: `--keep` writes the prerelease but moves no entry.
#[test]
fn bundle_pre_keep_leaves_entries_pending() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "current_version: \"0.9.0\"\n");
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A"));

    let output = run(root, &["bundle", "--pre", "rc", "--keep"]);

    assert_exit(&output, 0);
    assert!(read(root, "CHANGELOG.md").contains("## [0.10.0-rc.1]"));
    assert!(root.join(".changelogs/20260101000001-a.yml").exists());
    assert!(!root.join(".changelogs/prerelease").exists());
}

/// #137 T137-15: a changelog path that is also a move target lies inside
/// `.changelogs/prerelease/`, so it is refused before anything is written, even though
/// the target does not exist yet.
#[test]
fn bundle_pre_refuses_to_move_an_entry_onto_the_changelog_path() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(
        root,
        "current_version: \"0.9.0\"\nchangelog_path: .changelogs/prerelease/a.yml\n",
    );
    write_entry(root, "a.yml", &feat("Add feature A"));
    let before = snapshot(root);

    let output = run(root, &["bundle", "--pre", "rc"]);

    assert_exit(&output, 1);
    assert!(
        stderr(&output).contains(
            "Invalid changelog_path: .changelogs/prerelease/a.yml: must not be inside \
             .changelogs/prerelease/, where carried entries live"
        ),
        "got: {}",
        stderr(&output)
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
}

/// #137 T137-15: a `.changelogs/prerelease` that is not a real directory (here a dangling
/// symlink) is refused before `CHANGELOG.md` or `package.json` is written.
#[cfg(unix)]
#[test]
fn bundle_pre_refuses_a_prerelease_path_that_is_not_a_directory() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\n");
    write_package_json(root, "0.9.0");
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A"));
    std::os::unix::fs::symlink("missing", root.join(".changelogs/prerelease")).unwrap();

    assert_pre_refused_unchanged(root, &[NOT_A_REAL_DIRECTORY]);
}

/// #137 T137-1 (E22): an empty `.changelogs/prerelease/` counts as no carried entries,
/// and a final bundle removes it.
#[test]
fn bundle_final_removes_an_empty_prerelease_directory() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "current_version: \"0.9.0\"\n");
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A"));
    fs::create_dir_all(root.join(".changelogs/prerelease")).unwrap();

    let output = run(root, &["bundle"]);

    assert_exit(&output, 0);
    assert_eq!(
        listed(&read(root, "CHANGELOG.md"), "0.10.0"),
        names(&["Add feature A"])
    );
    assert!(
        !root.join(".changelogs/prerelease").exists(),
        "the empty prerelease directory must be removed"
    );
}

/// #137 T137-1 (E22): a final bundle keeps `.changelogs/prerelease/` while it holds a
/// file that is not an entry.
#[test]
fn bundle_final_keeps_a_prerelease_directory_with_a_non_entry_file() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "current_version: \"1.0.0-rc.1\"\n");
    write_entry(root, "20260101000002-c.yml", &fix("Fix crash C"));
    write_carried(root, "20260101000001-a.yml", &feat("Add feature A"));
    fs::write(root.join(".changelogs/prerelease/.gitkeep"), "").unwrap();

    let output = run(root, &["bundle"]);

    assert_exit(&output, 0);
    assert!(!root
        .join(".changelogs/prerelease/20260101000001-a.yml")
        .exists());
    assert!(root.join(".changelogs/prerelease/.gitkeep").exists());
}

/// Asserts `bundle --pre rc` in `root` exits 1, its error contains every one of `needles`,
/// and the tree is byte-identical afterwards.
fn assert_pre_refused_unchanged(root: &Path, needles: &[&str]) {
    let before = snapshot(root);

    let output = run(root, &["bundle", "--pre", "rc"]);

    assert_exit(&output, 1);
    for needle in needles {
        assert!(
            stderr(&output).contains(needle),
            "the error names {needle}, got: {}",
            stderr(&output)
        );
    }
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
}

/// #137 R4 (T137-15): a changelog path under a move target would make the target a
/// directory, so the move would fail after `CHANGELOG.md` and `package.json` were written.
/// It lies inside `.changelogs/prerelease/`, so it is refused first.
#[test]
fn bundle_pre_refuses_a_changelog_path_under_a_move_target() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(
        root,
        "version_files: [package.json]\nchangelog_path: .changelogs/prerelease/a.yml/CHANGELOG.md\n",
    );
    write_package_json(root, "0.9.0");
    write_entry(root, "a.yml", &feat("Add feature A"));

    assert_pre_refused_unchanged(
        root,
        &[
            "Invalid changelog_path: .changelogs/prerelease/a.yml/CHANGELOG.md: must not be \
           inside .changelogs/prerelease/, where carried entries live",
        ],
    );
}

/// #137 R4 (T137-15): a changelog path through a symlinked directory resolves inside
/// `.changelogs/prerelease/`, even before that directory exists, so it is refused.
#[cfg(unix)]
#[test]
fn bundle_pre_refuses_a_changelog_path_through_a_symlinked_alias() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(
        root,
        "version_files: [package.json]\nchangelog_path: alias/a.yml\n",
    );
    write_package_json(root, "0.9.0");
    write_entry(root, "a.yml", &feat("Add feature A"));
    std::os::unix::fs::symlink(".changelogs/prerelease", root.join("alias")).unwrap();

    assert_pre_refused_unchanged(
        root,
        &[
            "Invalid changelog_path: alias/a.yml: must not be inside .changelogs/prerelease/, \
           where carried entries live",
        ],
    );
}

/// #137 R4 (T137-15): the inside-prerelease error names the configured changelog path,
/// the one the user has to change, not the path it resolves to.
#[cfg(unix)]
#[test]
fn bundle_pre_names_the_configured_changelog_path_of_an_aliased_clash() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(
        root,
        "version_files: [package.json]\nchangelog_path: alias/a.yml\n",
    );
    write_package_json(root, "0.9.0");
    write_entry(root, "a.yml", &feat("Add feature A"));
    fs::create_dir_all(root.join(".changelogs/prerelease")).unwrap();
    std::os::unix::fs::symlink(".changelogs/prerelease", root.join("alias")).unwrap();

    assert_pre_refused_unchanged(
        root,
        &[
            "Invalid changelog_path: alias/a.yml: must not be inside .changelogs/prerelease/, \
           where carried entries live",
        ],
    );
}

/// #137 R4 (T137-15): a changelog path that is a dangling symlink to a move target is
/// written through the link, so it resolves inside `.changelogs/prerelease/` and is refused.
#[cfg(unix)]
#[test]
fn bundle_pre_refuses_a_dangling_changelog_symlink_to_a_move_target() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(
        root,
        "version_files: [package.json]\nchangelog_path: NOTES.md\n",
    );
    write_package_json(root, "0.9.0");
    write_entry(root, "a.yml", &feat("Add feature A"));
    fs::create_dir_all(root.join(".changelogs/prerelease")).unwrap();
    std::os::unix::fs::symlink(".changelogs/prerelease/a.yml", root.join("NOTES.md")).unwrap();

    assert_pre_refused_unchanged(
        root,
        &[
            "Invalid changelog_path: NOTES.md: must not be inside .changelogs/prerelease/, \
           where carried entries live",
        ],
    );
}

/// #137 R4: a changelog path in a symlink cycle cannot resolve; the error names it rather
/// than a bare `Too many levels of symbolic links`, and nothing is written.
#[cfg(unix)]
#[test]
fn bundle_pre_names_a_changelog_path_in_a_symlink_cycle() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(
        root,
        "version_files: [package.json]\nchangelog_path: NOTES.md\n",
    );
    write_package_json(root, "0.9.0");
    write_entry(root, "a.yml", &feat("Add feature A"));
    std::os::unix::fs::symlink("LOOP.md", root.join("NOTES.md")).unwrap();
    std::os::unix::fs::symlink("NOTES.md", root.join("LOOP.md")).unwrap();

    assert_pre_refused_unchanged(root, &["NOTES.md"]);
}

/// #137 R4 (T137-15): a move target under the changelog path needs the changelog to be a
/// directory, so the move fails after the changelog was written as a file.
#[test]
fn bundle_pre_refuses_a_move_target_under_the_changelog_path() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(
        root,
        "version_files: [package.json]\nchangelog_path: .changelogs/prerelease\n",
    );
    write_package_json(root, "0.9.0");
    write_entry(root, "a.yml", &feat("Add feature A"));

    assert_pre_refused_unchanged(root, &[".changelogs/prerelease", ".changelogs/a.yml"]);
}

/// #137 R4: even without any moves, the prerelease directory path is reserved.
#[test]
fn bundle_final_refuses_to_write_the_changelog_as_the_prerelease_directory() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(
        root,
        "version_files: [package.json]\nchangelog_path: .changelogs/prerelease\n",
    );
    write_package_json(root, "0.9.0");
    write_entry(root, "a.yml", &feat("Add feature A"));
    let before = snapshot(root);

    let output = run(root, &["bundle"]);

    assert_exit(&output, 1);
    assert!(
        stderr(&output).contains(
            "Invalid changelog_path: .changelogs/prerelease: \
             must not replace the directory where carried entries live"
        ),
        "got: {}",
        stderr(&output)
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
}

/// #137 R4 (T137-7): a regular file at `.changelogs/prerelease` is refused before carried
/// entries are read, with a message that names the path and the remedy.
#[test]
fn bundle_pre_names_a_regular_file_at_the_prerelease_path() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\n");
    write_package_json(root, "0.9.0");
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A"));
    fs::write(root.join(".changelogs/prerelease"), "not a directory\n").unwrap();

    assert_pre_refused_unchanged(root, &[NOT_A_REAL_DIRECTORY]);
}

/// #137 R4 (T137-7): a final bundle cannot read carried entries from a regular file at
/// `.changelogs/prerelease`, and its error names the path.
#[test]
fn bundle_final_names_a_regular_file_at_the_prerelease_path() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\n");
    write_package_json(root, "0.9.0");
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A"));
    fs::write(root.join(".changelogs/prerelease"), "not a directory\n").unwrap();
    let before = snapshot(root);

    let output = run(root, &["bundle"]);

    assert_exit(&output, 1);
    assert!(
        stderr(&output).contains(NOT_A_REAL_DIRECTORY),
        "got: {}",
        stderr(&output)
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
}

/// #137 R6 (T137-15): a pending entry that is a symlink with a relative target would
/// dangle once moved into `.changelogs/prerelease/`, since the target is then resolved from
/// there. Moved entries must be regular files, so it is refused before any write.
#[cfg(unix)]
#[test]
fn bundle_pre_refuses_an_entry_symlink_whose_relative_target_would_break() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\n");
    write_package_json(root, "0.9.0");
    fs::create_dir_all(root.join("shared")).unwrap();
    fs::write(root.join("shared/e1.yml"), feat("Add feature A")).unwrap();
    fs::create_dir_all(root.join(".changelogs")).unwrap();
    std::os::unix::fs::symlink("../shared/e1.yml", root.join(".changelogs/e1.yml")).unwrap();

    assert_pre_refused_unchanged(
        root,
        &[
            "IO error: .changelogs/e1.yml is a symbolic link; pending entries must be regular \
           files to be carried into .changelogs/prerelease/. Replace it with a copy of its \
           target, then run this again",
        ],
    );
}

/// #137 R6 (T137-15): an entry symlink with an absolute target is refused too: moved
/// entries must be regular files, whatever the target.
#[cfg(unix)]
#[test]
fn bundle_pre_refuses_an_entry_symlink_with_an_absolute_target() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\n");
    write_package_json(root, "0.9.0");
    fs::create_dir_all(root.join("shared")).unwrap();
    fs::write(root.join("shared/e1.yml"), feat("Add feature A")).unwrap();
    fs::create_dir_all(root.join(".changelogs")).unwrap();
    std::os::unix::fs::symlink(root.join("shared/e1.yml"), root.join(".changelogs/e1.yml"))
        .unwrap();

    assert_pre_refused_unchanged(
        root,
        &[
            "IO error: .changelogs/e1.yml is a symbolic link; pending entries must be regular \
           files to be carried into .changelogs/prerelease/",
        ],
    );
}

/// #137 R6 (T137-15): a pending entry that is a symlink to another pending entry would
/// dangle once both move into `.changelogs/prerelease/`, so the prerelease succeeds and
/// the final bundle fails. Moved entries must be regular files, whatever the target.
#[cfg(unix)]
#[test]
fn bundle_pre_refuses_an_entry_symlink_to_another_pending_entry() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\n");
    write_package_json(root, "0.9.0");
    write_entry(root, "20260101000002-b.yml", &fix("Fix crash B"));
    std::os::unix::fs::symlink(
        root.join(".changelogs/20260101000002-b.yml"),
        root.join(".changelogs/20260101000001-a.yml"),
    )
    .unwrap();

    assert_pre_refused_unchanged(
        root,
        &[
            "IO error: .changelogs/20260101000001-a.yml is a symbolic link; pending entries \
           must be regular files to be carried into .changelogs/prerelease/. Replace it \
           with a copy of its target, then run this again",
        ],
    );
}

/// #137 R4: a changelog inside `.changelogs/prerelease/` would be read back as a carried
/// entry, so `check` and the final bundle fail after the prerelease succeeded.
#[test]
fn bundle_pre_refuses_a_changelog_path_inside_the_prerelease_directory() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(
        root,
        "version_files: [package.json]\nchangelog_path: .changelogs/prerelease/history.yml\n",
    );
    write_package_json(root, "0.9.0");
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A"));

    assert_pre_refused_unchanged(
        root,
        &[
            "Invalid changelog_path: .changelogs/prerelease/history.yml: must not be inside \
           .changelogs/prerelease/, where carried entries live",
        ],
    );
}

/// #137 R4: a version file inside `.changelogs/prerelease/` is refused like a changelog
/// path there, before anything is written.
#[test]
fn bundle_pre_refuses_a_version_file_inside_the_prerelease_directory() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(
        root,
        "version_files: [.changelogs/prerelease/package.json]\n",
    );
    fs::create_dir_all(root.join(".changelogs/prerelease")).unwrap();
    write_package_json(&root.join(".changelogs/prerelease"), "0.9.0");
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A"));

    assert_pre_refused_unchanged(
        root,
        &[
            "Invalid version file: .changelogs/prerelease/package.json: must not be inside \
           .changelogs/prerelease/, where carried entries live",
        ],
    );
}

/// #137 R4: the final bundle moves nothing, but a changelog it writes inside
/// `.changelogs/prerelease/` would still be read as a carried entry by the next command.
#[test]
fn bundle_final_refuses_a_changelog_path_inside_the_prerelease_directory() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(
        root,
        "version_files: [package.json]\nchangelog_path: .changelogs/prerelease/history.yml\n",
    );
    write_package_json(root, "0.9.0");
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A"));
    let before = snapshot(root);

    let output = run(root, &["bundle"]);

    assert_exit(&output, 1);
    assert!(
        stderr(&output).contains(
            "Invalid changelog_path: .changelogs/prerelease/history.yml: must not be inside \
             .changelogs/prerelease/, where carried entries live"
        ),
        "got: {}",
        stderr(&output)
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
}

/// #137 R4: the inside-prerelease rule compares resolved paths, so a symlinked changelog
/// path outside `.changelogs/prerelease/` still round-trips through a prerelease and the
/// final release. A symlinked `.changelogs/prerelease` itself is refused: it must be a real
/// directory.
#[cfg(unix)]
#[test]
fn bundle_pre_and_final_work_through_symlinks_outside_the_prerelease_directory() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(
        root,
        "version_files: [package.json]\nchangelog_path: NOTES.md\n",
    );
    write_package_json(root, "0.9.0");
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A"));
    fs::create_dir_all(root.join("carried")).unwrap();
    fs::create_dir_all(root.join("docs")).unwrap();
    std::os::unix::fs::symlink("../carried", root.join(".changelogs/prerelease")).unwrap();
    std::os::unix::fs::symlink("docs/CHANGELOG.md", root.join("NOTES.md")).unwrap();

    assert_pre_refused_unchanged(root, &[NOT_A_REAL_DIRECTORY]);

    fs::remove_file(root.join(".changelogs/prerelease")).unwrap();
    let pre = run(root, &["bundle", "--pre", "rc"]);
    assert_exit(&pre, 0);
    assert_eq!(carried_names(root), names(&["20260101000001-a.yml"]));

    write_entry(root, "20260101000002-b.yml", &fix("Fix crash B"));
    let fin = run(root, &["bundle"]);
    assert_exit(&fin, 0);
    assert_eq!(
        sorted(listed(&read(root, "docs/CHANGELOG.md"), "0.10.0")),
        names(&["Add feature A", "Fix crash B"])
    );
}

/// #137 R4: writing the changelog into a pending entry would move corrupted bytes.
#[test]
fn bundle_pre_refuses_a_changelog_path_that_is_a_pending_entry() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(
        root,
        "version_files: [package.json]\nchangelog_path: .changelogs/change.yml\n",
    );
    write_package_json(root, "1.0.0");
    write_entry(root, "change.yml", &fix("Fix crash"));

    assert_pre_refused_unchanged(
        root,
        &["Invalid changelog_path", ".changelogs/change.yml", "entry"],
    );
}

/// #137 R4: a hard link is a second path to the same file, so a changelog hard-linked to a
/// pending entry would rewrite that entry and carry the corrupted bytes.
#[cfg(unix)]
#[test]
fn bundle_pre_refuses_a_changelog_hard_linked_to_a_pending_entry() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\n");
    write_package_json(root, "1.0.0");
    write_entry(root, "e1.yml", &fix("Fix crash"));
    fs::hard_link(root.join(".changelogs/e1.yml"), root.join("CHANGELOG.md")).unwrap();

    assert_pre_refused_unchanged(
        root,
        &[
            "Invalid changelog_path",
            "CHANGELOG.md: must not overwrite the pending entry",
            "e1.yml",
        ],
    );
}

/// #137 R4: a version file hard-linked to a pending entry would rewrite that entry. JSON is
/// YAML, so the one file is both a valid `package.json` and a valid entry.
#[cfg(unix)]
#[test]
fn bundle_pre_refuses_a_version_file_hard_linked_to_a_pending_entry() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\n");
    write_entry(
        root,
        "e1.yml",
        "{\"title\": \"Fix crash\", \"type\": \"fix\", \"bump\": \"patch\", \"version\": \"1.0.0\"}\n",
    );
    fs::hard_link(root.join(".changelogs/e1.yml"), root.join("package.json")).unwrap();

    assert_pre_refused_unchanged(
        root,
        &[
            "Invalid version file",
            "package.json: must not overwrite the pending entry",
            "e1.yml",
        ],
    );
}

/// #137 R4: outputs are compared with pending entries by file identity, not by content, so
/// a separate changelog that happens to hold an entry's bytes is still written.
#[test]
fn bundle_pre_writes_a_separate_changelog_with_the_same_content_as_an_entry() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\n");
    write_package_json(root, "1.0.0");
    write_entry(root, "e1.yml", &fix("Fix crash"));
    fs::write(root.join("CHANGELOG.md"), fix("Fix crash")).unwrap();

    let output = run(root, &["bundle", "--pre", "rc"]);

    assert_exit(&output, 0);
    assert_eq!(
        listed(&read(root, "CHANGELOG.md"), "1.0.1-rc.1"),
        names(&["Fix crash"])
    );
    assert_eq!(
        read(root, ".changelogs/prerelease/e1.yml"),
        fix("Fix crash"),
        "the entry is carried unchanged"
    );
}

/// #137 R4: a `.changelogs/prerelease` symlink back to `.changelogs/` would make both entry
/// sets the same files, so a final bundle would delete each twice and fail after writing
/// the release. Like any symlink there, it is refused before anything is written.
#[cfg(unix)]
#[test]
fn bundle_final_refuses_a_carried_directory_that_aliases_the_pending_directory() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\n");
    write_package_json(root, "1.0.1-rc.1");
    write_entry(root, "change.yml", &fix("Fix crash"));
    std::os::unix::fs::symlink(".", root.join(".changelogs/prerelease")).unwrap();
    let before = snapshot(root);

    let output = run(root, &["bundle"]);

    assert_exit(&output, 1);
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
    assert!(
        stderr(&output).contains(NOT_A_REAL_DIRECTORY),
        "got: {}",
        stderr(&output)
    );
}

/// #137 R6, ADR-016: a pending entry that is a FIFO is refused without being read, so
/// `bundle` neither blocks on it nor moves it into `.changelogs/prerelease/`.
#[cfg(unix)]
#[test]
fn bundle_pre_refuses_a_pending_entry_that_is_a_fifo() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\n");
    write_package_json(root, "0.9.0");
    let fifo = root.join(".changelogs/20260101000001-a.yml");
    match Command::new("mkfifo").arg(&fifo).status() {
        Ok(status) if status.success() => {}
        other => {
            eprintln!("skipped: mkfifo is unavailable ({other:?})");
            return;
        }
    }
    let before = snapshot(root);

    let output = run_within_10s(root, &["bundle", "--pre", "rc"]);

    assert_exit(&output, 1);
    for needle in [".changelogs/20260101000001-a.yml", "not a regular file"] {
        assert!(
            stderr(&output).contains(needle),
            "the error names {needle}, got: {}",
            stderr(&output)
        );
    }
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
}

/// Like `run`, but a run still going after 10 s is killed and fails the test, so a
/// command that blocks (for example on a FIFO) fails instead of hanging CI.
#[cfg(unix)]
fn run_within_10s(dir: &Path, args: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_logcraft"))
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn logcraft");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while child.try_wait().expect("poll logcraft").is_none() {
        if std::time::Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("logcraft {args:?} still running after 10 s; killed it");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    child.wait_with_output().expect("collect logcraft output")
}

/// #137 R4: a final release with only carried entries refuses a changelog path inside
/// `.changelogs/prerelease/` before it reads the misplaced changelog there as an entry.
#[test]
fn bundle_final_refuses_an_existing_changelog_inside_the_prerelease_directory() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(
        root,
        "version_files: [package.json]\nchangelog_path: .changelogs/prerelease/history.yml\n",
    );
    write_package_json(root, "1.0.0-rc.1");
    write_carried(root, "20260101000001-a.yml", &feat("Add feature A"));
    fs::write(
        root.join(".changelogs/prerelease/history.yml"),
        "# Changelog\n\n## [1.0.0-rc.1] - 2026-01-01\n\n### Features\n\n- Add feature A\n",
    )
    .unwrap();
    let before = snapshot(root);

    let output = run(root, &["bundle"]);

    assert_exit(&output, 1);
    assert!(
        stderr(&output).contains(
            "Invalid changelog_path: .changelogs/prerelease/history.yml: must not be inside \
             .changelogs/prerelease/, where carried entries live"
        ),
        "got: {}",
        stderr(&output)
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
}

/// #137 R4: a version file configured inside an absent `.changelogs/prerelease/` is
/// refused for where it lies, not reported as a missing file.
#[test]
fn bundle_pre_refuses_a_version_file_inside_an_absent_prerelease_directory() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(
        root,
        "version_files: [.changelogs/prerelease/package.json]\n",
    );
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A"));

    assert_pre_refused_unchanged(
        root,
        &[
            "Invalid version file: .changelogs/prerelease/package.json: must not be inside \
           .changelogs/prerelease/, where carried entries live",
        ],
    );
}

/// #137 R4 (T137-10): with `commit: true`, a symlinked `.changelogs/prerelease` made the
/// final bundle commit the changelog and version bump but leave the carried entry's
/// deletion unstaged, since git tracks the link, not the entries behind it. It is
/// refused before anything is read or written.
#[cfg(unix)]
#[test]
fn bundle_final_with_commit_refuses_a_symlinked_prerelease_directory() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\ncommit: true\n");
    write_package_json(root, "0.10.0-rc.1");
    write_entry(root, "20260101000002-b.yml", &fix("Fix crash B"));
    fs::create_dir_all(root.join("carried")).unwrap();
    fs::write(
        root.join("carried/20260101000001-a.yml"),
        feat("Add feature A"),
    )
    .unwrap();
    std::os::unix::fs::symlink("../carried", root.join(".changelogs/prerelease")).unwrap();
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

    let output = run(root, &["bundle"]);

    assert_exit(&output, 1);
    assert!(
        stderr(&output).contains(NOT_A_REAL_DIRECTORY),
        "got: {}",
        stderr(&output)
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
    assert_eq!(
        git(root, &["rev-parse", "HEAD"]),
        head,
        "nothing is committed"
    );
    assert_eq!(git(root, &["status", "--porcelain"]), "", "nothing is left");
}

/// #137 R4: a prerelease would move entries through a symlinked `.changelogs/prerelease`,
/// where git sees only the link, so `bundle --pre` refuses it before any write.
#[cfg(unix)]
#[test]
fn bundle_pre_refuses_a_symlinked_prerelease_directory() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\n");
    write_package_json(root, "0.9.0");
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A"));
    fs::create_dir_all(root.join("carried")).unwrap();
    std::os::unix::fs::symlink("../carried", root.join(".changelogs/prerelease")).unwrap();

    assert_pre_refused_unchanged(root, &[NOT_A_REAL_DIRECTORY]);
}

/// The JSON `status` reports, parsed.
fn status_json(dir: &Path) -> Value {
    let output = run(dir, &["status", "--format", "json"]);
    assert_exit(&output, 0);
    serde_json::from_str(&stdout(&output)).expect("status prints JSON")
}

/// #137 T137-16: a final `--keep` keeps every listed entry unreleased. Carried entries move
/// back to `.changelogs/`, so `status`, `version` and the next `bundle` treat them as
/// pending; left in `.changelogs/prerelease/` on a stable version, every one of them failed
/// with carried entries on a stable version.
#[test]
fn bundle_final_keep_moves_carried_entries_back_so_the_next_bundle_releases_them() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "version_files: [package.json]\n");
    write_package_json(root, "0.9.0");
    let gen_feat = run(
        root,
        &[
            "gen",
            "--title",
            "Add feature A",
            "--type",
            "feat",
            "--author",
            "a",
        ],
    );
    assert_exit(&gen_feat, 0);
    assert_exit(&run(root, &["bundle", "--pre", "rc"]), 0);
    let carried = carried_names(root);
    assert_eq!(carried.len(), 1, "got: {carried:?}");
    let name = &carried[0];
    let bytes = fs::read(root.join(".changelogs/prerelease").join(name)).unwrap();

    let keep = run(root, &["bundle", "--keep"]);

    assert_exit(&keep, 0);
    assert!(read(root, "package.json").contains("\"version\": \"0.10.0\""));
    assert_eq!(
        listed(&read(root, "CHANGELOG.md"), "0.10.0"),
        names(&["Add feature A (a)"])
    );
    assert_eq!(
        fs::read(root.join(".changelogs").join(name)).unwrap(),
        bytes,
        "the carried entry is back in .changelogs/, byte-identical"
    );
    assert!(
        !root.join(".changelogs/prerelease").exists(),
        "the emptied prerelease directory is removed"
    );
    assert!(
        stdout(&keep).contains("Moved 1 carried entry file(s) back to .changelogs/"),
        "got: {}",
        stdout(&keep)
    );
    let status = status_json(root);
    assert_eq!(status["pending"], 1, "got: {status}");
    assert_eq!(status["carried"], 0, "got: {status}");

    let gen_fix = run(
        root,
        &[
            "gen",
            "--title",
            "Fix crash B",
            "--type",
            "fix",
            "--author",
            "a",
        ],
    );
    assert_exit(&gen_fix, 0);
    let next = run(root, &["bundle"]);
    assert_exit(&next, 0);
    assert_eq!(
        sorted(listed(&read(root, "CHANGELOG.md"), "0.11.0")),
        names(&["Add feature A (a)", "Fix crash B (a)"])
    );
}

/// #137 T137-16: `--dry-run` with a final `--keep` names each carried entry it would move
/// back and changes nothing.
#[test]
fn bundle_final_keep_dry_run_lists_the_move_back_and_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "current_version: \"0.10.0-rc.1\"\n");
    write_carried(root, "20260101000001-a.yml", &feat("Add feature A"));
    write_carried(root, "20260101000002-b.yml", &fix("Fix crash B"));
    let before = snapshot(root);

    let output = run(root, &["bundle", "--keep", "--dry-run"]);

    assert_exit(&output, 0);
    assert!(
        stdout(&output).contains(
            "[dry-run] Would move 2 carried entry file(s) back to .changelogs/\n  \
             .changelogs/prerelease/20260101000001-a.yml\n  \
             .changelogs/prerelease/20260101000002-b.yml\n"
        ),
        "got: {}",
        stdout(&output)
    );
    assert_eq!(snapshot(root), before, "a dry run changes nothing");
}

/// #137 T137-16 (R6): moving a carried entry back never overwrites a pending entry of the
/// same name; the final `--keep` is refused, naming both paths, before anything is written.
#[test]
fn bundle_final_keep_refuses_to_move_a_carried_entry_onto_a_pending_entry() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "current_version: \"0.10.0-rc.1\"\n");
    write_carried(root, "20260101000001-a.yml", &feat("Add feature A"));
    write_entry(root, "20260101000001-a.yml", &feat("Add feature A again"));
    let before = snapshot(root);

    let output = run(root, &["bundle", "--keep"]);

    assert_exit(&output, 1);
    assert!(
        stderr(&output).contains(
            ".changelogs/20260101000001-a.yml already exists; cannot move \
             .changelogs/prerelease/20260101000001-a.yml into .changelogs/"
        ),
        "got: {}",
        stderr(&output)
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
}

/// #137 T137-16 (R4): a changelog path at a move-back target would be written, then
/// replaced by the carried entry moved onto it, so it is refused before anything is written.
#[test]
fn bundle_final_keep_refuses_to_move_a_carried_entry_onto_the_changelog_path() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(
        root,
        "current_version: \"0.10.0-rc.1\"\nchangelog_path: .changelogs/20260101000001-a.yml\n",
    );
    write_carried(root, "20260101000001-a.yml", &feat("Add feature A"));
    let before = snapshot(root);

    let output = run(root, &["bundle", "--keep"]);

    assert_exit(&output, 1);
    assert!(
        stderr(&output).contains(
            "Invalid changelog_path: .changelogs/20260101000001-a.yml: bundle would move \
             .changelogs/prerelease/20260101000001-a.yml onto it"
        ),
        "got: {}",
        stderr(&output)
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
}

/// #137 T137-16 (R6): a carried entry that is a symlink with a relative target would
/// dangle once moved back to `.changelogs/`, since the target is then resolved from there.
/// Moved entries must be regular files, so the final `--keep` is refused before any write.
#[cfg(unix)]
#[test]
fn bundle_final_keep_refuses_a_carried_entry_symlink() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_config(root, "current_version: \"0.10.0-rc.1\"\n");
    fs::create_dir_all(root.join("shared")).unwrap();
    fs::write(root.join("shared/a.yml"), feat("Add feature A")).unwrap();
    fs::create_dir_all(root.join(".changelogs/prerelease")).unwrap();
    std::os::unix::fs::symlink(
        "../../shared/a.yml",
        root.join(".changelogs/prerelease/20260101000001-a.yml"),
    )
    .unwrap();
    let before = snapshot(root);

    let output = run(root, &["bundle", "--keep"]);

    assert_exit(&output, 1);
    assert!(
        stderr(&output).contains(
            ".changelogs/prerelease/20260101000001-a.yml is a symbolic link; carried entries \
             must be regular files to be moved back to .changelogs/. Replace it with a copy \
             of its target, then run this again"
        ),
        "got: {}",
        stderr(&output)
    );
    assert_eq!(snapshot(root), before, "a refused bundle changes nothing");
}
