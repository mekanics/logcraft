//! Computed prereleases (`--pre <ID>`) and carried entries in `.changelogs/prerelease/`.
//! Issue #137.

use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use serde_json::Value;
use tempfile::TempDir;

const FEAT: &str = "title: Add a feature\ntype: feat\nbump: minor\n";
const BREAKING: &str = "title: Drop the old flag\ntype: breaking\nbump: major\n";
const FIX: &str = "title: Fix a crash\ntype: fix\nbump: patch\n";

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

fn parse_json(output: &Output) -> Value {
    let text = stdout(output);
    serde_json::from_str(text.trim_end())
        .unwrap_or_else(|err| panic!("stdout is not one JSON value ({err}):\n{text}"))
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

/// #137 T137-2: `version --format json` follows the next-version table, resetting the
/// counter when the base changes.
#[test]
fn version_json_follows_the_prerelease_table() {
    let rows: [(&str, &[&str], &[&str]); 6] = [
        ("0.9.0", &[FEAT], &["--pre", "rc"]),
        ("0.10.0-rc.1", &[FEAT], &["--pre", "rc"]),
        ("0.10.0-rc.2", &[FEAT, BREAKING], &["--pre", "rc"]),
        ("1.0.0-beta.3", &[BREAKING], &["--pre", "rc"]),
        ("1.0.0-alpha", &[BREAKING], &["--pre", "alpha"]),
        ("1.0.0-rc.2", &[BREAKING], &[]),
    ];
    let expected = [
        ("0.10.0-rc.1", "minor"),
        ("0.10.0-rc.2", "minor"),
        ("1.0.0-rc.1", "major"),
        ("1.0.0-rc.1", "major"),
        ("1.0.0-alpha.1", "major"),
        ("1.0.0", "major"),
    ];
    for ((current, entries, pre), (next, bump)) in rows.iter().zip(expected) {
        let dir = TempDir::new().unwrap();
        write_config(dir.path(), &format!("current_version: \"{current}\"\n"));
        for (i, yaml) in entries.iter().enumerate() {
            write_entry(dir.path(), &format!("2026010100000{i}-entry.yml"), yaml);
        }
        let mut args = vec!["version", "--format", "json"];
        args.extend_from_slice(pre);

        let output = run(dir.path(), &args);

        assert_eq!(
            output.status.code(),
            Some(0),
            "{current} {pre:?}: {}",
            stderr(&output)
        );
        let value = parse_json(&output);
        assert_eq!(value["current_version"], *current, "{current} {pre:?}");
        assert_eq!(value["next_version"], next, "{current} {pre:?}");
        assert_eq!(value["bump"], bump, "{current} {pre:?}");
    }
}

/// #137 T137-2: `--pre beta` from `1.0.0-rc.1` would go backwards, so it exits 1 and prints nothing.
#[test]
fn version_pre_refuses_an_identifier_that_is_not_newer() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "current_version: \"1.0.0-rc.1\"\n");
    write_entry(dir.path(), "20260101000001-breaking.yml", BREAKING);

    let output = run(
        dir.path(),
        &["version", "--format", "json", "--pre", "beta"],
    );

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output)
            .contains("1.0.0-beta.1 would not be newer than 1.0.0-rc.1; use a later identifier"),
        "got: {}",
        stderr(&output)
    );
}

/// #137 T137-3: with only carried entries, `version --pre` has nothing new to ship and
/// fails like `bundle --pre` would; plain `version` predicts the final release.
#[test]
fn version_with_only_carried_entries_refuses_pre_and_predicts_the_final_release() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "current_version: \"1.0.0-rc.1\"\n");
    write_carried(dir.path(), "20260101000001-feat.yml", FEAT);

    let pre = run(dir.path(), &["version", "--pre", "rc"]);
    assert_eq!(pre.status.code(), Some(1), "{}", stderr(&pre));
    assert_eq!(stdout(&pre), "");
    assert!(
        stderr(&pre).contains("No unreleased entries"),
        "got: {}",
        stderr(&pre)
    );

    let plain = run(dir.path(), &["version"]);
    assert_eq!(plain.status.code(), Some(0), "{}", stderr(&plain));
    assert_eq!(stdout(&plain), "1.0.0\n");
}

