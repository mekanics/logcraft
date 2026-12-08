//! `--format text|json` for `list`, `status`, and `version`, and the fail-closed
//! fixes that keep that JSON trustworthy. Issue #99.

use std::fs;
use std::path::Path;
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

fn assert_empty_stdout(output: &Output) {
    assert_eq!(stdout(output), "", "stdout must stay empty on failure");
}

/// #99 T1: `list --format json` reports each pending entry, and `author` / `issue_ref` are null when absent.
#[test]
fn list_json_includes_author_and_issue_ref_or_null() {
    let dir = TempDir::new().unwrap();
    write_entry(
        dir.path(),
        "20260101000001-with.yml",
        "title: Ship JSON output\ntype: feat\nbump: minor\nauthor: Ada Lovelace\nissue_ref: \"#99\"\n",
    );
    write_entry(
        dir.path(),
        "20260101000002-without.yml",
        "title: Quiet the warning\ntype: fix\nbump: patch\n",
    );

    let output = run(dir.path(), &["list", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let value = parse_json(&output);
    let entries = value["entries"].as_array().expect("entries is an array");
    assert_eq!(entries.len(), 2);

    assert_eq!(entries[0]["file"], ".changelogs/20260101000001-with.yml");
    assert_eq!(entries[0]["title"], "Ship JSON output");
    assert_eq!(entries[0]["type"], "feat");
    assert_eq!(entries[0]["bump"], "minor");
    assert_eq!(entries[0]["heading"], "Features");
    assert_eq!(entries[0]["author"], "Ada Lovelace");
    assert_eq!(entries[0]["issue_ref"], "#99");

    assert_eq!(entries[1]["file"], ".changelogs/20260101000002-without.yml");
    assert_eq!(entries[1]["title"], "Quiet the warning");
    assert_eq!(entries[1]["type"], "fix");
    assert_eq!(entries[1]["bump"], "patch");
    assert_eq!(entries[1]["heading"], "Fixes");
    assert!(
        entries[1].get("author").is_some(),
        "author must be present, got {}",
        entries[1]
    );
    assert!(entries[1]["author"].is_null(), "absent author is null");
    assert!(
        entries[1].get("issue_ref").is_some(),
        "issue_ref must be present, got {}",
        entries[1]
    );
    assert!(
        entries[1]["issue_ref"].is_null(),
        "absent issue_ref is null"
    );
}

/// #99 T2: `list --format json` with no entries is `{"entries": []}`.
#[test]
fn list_json_with_no_entries_is_an_empty_array() {
    let dir = TempDir::new().unwrap();
    let output = run(dir.path(), &["list", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(parse_json(&output), serde_json::json!({"entries": []}));
}

/// #99 T3: `status --format json` reports the count, the types, and the bumped next version.
#[test]
fn status_json_reports_bump_and_next_version() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "current_version: \"1.2.3\"\n");
    write_entry(
        dir.path(),
        "20260101000001-feat.yml",
        "title: Add a feature\ntype: feat\nbump: minor\nauthor: Ada\n",
    );
    write_entry(
        dir.path(),
        "20260101000002-fix.yml",
        "title: Fix a bug\ntype: fix\nbump: patch\nauthor: Ada\n",
    );

    let output = run(dir.path(), &["status", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let value = parse_json(&output);
    assert_eq!(value["pending"], 2);
    assert_eq!(value["by_type"]["feat"], 1);
    assert_eq!(value["by_type"]["fix"], 1);
    assert_eq!(value["by_type"].as_object().unwrap().len(), 2);
    assert_eq!(value["bump"], "minor");
    assert_eq!(value["current_version"], "1.2.3");
    assert_eq!(value["next_version"], "1.3.0");
}

/// #99 T4: with no pending entries, status JSON has a null bump and a null next version.
#[test]
fn status_json_with_no_entries_has_null_bump_and_next_version() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "current_version: \"1.2.3\"\n");

    let output = run(dir.path(), &["status", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let value = parse_json(&output);
    assert_eq!(value["pending"], 0);
    assert_eq!(value["by_type"], serde_json::json!({}));
    assert!(value["bump"].is_null(), "bump is null with nothing pending");
    assert_eq!(value["current_version"], "1.2.3");
    assert!(value["next_version"].is_null(), "next_version is null");
}

/// #99 T5: status JSON leaves the version null when none is configured, and still exits 0.
#[test]
fn status_json_with_no_version_source_exits_0_and_null_versions() {
    let dir = TempDir::new().unwrap();
    write_entry(
        dir.path(),
        "20260101000001-feat.yml",
        "title: Add a feature\ntype: feat\nbump: minor\nauthor: Ada\n",
    );

    let output = run(dir.path(), &["status", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let value = parse_json(&output);
    assert_eq!(value["bump"], "minor");
    assert!(value["current_version"].is_null());
    assert!(value["next_version"].is_null());
}

/// #99 T6: an unparseable current version is exit 1 and empty stdout, in text and JSON.
#[test]
fn status_unparseable_version_exits_1_with_empty_stdout() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "current_version: \"1.2.x\"\n");
    write_entry(
        dir.path(),
        "20260101000001-feat.yml",
        "title: Add a feature\ntype: feat\nbump: minor\nauthor: Ada\n",
    );

    for format in ["text", "json"] {
        let output = run(dir.path(), &["status", "--format", format]);
        assert_eq!(
            output.status.code(),
            Some(1),
            "{format}: {}",
            stderr(&output)
        );
        assert_empty_stdout(&output);
        assert!(
            stderr(&output).contains("1.2.x"),
            "{format} stderr must name the bad version, got: {}",
            stderr(&output)
        );
    }
}

/// #99 T7: a broken version file on `status --format json` is exit 1 and empty stdout.
#[test]
fn status_json_unknown_version_file_exits_1_with_empty_stdout() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "version_files:\n  - setup.py\n");

    let output = run(dir.path(), &["status", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_empty_stdout(&output);
}

/// #99 T8: `version --format json` uses `current_version`, `next_version`, and `bump`.
#[test]
fn version_json_reports_current_next_and_bump() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "current_version: \"1.2.3\"\n");
    write_entry(
        dir.path(),
        "20260101000001-feat.yml",
        "title: Add a feature\ntype: feat\nbump: minor\nauthor: Ada\n",
    );

    let output = run(dir.path(), &["version", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let value = parse_json(&output);
    assert_eq!(value["current_version"], "1.2.3");
    assert_eq!(value["next_version"], "1.3.0");
    assert_eq!(value["bump"], "minor");
}

/// #99 T9: `version` with no pending entries exits 1 and prints nothing, in text and JSON.
#[test]
fn version_with_no_entries_exits_1_with_empty_stdout() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "current_version: \"1.2.3\"\n");

    for format in ["text", "json"] {
        let output = run(dir.path(), &["version", "--format", format]);
        assert_eq!(
            output.status.code(),
            Some(1),
            "{format}: {}",
            stderr(&output)
        );
        assert_empty_stdout(&output);
        assert!(
            stderr(&output).contains("No unreleased entries"),
            "{format} stderr must name the empty set, got: {}",
            stderr(&output)
        );
    }
}

/// #99 T10: `version --format json` with an unparseable version exits 1 and prints nothing.
#[test]
fn version_json_unparseable_version_exits_1_with_empty_stdout() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "current_version: \"1.2.x\"\n");
    write_entry(
        dir.path(),
        "20260101000001-feat.yml",
        "title: Add a feature\ntype: feat\nbump: minor\nauthor: Ada\n",
    );

    let output = run(dir.path(), &["version", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_empty_stdout(&output);
}

/// #99 T11: an unknown `--format` exits 2 and names `text` and `json`. Bundle writes nothing.
#[test]
fn unknown_format_exits_2_and_names_text_and_json() {
    let dir = TempDir::new().unwrap();
    write_config(
        dir.path(),
        "current_version: \"1.2.3\"\nversion_files:\n  - Cargo.toml\n",
    );
    fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nname = \"sample\"\nversion = \"1.2.3\"\nedition = \"2021\"\n",
    )
    .unwrap();
    write_entry(
        dir.path(),
        "20260101000001-feat.yml",
        "title: Add a feature\ntype: feat\nbump: minor\nauthor: Ada\n",
    );
    let entry = dir.path().join(".changelogs/20260101000001-feat.yml");

    for command in ["list", "status", "version", "bundle"] {
        let output = run(dir.path(), &[command, "--format", "jsno"]);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{command}: {}",
            stderr(&output)
        );
        let err = stderr(&output);
        assert!(
            err.contains("text") && err.contains("json"),
            "{command} stderr must name text and json, got: {err}"
        );
    }

    assert!(entry.exists(), "a format typo must not delete the entry");
    assert!(
        !dir.path().join("CHANGELOG.md").exists(),
        "a format typo must not write the changelog"
    );
}

