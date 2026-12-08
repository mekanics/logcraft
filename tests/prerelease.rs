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