/// #137 T137-3 (R5): `version --pre` with no pending entries is NoEntries even when the listed
/// version file is missing, so a broken version source cannot mask the empty set.
#[test]
fn version_pre_with_no_pending_entries_is_no_entries_before_reading_a_missing_version_file() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "version_files: [package.json]\n");
    write_carried(dir.path(), "20260101000001-feat.yml", FEAT);

    let output = run(dir.path(), &["version", "--pre", "rc"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("No unreleased entries"),
        "got: {}",
        stderr(&output)
    );
}

/// #137 T137-3 (R5): `version --pre` with no pending entries is NoEntries even when a carried
/// entry file is malformed, so `--pre` never reads `.changelogs/prerelease/` for nothing.
#[test]
fn version_pre_with_no_pending_entries_is_no_entries_before_reading_carried_entries() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "current_version: \"1.0.0-rc.1\"\n");
    write_carried(dir.path(), "bad.yml", "title: [unclosed\n");

    let output = run(dir.path(), &["version", "--pre", "rc"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("No unreleased entries"),
        "got: {}",
        stderr(&output)
    );
}

/// #137 T137-4: carried entries with `package.json` hand-edited back to a stable version
/// are refused, not folded into a patch release.
#[test]
fn version_refuses_carried_entries_on_a_stable_version_file() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "version_files: [package.json]\n");
    fs::write(
        dir.path().join("package.json"),
        "{\"name\":\"x\",\"version\":\"1.0.0\"}\n",
    )
    .unwrap();
    write_entry(dir.path(), "20260101000002-fix.yml", FIX);
    write_carried(dir.path(), "20260101000001-feat.yml", FEAT);

    let output = run(dir.path(), &["version"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    let err = stderr(&output);
    assert!(
        err.contains(
            ".changelogs/prerelease/ holds 1 entry but the current version 1.0.0 in package.json is not a prerelease; bundle the final release explicitly or move the entries back to .changelogs/"
        ),
        "got: {err}"
    );
}

/// #137 T137-5: with no version files the remedy names `current_version` in the config,
/// not a version file that does not exist.
#[test]
fn version_refuses_carried_entries_on_a_stable_config_version() {
    let dir = TempDir::new().unwrap();
    write_config(
        dir.path(),
        "version_files: []\ncurrent_version: \"1.0.0\"\n",
    );
    write_entry(dir.path(), "20260101000002-fix.yml", FIX);
    write_carried(dir.path(), "20260101000001-feat.yml", FEAT);

    let output = run(dir.path(), &["version"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    let err = stderr(&output);
    assert!(
        err.contains(
            ".changelogs/prerelease/ holds 1 entry but current_version 1.0.0 in .changelogs/config.yml is not a prerelease"
        ),
        "got: {err}"
    );
    assert!(
        err.contains("set it to the last prerelease you bundled"),
        "got: {err}"
    );
}

/// #137: `--pre` must start with a letter, so `--pre 1x` cannot produce `1.1.0-1x.1`.
#[test]
fn version_pre_rejects_an_identifier_that_does_not_start_with_a_letter() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "current_version: \"1.0.0\"\n");
    write_entry(dir.path(), "20260101000001-feat.yml", FEAT);

    let output = run(dir.path(), &["version", "--pre", "1x"]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("--pre must start with a letter"),
        "got: {}",
        stderr(&output)
    );
}

/// #137 T137-4: `status` refuses carried entries on a stable `package.json`, in text and
/// JSON, instead of reporting a patch release.
#[test]
fn status_refuses_carried_entries_on_a_stable_version_file() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "version_files: [package.json]\n");
    fs::write(
        dir.path().join("package.json"),
        "{\"name\":\"x\",\"version\":\"1.0.0\"}\n",
    )
    .unwrap();
    write_carried(dir.path(), "20260101000001-feat.yml", FEAT);

    for format in ["text", "json"] {
        let output = run(dir.path(), &["status", "--format", format]);

        assert_eq!(
            output.status.code(),
            Some(1),
            "{format}: {}",
            stderr(&output)
        );
        assert_eq!(stdout(&output), "", "{format}");
        assert!(
            stderr(&output).contains(".changelogs/prerelease/"),
            "{format}: {}",
            stderr(&output)
        );
    }
}

/// Two carried features and one carried fix on `0.10.0-rc.2`, with nothing pending.
fn rc_with_only_carried_entries() -> TempDir {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "version_files: [package.json]\n");
    fs::write(
        dir.path().join("package.json"),
        "{\"name\":\"x\",\"version\":\"0.10.0-rc.2\"}\n",
    )
    .unwrap();
    write_carried(dir.path(), "20260101000001-feat.yml", FEAT);
    write_carried(
        dir.path(),
        "20260101000002-feat.yml",
        "title: Add another feature\ntype: feat\nbump: minor\n",
    );
    write_carried(dir.path(), "20260101000003-fix.yml", FIX);
    dir
}