/// #99 T12: `bundle --format markdown` is still accepted.
#[test]
fn bundle_format_markdown_alias_is_accepted() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "current_version: \"1.2.3\"\n");
    write_entry(
        dir.path(),
        "20260101000001-feat.yml",
        "title: Add a feature\ntype: feat\nbump: minor\nauthor: Ada\n",
    );

    let output = run(dir.path(), &["bundle", "--format", "markdown", "--dry-run"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

/// #99 T13: `bundle --format json` prints one JSON value and writes nothing.
#[test]
fn bundle_json_prints_payload_and_writes_nothing() {
    let dir = TempDir::new().unwrap();
    write_config(
        dir.path(),
        "current_version: \"1.2.3\"\nversion_files:\n  - Cargo.toml\n",
    );
    let cargo = "[package]\nname = \"sample\"\nversion = \"1.2.3\"\nedition = \"2021\"\n";
    fs::write(dir.path().join("Cargo.toml"), cargo).unwrap();
    write_entry(
        dir.path(),
        "20260101000001-feat.yml",
        "title: Add a feature\ntype: feat\nbump: minor\nauthor: Ada\n",
    );
    let entry = dir.path().join(".changelogs/20260101000001-feat.yml");

    let output = run(dir.path(), &["bundle", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let value = parse_json(&output);
    assert_eq!(value["entries"][0]["type"], "feat");
    assert_eq!(
        value["entries"][0]["file"],
        ".changelogs/20260101000001-feat.yml"
    );
    assert!(entry.exists(), "json bundle must keep the entry file");
    assert!(
        !dir.path().join("CHANGELOG.md").exists(),
        "json bundle must not write the changelog"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("Cargo.toml")).unwrap(),
        cargo,
        "json bundle must not change Cargo.toml"
    );
}

/// #99 T14: `bundle --format json --dry-run` prints only the JSON payload.
#[test]
fn bundle_json_dry_run_prints_only_json() {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), "current_version: \"1.2.3\"\n");
    write_entry(
        dir.path(),
        "20260101000001-feat.yml",
        "title: Add a feature\ntype: feat\nbump: minor\nauthor: Ada\n",
    );

    let output = run(dir.path(), &["bundle", "--format", "json", "--dry-run"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let value = parse_json(&output);
    assert_eq!(value["entries"][0]["type"], "feat");
    assert!(
        !stdout(&output).contains("[dry-run]"),
        "dry-run lines must not follow the payload:\n{}",
        stdout(&output)
    );
}

/// #99 T15: `list` truncates a title on a character boundary instead of panicking.
#[test]
fn list_text_truncates_a_multibyte_title_without_panicking() {
    let dir = TempDir::new().unwrap();
    let title = "Align list columns for long titles so t— this wraps";
    write_entry(
        dir.path(),
        "20260101000001-wide.yml",
        &format!("title: \"{title}\"\ntype: feat\nbump: minor\nauthor: Ada\n"),
    );

    let output = run(dir.path(), &["list"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    // The 40th character is the em dash, so a character cut ends in `so t—...`.
    // `so t...` would be a byte-boundary cut that drops that character.
    assert!(
        stdout(&output).contains("so t—..."),
        "title must be truncated by characters, got:\n{}",
        stdout(&output)
    );
}

const FEAT_ENTRY: &str = "title: Add a feature\ntype: feat\nbump: minor\n";

/// `status --format json` in a project whose only version file is `name` holding `contents`.
fn status_json_with_version_file(name: &str, contents: &str) -> Value {
    let dir = TempDir::new().unwrap();
    write_config(dir.path(), &format!("version_files:\n  - {name}\n"));
    fs::write(dir.path().join(name), contents).unwrap();
    write_entry(dir.path(), "20260101000001-feat.yml", FEAT_ENTRY);

    let output = run(dir.path(), &["status", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    parse_json(&output)
}

/// #136 T136-9: status JSON reports the prerelease as current and its graduation as next.
#[test]
fn status_json_reports_a_prerelease_current_and_its_graduation() {
    let value = status_json_with_version_file(
        "package.json",
        "{\"name\":\"x\",\"version\":\"1.0.0-rc.1\"}\n",
    );
    assert_eq!(value["current_version"], "1.0.0-rc.1");
    assert_eq!(value["next_version"], "1.0.0");
    assert_eq!(value["bump"], "minor");
}

/// #136 T136-11: a minor bump past a patch-level prerelease moves to the next minor.
#[test]
fn status_json_minor_bump_past_a_patch_prerelease_is_the_next_minor() {
    let value = status_json_with_version_file(
        "package.json",
        "{\"name\":\"x\",\"version\":\"1.2.3-rc.1\"}\n",
    );
    assert_eq!(value["current_version"], "1.2.3-rc.1");
    assert_eq!(value["next_version"], "1.3.0");
    assert_eq!(value["bump"], "minor");
}

/// #136 T136-14: an MSBuild `<Version>` prerelease is read and graduated.
#[test]
fn status_json_reads_a_prerelease_msbuild_version() {
    let value = status_json_with_version_file(
        "App.csproj",
        "<Project Sdk=\"Microsoft.NET.Sdk\"><PropertyGroup><Version>1.0.0-rc.1</Version></PropertyGroup></Project>\n",
    );
    assert_eq!(value["current_version"], "1.0.0-rc.1");
    assert_eq!(value["next_version"], "1.0.0");
}
