//! `logcraft check`: entry validation, the entry requirement, exit codes, JSON. Issue #100.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::Value;
use tempfile::TempDir;

const CONFIG: &str = "\
entry_required:
  paths: [\"src/**\", \"Cargo.toml\"]
type_definitions:
  security:
    heading: Security
";

const VALID_ENTRY: &str = "title: Do the thing\ntype: fix\nbump: patch\n";

struct Sandbox {
    root: TempDir,
    path: String,
}

impl Sandbox {
    fn bare() -> Self {
        let root = TempDir::new().unwrap();
        fs::create_dir_all(root.path().join("home")).unwrap();
        fs::create_dir_all(root.path().join("repo")).unwrap();
        fs::write(root.path().join("global.gitconfig"), "").unwrap();
        Self {
            root,
            path: std::env::var("PATH").expect("PATH"),
        }
    }

    /// A repo on `main` with a config, `src/`, `.github/`, and a README, checked out on `feature`.
    fn project() -> Self {
        let sandbox = Self::bare();
        sandbox.init_repo(&sandbox.repo());
        sandbox.write(".changelogs/config.yml", CONFIG);
        sandbox.write("src/lib.rs", "// lib\n");
        sandbox.write(".github/ci.yml", "name: ci\n");
        sandbox.write("README.md", "# readme\n");
        sandbox.commit("Initial commit");
        sandbox.git(&["switch", "-c", "feature"]);
        sandbox
    }

    fn init_repo(&self, dir: &Path) {
        fs::create_dir_all(dir).unwrap();
        self.git_in(dir, &["init", "-b", "main"]);
        for (key, value) in [
            ("user.email", "t@example.com"),
            ("user.name", "Test"),
            ("commit.gpgsign", "false"),
            ("core.hooksPath", "/dev/null"),
        ] {
            self.git_in(dir, &["config", key, value]);
        }
    }

    fn repo(&self) -> PathBuf {
        self.root.path().join("repo")
    }

    /// Child processes see only this sandbox: no inherited git identity or config.
    fn command(&self, program: &str, dir: &Path) -> Command {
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
            .current_dir(dir);
        cmd
    }

    fn git_in(&self, dir: &Path, args: &[&str]) {
        let output = self
            .command("git", dir)
            .args(args)
            .output()
            .expect("spawn git");
        assert!(
            output.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn git(&self, args: &[&str]) {
        self.git_in(&self.repo(), args);
    }

    fn write(&self, relative: &str, content: &str) {
        self.write_in(&self.repo(), relative, content);
    }

    fn write_in(&self, dir: &Path, relative: &str, content: &str) {
        let path = dir.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn commit(&self, message: &str) {
        self.commit_in(&self.repo(), message);
    }

    fn commit_in(&self, dir: &Path, message: &str) {
        self.git_in(dir, &["add", "-A"]);
        self.git_in(dir, &["commit", "-m", message]);
    }

    /// Stdin is always null: `check` runs without a terminal.
    fn logcraft_in(&self, dir: &Path, args: &[&str]) -> Output {
        self.command(env!("CARGO_BIN_EXE_logcraft"), dir)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .expect("spawn logcraft")
    }

    fn logcraft(&self, args: &[&str]) -> Output {
        self.logcraft_in(&self.repo(), args)
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is utf-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is utf-8")
}

fn json(output: &Output) -> Value {
    serde_json::from_str(&stdout(output))
        .unwrap_or_else(|err| panic!("stdout is not one JSON value ({err}): {}", stdout(output)))
}

fn codes(report: &Value) -> Vec<String> {
    report["entries"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|entry| entry["problems"].as_array().unwrap())
        .map(|problem| problem["code"].as_str().unwrap().to_string())
        .collect()
}

/// T8: no `--base` never runs git and passes when every entry is valid.
#[test]
fn valid_entries_without_base_pass() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/20260101000000-a.yml", VALID_ENTRY);

    let output = sandbox.logcraft(&["check", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let report = json(&output);
    assert_eq!(report["ok"], true);
    assert_eq!(report["entries"], serde_json::json!([]));
    assert!(report["entry_required"].is_null());
    assert!(report["remedy"].is_null());
    assert_eq!(stderr(&output), "");
}

/// T8: no `.changelogs/` at all is a pass.
#[test]
fn no_changelogs_dir_checks_zero_entries() {
    let sandbox = Sandbox::bare();

    let output = sandbox.logcraft(&["check"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("OK: 0 entries checked"),
        "{}",
        stdout(&output)
    );
}

/// #140: the summary line agrees with its count, passing or failing. Zero is the test above.
#[test]
fn text_summary_agrees_with_its_count() {
    let sandbox = Sandbox::bare();
    let summary = || {
        let text = stdout(&sandbox.logcraft(&["check"]));
        text.lines().last().unwrap_or_default().to_string()
    };

    sandbox.write(".changelogs/20260101000000-a.yml", VALID_ENTRY);
    assert_eq!(summary(), "OK: 1 entry checked");
    sandbox.write(".changelogs/20260101000001-b.yml", VALID_ENTRY);
    assert_eq!(summary(), "OK: 2 entries checked");

    sandbox.write(".changelogs/20260101000000-a.yml", "title: [unclosed\n");
    assert_eq!(summary(), "FAILED: 1 problem");
    sandbox.write(".changelogs/20260101000001-b.yml", "title: [unclosed\n");
    assert_eq!(summary(), "FAILED: 2 problems");
}

/// T28: no stdin, no terminal, and it still runs to completion.
#[test]
fn check_never_reads_stdin() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/20260101000000-a.yml", VALID_ENTRY);

    let output = sandbox.logcraft(&["check"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(stdout(&output).contains("OK"), "{}", stdout(&output));
}

/// T1: an unparseable entry fails instead of being skipped with a warning.
#[test]
fn unparseable_entry_fails() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/20260101000000-a.yml", "title: [unclosed\n");

    let output = sandbox.logcraft(&["check", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1));
    let report = json(&output);
    assert_eq!(report["ok"], false);
    assert_eq!(
        report["entries"][0]["file"],
        ".changelogs/20260101000000-a.yml"
    );
    assert_eq!(report["entries"][0]["problems"][0]["code"], "unparseable");
    assert_eq!(stderr(&output), "Error: check failed: 1 problem\n");
}

/// T1: a missing required key is unparseable too.
#[test]
fn entry_missing_a_required_key_is_unparseable() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/20260101000000-a.yml", "title: x\ntype: fix\n");

    let output = sandbox.logcraft(&["check", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(codes(&json(&output)), vec!["unparseable"]);
}

/// T4: an unknown type fails and the message lists the built-in and defined types.
#[test]
fn unknown_type_fails_and_lists_known_types() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/config.yml", CONFIG);
    sandbox.write(
        ".changelogs/20260101000000-a.yml",
        "title: x\ntype: feet\nbump: patch\n",
    );

    let output = sandbox.logcraft(&["check", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1));
    let report = json(&output);
    let problem = &report["entries"][0]["problems"][0];
    assert_eq!(problem["code"], "unknown_type");
    let message = problem["message"].as_str().unwrap();
    assert!(message.contains("feet"), "{message}");
    assert!(message.contains("feat"), "{message}");
    assert!(message.contains("security"), "{message}");
}

/// A bump below the type default and an empty title are reported together, one entry each.
#[test]
fn every_problem_of_every_entry_is_reported() {
    let sandbox = Sandbox::bare();
    sandbox.write(
        ".changelogs/20260101000000-a.yml",
        "title: ''\ntype: breaking\nbump: patch\n",
    );
    sandbox.write(".changelogs/20260101000001-b.yml", VALID_ENTRY);

    let output = sandbox.logcraft(&["check", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1));
    let report = json(&output);
    assert_eq!(report["entries"].as_array().unwrap().len(), 1);
    assert_eq!(codes(&report), vec!["empty_title", "bump_below_default"]);
    assert_eq!(stderr(&output), "Error: check failed: 2 problems\n");
}

/// A misnamed `config.yaml` means logcraft ignores the whole config, so it fails `check`.
#[test]
fn misnamed_config_yaml_is_flagged() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/config.yaml", "require_author: true\n");

    let output = sandbox.logcraft(&["check", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(codes(&json(&output)), vec!["misnamed_config"]);
}

/// A valid `.yaml` entry passes `check` like a `.yml` one.
#[test]
fn valid_yaml_entry_passes() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/20260101000000-a.yaml", VALID_ENTRY);

    let output = sandbox.logcraft(&["check", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(json(&output)["ok"], true);
}

#[test]
fn require_author_flags_an_entry_without_one() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/config.yml", "require_author: true\n");
    sandbox.write(".changelogs/20260101000000-a.yml", VALID_ENTRY);

    let output = sandbox.logcraft(&["check", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(codes(&json(&output)), vec!["missing_author"]);
}

/// T9: a `src/` change with no entry fails, names the paths, and prints the remedy.
#[test]
fn src_change_without_entry_fails_naming_paths_and_remedy() {
    let sandbox = Sandbox::project();
    sandbox.write("src/lib.rs", "// changed\n");
    sandbox.commit("Change lib");

    let output = sandbox.logcraft(&["check", "--base", "main", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let report = json(&output);
    assert_eq!(report["ok"], false);
    assert_eq!(report["entry_required"]["base"], "main");
    assert_eq!(report["entry_required"]["status"], "missing");
    assert_eq!(
        report["entry_required"]["matched_paths"],
        serde_json::json!(["src/lib.rs"])
    );
    assert!(report["entry_required"]["skipped_by"].is_null());
    assert!(report["remedy"]
        .as_str()
        .unwrap()
        .starts_with("logcraft gen"));
    assert_eq!(stderr(&output), "Error: check failed: 1 problem\n");
}

/// T9: the text report names the paths, the `gen` command, and the trailer opt-out.
#[test]
fn text_report_names_paths_remedy_and_opt_out() {
    let sandbox = Sandbox::project();
    sandbox.write("src/lib.rs", "// changed\n");
    sandbox.commit("Change lib");

    let output = sandbox.logcraft(&["check", "--base", "main"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(text.contains("src/lib.rs"), "{text}");
    assert!(text.contains("logcraft gen --title"), "{text}");
    assert!(text.contains("Changelog: skip"), "{text}");
}

/// #121: the text report ends with its own `FAILED:` line, so stderr does not repeat the
/// summary. With `--format json` stderr keeps it (`unparseable_entry_fails`).
#[test]
fn text_failure_prints_its_summary_once() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/20260101000000-a.yml", "title: [unclosed\n");

    let output = sandbox.logcraft(&["check"]);

    assert_eq!(output.status.code(), Some(1));
    let (out, err) = (stdout(&output), stderr(&output));
    assert!(out.ends_with("FAILED: 1 problem\n"), "{out}");
    assert_eq!(err, "", "stdout already ends with the summary: {out}");
    assert_eq!(
        format!("{out}{err}").matches("1 problem").count(),
        1,
        "stdout: {out}\nstderr: {err}"
    );
}

/// T10
#[test]
fn src_change_with_an_added_entry_passes() {
    let sandbox = Sandbox::project();
    sandbox.write("src/lib.rs", "// changed\n");
    sandbox.write(".changelogs/20260101000000-a.yml", VALID_ENTRY);
    sandbox.commit("Change lib");

    let output = sandbox.logcraft(&["check", "--base", "main", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let report = json(&output);
    assert_eq!(report["ok"], true);
    assert_eq!(report["entry_required"]["status"], "satisfied");
    assert!(report["remedy"].is_null());
}

/// T11: editing an entry that already existed on the base does not satisfy the rule.
#[test]
fn modified_existing_entry_does_not_satisfy() {
    let sandbox = Sandbox::bare();
    sandbox.init_repo(&sandbox.repo());
    sandbox.write(".changelogs/config.yml", CONFIG);
    sandbox.write(".changelogs/20260101000000-old.yml", VALID_ENTRY);
    sandbox.write("src/lib.rs", "// lib\n");
    sandbox.commit("Initial commit");
    sandbox.git(&["switch", "-c", "feature"]);
    sandbox.write(
        ".changelogs/20260101000000-old.yml",
        "title: Reworded\ntype: fix\nbump: patch\n",
    );
    sandbox.write("src/lib.rs", "// changed\n");
    sandbox.commit("Change lib");

    let output = sandbox.logcraft(&["check", "--base", "main", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(json(&output)["entry_required"]["status"], "missing");
}

/// T12: a `Changelog: skip` trailer on any commit in the range skips the requirement.
#[test]
fn skip_trailer_skips_the_requirement() {
    let sandbox = Sandbox::project();
    sandbox.write("src/lib.rs", "// changed\n");
    sandbox.commit("Bump a dependency\n\nChangelog: skip");
    sandbox.write("src/lib.rs", "// changed again\n");
    sandbox.commit("Another change");

    let output = sandbox.logcraft(&["check", "--base", "main", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let report = json(&output);
    assert_eq!(report["entry_required"]["status"], "skipped");
    assert_eq!(report["entry_required"]["skipped_by"], "trailer");
    assert!(report["remedy"].is_null());
}

/// T12: git matches the trailer key case-insensitively.
#[test]
fn skip_trailer_key_and_value_are_case_insensitive() {
    let sandbox = Sandbox::project();
    sandbox.write("src/lib.rs", "// changed\n");
    sandbox.commit("Bump a dependency\n\nchangelog: SKIP");

    let output = sandbox.logcraft(&["check", "--base", "main", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(json(&output)["entry_required"]["skipped_by"], "trailer");
}

/// T13: `Changelog: skip` in the middle of the body is prose, not a trailer.
#[test]
fn skip_text_mid_body_is_not_a_trailer() {
    let sandbox = Sandbox::project();
    sandbox.write("src/lib.rs", "// changed\n");
    sandbox.commit("Change lib\n\nChangelog: skip\n\nThe line above is not in the trailer block.");

    let output = sandbox.logcraft(&["check", "--base", "main", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(json(&output)["entry_required"]["status"], "missing");
}

/// T14: `--allow-missing` skips the requirement but an invalid entry still fails.
#[test]
fn allow_missing_still_validates_entries() {
    let sandbox = Sandbox::bare();
    sandbox.init_repo(&sandbox.repo());
    sandbox.write(".changelogs/config.yml", CONFIG);
    sandbox.write(
        ".changelogs/20260101000000-bad.yml",
        "title: x\ntype: feet\nbump: patch\n",
    );
    sandbox.write("src/lib.rs", "// lib\n");
    sandbox.commit("Initial commit");
    sandbox.git(&["switch", "-c", "feature"]);
    sandbox.write("src/lib.rs", "// changed\n");
    sandbox.commit("Change lib");

    let output = sandbox.logcraft(&[
        "check",
        "--base",
        "main",
        "--allow-missing",
        "--format",
        "json",
    ]);

    assert_eq!(output.status.code(), Some(1));
    let report = json(&output);
    assert_eq!(report["ok"], false);
    assert_eq!(report["entry_required"]["status"], "skipped");
    assert_eq!(report["entry_required"]["skipped_by"], "allow_missing");
    assert_eq!(codes(&report), vec!["unknown_type"]);
}

#[test]
fn allow_missing_passes_when_entries_are_valid() {
    let sandbox = Sandbox::project();
    sandbox.write("src/lib.rs", "// changed\n");
    sandbox.commit("Change lib");

    let output = sandbox.logcraft(&["check", "--base", "main", "--allow-missing"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

/// T15: a change outside `entry_required.paths` needs no entry.
#[test]
fn github_only_change_passes() {
    let sandbox = Sandbox::project();
    sandbox.write(".github/ci.yml", "name: changed\n");
    sandbox.commit("Tweak CI");

    let output = sandbox.logcraft(&["check", "--base", "main", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(json(&output)["entry_required"]["status"], "not_required");
}

/// Empty range: nothing changed since the base.
#[test]
fn empty_range_is_not_required() {
    let sandbox = Sandbox::project();

    let output = sandbox.logcraft(&["check", "--base", "main", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(json(&output)["entry_required"]["status"], "not_required");
}

/// No config at all: the rule is never required, but git still runs.
#[test]
fn without_entry_required_config_nothing_is_required() {
    let sandbox = Sandbox::bare();
    sandbox.init_repo(&sandbox.repo());
    sandbox.write("src/lib.rs", "// lib\n");
    sandbox.commit("Initial commit");
    sandbox.git(&["switch", "-c", "feature"]);
    sandbox.write("src/lib.rs", "// changed\n");
    sandbox.commit("Change lib");

    let output = sandbox.logcraft(&["check", "--base", "main", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(json(&output)["entry_required"]["status"], "not_required");
}

/// Only `.changelogs/config.yml` changed, even with `**`: the entry dir never matches.
#[test]
fn config_change_alone_never_requires_an_entry() {
    let sandbox = Sandbox::project();
    sandbox.write(
        ".changelogs/config.yml",
        "entry_required:\n  paths: [\"**\"]\n",
    );
    sandbox.commit("Require everything");

    let output = sandbox.logcraft(&["check", "--base", "main", "--format", "json"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(json(&output)["entry_required"]["status"], "not_required");
}

/// T18: an invalid, absolute, or `..` pattern exits 2, names the pattern, prints nothing on stdout.
#[test]
fn bad_patterns_exit_2_and_name_the_pattern() {
    for pattern in ["src/[", "/abs/**", "../up/**"] {
        let sandbox = Sandbox::project();
        sandbox.write(
            ".changelogs/config.yml",
            &format!("entry_required:\n  paths: [\"{pattern}\"]\n"),
        );
        sandbox.commit("Bad pattern");

        let output = sandbox.logcraft(&["check", "--base", "main", "--format", "json"]);

        assert_eq!(output.status.code(), Some(2), "{pattern}");
        assert_eq!(stdout(&output), "", "{pattern}");
        assert!(
            stderr(&output).contains(pattern),
            "{pattern}: {}",
            stderr(&output)
        );
    }
}

/// An invalid config exits 2 with nothing on stdout.
#[test]
fn invalid_config_exits_2() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/config.yml", "version_files: [unclosed\n");

    let output = sandbox.logcraft(&["check", "--format", "json"]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).starts_with("Error: cannot check: "),
        "{}",
        stderr(&output)
    );
}

/// T19: an unknown base is exit 2, never a pass.
#[test]
fn unknown_base_exits_2_naming_the_ref() {
    let sandbox = Sandbox::project();

    let output = sandbox.logcraft(&["check", "--base", "does-not-exist", "--format", "json"]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("unknown base ref does-not-exist"),
        "{}",
        stderr(&output)
    );
}

/// T20: a shallow clone with no merge base exits 2 and says how to fetch history.
#[test]
fn shallow_clone_without_merge_base_exits_2() {
    let sandbox = Sandbox::bare();
    let source = sandbox.root.path().join("source");
    let clone = sandbox.root.path().join("clone");
    sandbox.init_repo(&source);
    sandbox.write_in(&source, "src/lib.rs", "// one\n");
    sandbox.commit_in(&source, "One");
    sandbox.git_in(&source, &["switch", "-c", "other"]);
    sandbox.write_in(&source, "src/lib.rs", "// other\n");
    sandbox.commit_in(&source, "Other");
    sandbox.git_in(&source, &["switch", "main"]);
    sandbox.write_in(&source, "src/lib.rs", "// two\n");
    sandbox.commit_in(&source, "Two");
    let url = format!("file://{}", source.display());
    sandbox.git_in(
        sandbox.root.path(),
        &["clone", "--depth", "1", "--branch", "main", &url, "clone"],
    );
    sandbox.git_in(
        &clone,
        &[
            "fetch",
            "--depth",
            "1",
            "origin",
            "other:refs/remotes/origin/other",
        ],
    );

    let output = sandbox.logcraft_in(&clone, &["check", "--base", "origin/other"]);

    assert_eq!(output.status.code(), Some(2), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("fetch-depth: 0"),
        "{}",
        stderr(&output)
    );
}

/// T21: outside a git repository `--base` cannot be computed.
#[test]
fn not_a_git_repo_with_base_exits_2() {
    let sandbox = Sandbox::bare();

    let output = sandbox.logcraft(&["check", "--base", "main"]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).starts_with("Error: cannot check: "),
        "{}",
        stderr(&output)
    );
}

/// T22: `--allow-missing` without `--base` is a usage error.
#[test]
fn allow_missing_without_base_exits_2() {
    let sandbox = Sandbox::bare();

    let output = sandbox.logcraft(&["check", "--allow-missing"]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).contains("--base"), "{}", stderr(&output));
}

/// T23: from a subdirectory only its changes count, with paths relative to it.
#[test]
fn subdirectory_sees_only_its_own_relative_changes() {
    let sandbox = Sandbox::project();
    sandbox.write("pkg/.changelogs/config.yml", CONFIG);
    sandbox.write("pkg/src/a.rs", "// a\n");
    sandbox.commit("Add pkg");
    sandbox.git(&["switch", "-c", "pkg-work"]);
    sandbox.write("pkg/src/a.rs", "// a changed\n");
    sandbox.write("src/lib.rs", "// outside changed\n");
    sandbox.commit("Change both");

    let pkg = sandbox.repo().join("pkg");
    let output = sandbox.logcraft_in(&pkg, &["check", "--base", "feature", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        json(&output)["entry_required"]["matched_paths"],
        serde_json::json!(["src/a.rs"])
    );
}

/// T24: a rename counts as a delete plus an add, so the source side still matches.
#[test]
fn rename_out_of_a_required_path_is_matched() {
    let sandbox = Sandbox::project();
    sandbox.git(&["mv", "src/lib.rs", "vendor_lib.rs"]);
    sandbox.commit("Move lib out of src");

    let output = sandbox.logcraft(&["check", "--base", "main", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        json(&output)["entry_required"]["matched_paths"],
        serde_json::json!(["src/lib.rs"])
    );
}

/// T24: a deleted required file is matched.
#[test]
fn deleted_required_file_is_matched() {
    let sandbox = Sandbox::project();
    sandbox.git(&["rm", "-q", "src/lib.rs"]);
    sandbox.commit("Remove lib");

    let output = sandbox.logcraft(&["check", "--base", "main", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        json(&output)["entry_required"]["matched_paths"],
        serde_json::json!(["src/lib.rs"])
    );
}

/// Paths with spaces and non-ASCII characters survive `-z` parsing.
#[test]
fn unusual_paths_are_reported_verbatim() {
    let sandbox = Sandbox::project();
    sandbox.write("src/my file é.rs", "// x\n");
    sandbox.commit("Add odd file");

    let output = sandbox.logcraft(&["check", "--base", "main", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        json(&output)["entry_required"]["matched_paths"],
        serde_json::json!(["src/my file é.rs"])
    );
}

/// T27: stdout is exactly one JSON value on pass and on fail; `Error:` goes to stderr on fail only.
#[test]
fn json_is_one_value_on_stdout_for_pass_and_fail() {
    let sandbox = Sandbox::project();
    sandbox.write(".github/ci.yml", "name: changed\n");
    sandbox.commit("Tweak CI");

    let pass = sandbox.logcraft(&["check", "--base", "main", "--format", "json"]);
    assert_eq!(pass.status.code(), Some(0));
    assert_eq!(json(&pass)["ok"], true);
    assert_eq!(stderr(&pass), "");

    sandbox.write("src/lib.rs", "// changed\n");
    sandbox.commit("Change lib");

    let fail = sandbox.logcraft(&["check", "--base", "main", "--format", "json"]);
    assert_eq!(fail.status.code(), Some(1));
    assert_eq!(json(&fail)["ok"], false);
    assert!(stderr(&fail).starts_with("Error: "), "{}", stderr(&fail));
}

/// #137 T137-14: an invalid carried entry fails `check` and is named by its path.
#[test]
fn invalid_carried_entry_fails_naming_its_path() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/20260101000000-a.yml", VALID_ENTRY);
    sandbox.write(".changelogs/prerelease/bad.yml", "title: [unclosed\n");

    let output = sandbox.logcraft(&["check", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let report = json(&output);
    assert_eq!(report["ok"], false);
    assert_eq!(
        report["entries"][0]["file"],
        ".changelogs/prerelease/bad.yml"
    );
    assert_eq!(codes(&report), vec!["unparseable"]);

    let output = sandbox.logcraft(&["check"]);

    assert_eq!(output.status.code(), Some(1));
    assert!(
        stdout(&output).contains(".changelogs/prerelease/bad.yml: "),
        "{}",
        stdout(&output)
    );
}

/// #137 T137-14: moving an entry into `.changelogs/prerelease/` is neither a new entry nor
/// a missing one, and the moved entry is still validated.
#[test]
fn moving_an_entry_into_prerelease_is_not_a_missing_entry() {
    let sandbox = Sandbox::project();
    sandbox.write(".changelogs/20260101000000-a.yml", VALID_ENTRY);
    sandbox.commit("Add an entry");
    let output = sandbox
        .command("git", &sandbox.repo())
        .args(["rev-parse", "HEAD"])
        .output()
        .expect("spawn git");
    let base = String::from_utf8(output.stdout).unwrap().trim().to_string();
    fs::create_dir_all(sandbox.repo().join(".changelogs/prerelease")).unwrap();
    sandbox.git(&[
        "mv",
        ".changelogs/20260101000000-a.yml",
        ".changelogs/prerelease/20260101000000-a.yml",
    ]);
    sandbox.commit("Ship a release candidate");

    let output = sandbox.logcraft(&["check", "--base", &base]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(!text.contains("need a changelog entry"), "{text}");
    assert!(text.contains("OK: 1 entry checked"), "{text}");
}

/// #137 R4: a symlinked `.changelogs/prerelease` is a problem `check` names, with the
/// message `bundle` refuses it with, so CI catches it before a release is attempted.
#[cfg(unix)]
#[test]
fn symlinked_prerelease_directory_is_a_problem_naming_the_path() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/20260101000000-a.yml", VALID_ENTRY);
    sandbox.write("carried/20260101000001-b.yml", VALID_ENTRY);
    std::os::unix::fs::symlink("../carried", sandbox.repo().join(".changelogs/prerelease"))
        .unwrap();
    let rule = "must be a real directory, not a symbolic link or a file; replace it with a \
                directory, then run this again";

    let output = sandbox.logcraft(&["check", "--format", "json"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let report = json(&output);
    assert_eq!(report["ok"], false);
    let entries = report["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1, "{report}");
    assert_eq!(entries[0]["file"], ".changelogs/prerelease");
    let message = entries[0]["problems"][0]["message"].as_str().unwrap();
    assert!(message.contains(rule), "{message}");

    let output = sandbox.logcraft(&["check"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(
        text.lines()
            .any(|line| line.starts_with(".changelogs/prerelease: ") && line.contains(rule)),
        "{text}"
    );
}