/// #137 T137-11: carried entries are counted apart from pending ones, and the next
/// version is the final release they wait for.
#[test]
fn status_json_counts_carried_entries_apart_from_pending() {
    let dir = rc_with_only_carried_entries();

    let output = run(dir.path(), &["status", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let value = parse_json(&output);
    assert_eq!(value["pending"], 0);
    assert_eq!(value["carried"], 3);
    assert_eq!(value["bump"], "minor");
    assert_eq!(value["current_version"], "0.10.0-rc.2");
    assert_eq!(value["next_version"], "0.10.0");
}

/// #137 T137-12: text `status` shows the carried count and the next version rather than
/// `(none)` when only carried entries wait.
#[test]
fn status_text_shows_carried_entries_instead_of_none() {
    let dir = rc_with_only_carried_entries();

    let output = run(dir.path(), &["status"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("Carried from prereleases: 3"), "{text}");
    assert!(
        text.lines()
            .any(|line| line == "Next version: 0.10.0 (minor bump)"),
        "{text}"
    );
    assert!(!text.contains("(none)"), "{text}");
}

/// #137 T137-13: `list` shows carried entries, flagged in JSON and grouped after the
/// pending ones in text.
#[test]
fn list_includes_carried_entries_after_pending_ones() {
    let dir = TempDir::new().unwrap();
    write_entry(dir.path(), "20260101000003-fix.yml", FIX);
    write_carried(dir.path(), "20260101000001-feat.yml", FEAT);
    write_carried(dir.path(), "20260101000002-breaking.yml", BREAKING);

    let output = run(dir.path(), &["list", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let value = parse_json(&output);
    let entries = value["entries"].as_array().expect("entries is an array");
    assert_eq!(entries.len(), 3, "{value}");
    let carried: Vec<&str> = entries
        .iter()
        .filter(|entry| entry["carried"] == true)
        .map(|entry| entry["file"].as_str().unwrap())
        .collect();
    assert_eq!(
        carried,
        [
            ".changelogs/prerelease/20260101000001-feat.yml",
            ".changelogs/prerelease/20260101000002-breaking.yml",
        ]
    );
    let pending: Vec<&Value> = entries
        .iter()
        .filter(|entry| entry["carried"] == false)
        .collect();
    assert_eq!(pending.len(), 1, "{value}");
    assert_eq!(pending[0]["file"], ".changelogs/20260101000003-fix.yml");

    let output = run(dir.path(), &["list"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    let pending_at = text.find("Fix a crash").expect("pending entry listed");
    let heading_at = text
        .find("Carried from prereleases")
        .unwrap_or_else(|| panic!("no carried heading in:\n{text}"));
    let carried_at = text.find("Add a feature").expect("carried entry listed");
    assert!(pending_at < heading_at && heading_at < carried_at, "{text}");
    assert!(text.contains("Drop the old flag"), "{text}");
}

/// #137 R4: `status`, `list` and `version` read carried entries the way `bundle` does, so
/// a symlinked `.changelogs/prerelease` fails them with the same message rather than
/// reporting entries that the final bundle refuses to release.
#[cfg(unix)]
#[test]
fn status_list_and_version_refuse_a_symlinked_prerelease_directory() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "current_version: \"0.10.0-rc.1\"\n");
    write_entry(dir.path(), "20260101000002-fix.yml", FIX);
    fs::create_dir_all(dir.path().join("carried")).unwrap();
    fs::write(dir.path().join("carried/20260101000001-feat.yml"), FEAT).unwrap();
    std::os::unix::fs::symlink("../carried", dir.path().join(".changelogs/prerelease")).unwrap();

    for command in ["status", "list", "version"] {
        let output = run(dir.path(), &[command]);

        assert_eq!(
            output.status.code(),
            Some(1),
            "{command}: {}",
            stdout(&output)
        );
        assert!(
            stderr(&output).contains(
                "IO error: .changelogs/prerelease must be a real directory, not a symbolic \
                 link or a file; replace it with a directory, then run this again"
            ),
            "{command}: {}",
            stderr(&output)
        );
    }
}
