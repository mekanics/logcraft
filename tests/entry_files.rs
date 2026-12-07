//! Which files in `.changelogs/` are entries, and how commands treat bad ones. Issue #109.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

const CONFIG: &str = "current_version: \"1.0.0\"\n";
const VALID_ENTRY: &str = "title: Do the thing\ntype: fix\nbump: patch\n";
const UNPARSEABLE_ENTRY: &str = "title: [unclosed\n";
const VALID_PATH: &str = ".changelogs/20260101000000-a.yml";
const BROKEN_PATH: &str = ".changelogs/20260101000001-b.yml";
const FIX_HINT_ONE: &str =
    "Fix or delete it, then run this again. `logcraft check` lists every problem.";
const FIX_HINT_MANY: &str =
    "Fix or delete them, then run this again. `logcraft check` lists every problem.";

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

    /// Stdout of a git command in the repo, which must succeed.
    fn git_stdout(&self, args: &[&str]) -> String {
        let output = self
            .command("git", &self.repo())
            .args(args)
            .output()
            .expect("spawn git");
        assert!(
            output.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).expect("git stdout is utf-8")
    }

    fn write(&self, relative: &str, content: &str) {
        let path = self.repo().join(relative);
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

    /// Stdin is always null: commands run without a terminal.
    fn logcraft(&self, args: &[&str]) -> Output {
        self.command(env!("CARGO_BIN_EXE_logcraft"), &self.repo())
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .expect("spawn logcraft")
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is utf-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is utf-8")
}

/// T6: a `.yaml` entry is rendered and deleted by `bundle` exactly like a `.yml` one.
#[test]
fn bundle_renders_and_deletes_yaml_entries_like_yml() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/config.yml", CONFIG);
    let yml = ".changelogs/20260101000000-a.yml";
    let yaml = ".changelogs/20260101000001-b.yaml";
    sandbox.write(yml, "title: Written as yml\ntype: fix\nbump: patch\n");
    sandbox.write(yaml, "title: Written as yaml\ntype: feat\nbump: minor\n");

    let output = sandbox.logcraft(&["bundle"]);

    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout: {}\nstderr: {}",
        stdout(&output),
        stderr(&output)
    );
    let changelog = fs::read_to_string(sandbox.repo().join("CHANGELOG.md")).unwrap();
    assert!(changelog.contains("Written as yml"), "{changelog}");
    assert!(changelog.contains("Written as yaml"), "{changelog}");
    assert!(!sandbox.repo().join(yml).exists(), "{yml} must be deleted");
    assert!(
        !sandbox.repo().join(yaml).exists(),
        "{yaml} must be deleted"
    );
}

/// One valid and one unparseable entry under a config with `current_version: "1.0.0"`.
fn with_one_valid_and_one_broken_entry(config: &str) -> Sandbox {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/config.yml", config);
    sandbox.write(VALID_PATH, VALID_ENTRY);
    sandbox.write(BROKEN_PATH, UNPARSEABLE_ENTRY);
    sandbox
}

fn assert_fails_naming(output: &Output, path: &str, context: &str) {
    assert_eq!(
        output.status.code(),
        Some(1),
        "{context}: stdout: {}\nstderr: {}",
        stdout(output),
        stderr(output)
    );
    assert_eq!(stdout(output), "", "{context}: stdout must be empty");
    assert!(
        stderr(output).contains(path),
        "{context}: stderr must name {path}: {}",
        stderr(output)
    );
}

/// T3: `bundle` with an unreadable entry writes nothing, deletes nothing, and commits nothing.
#[test]
fn bundle_with_an_unreadable_entry_writes_nothing() {
    let sandbox = with_one_valid_and_one_broken_entry(&format!("{CONFIG}commit: true\n"));
    sandbox.init_repo(&sandbox.repo());
    sandbox.commit("Add entries");
    let commits_before = sandbox.git_stdout(&["rev-list", "--count", "HEAD"]);

    let output = sandbox.logcraft(&["bundle"]);

    assert_fails_naming(&output, BROKEN_PATH, "bundle");
    assert!(!sandbox.repo().join("CHANGELOG.md").exists());
    assert!(sandbox.repo().join(VALID_PATH).exists());
    assert!(sandbox.repo().join(BROKEN_PATH).exists());
    assert_eq!(
        sandbox.git_stdout(&["rev-list", "--count", "HEAD"]),
        commits_before
    );
    assert_eq!(sandbox.git_stdout(&["status", "--porcelain"]), "");
}

/// T4: the JSON and dry-run paths of `bundle` fail before printing anything.
#[test]
fn bundle_json_and_dry_run_with_an_unreadable_entry_print_nothing() {
    let sandbox = with_one_valid_and_one_broken_entry(CONFIG);
    for args in [
        &["bundle", "--format", "json"][..],
        &["bundle", "--dry-run"],
    ] {
        let output = sandbox.logcraft(args);
        assert_fails_naming(&output, BROKEN_PATH, &format!("{args:?}"));
    }
    assert!(!sandbox.repo().join("CHANGELOG.md").exists());
}

/// T5: `version`, `status`, and `list` fail on an unreadable entry, in text and JSON.
#[test]
fn read_commands_fail_on_an_unreadable_entry() {
    let sandbox = with_one_valid_and_one_broken_entry(CONFIG);
    for command in ["version", "status", "list"] {
        for format in [&[][..], &["--format", "json"]] {
            let args: Vec<&str> = std::iter::once(command)
                .chain(format.iter().copied())
                .collect();
            let output = sandbox.logcraft(&args);
            assert_fails_naming(&output, BROKEN_PATH, &format!("{args:?}"));
        }
    }
}

/// T5: `status` reports an unreadable entry before a version-file error, in text and JSON.
#[test]
fn status_reports_unreadable_entries_before_a_broken_version_file() {
    // `Cargo.toml` does not exist in the sandbox, so opening the version files fails.
    let sandbox =
        with_one_valid_and_one_broken_entry(&format!("{CONFIG}version_files:\n  - Cargo.toml\n"));
    for format in [&[][..], &["--format", "json"]] {
        let args: Vec<&str> = std::iter::once("status")
            .chain(format.iter().copied())
            .collect();
        let output = sandbox.logcraft(&args);
        assert_fails_naming(&output, BROKEN_PATH, &format!("{args:?}"));
        let stderr = stderr(&output);
        assert!(stderr.contains("cannot be read"), "{args:?}: {stderr}");
        assert!(
            !stderr.contains("Invalid version file"),
            "{args:?}: {stderr}"
        );
    }
}

/// T7: a misnamed `.changelogs/config.yaml` stops `bundle` and says how to fix it.
#[test]
fn bundle_fails_on_a_misnamed_config_yaml() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/config.yml", CONFIG);
    sandbox.write(".changelogs/config.yaml", CONFIG);
    sandbox.write(VALID_PATH, VALID_ENTRY);

    let output = sandbox.logcraft(&["bundle"]);

    assert_fails_naming(&output, ".changelogs/config.yaml", "bundle");
    assert!(
        stderr(&output).contains("rename it to config.yml"),
        "{}",
        stderr(&output)
    );
    assert!(!sandbox.repo().join("CHANGELOG.md").exists());
}

/// T8: when every file is unreadable, the error is about those files, not about no entries.
#[test]
fn only_unreadable_files_is_not_no_entries() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/config.yml", CONFIG);
    sandbox.write(BROKEN_PATH, UNPARSEABLE_ENTRY);

    let output = sandbox.logcraft(&["bundle"]);

    assert_fails_naming(&output, BROKEN_PATH, "bundle");
    let stderr = stderr(&output);
    assert!(stderr.contains("cannot be read"), "{stderr}");
    assert!(!stderr.contains("No unreleased entries found"), "{stderr}");
}

/// T9: the error names the count, each file with its reason, and the remedy, with matching grammar.
#[test]
fn unreadable_entries_error_text() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/config.yml", CONFIG);
    let path = ".changelogs/20260101000000-a.yml";
    sandbox.write(path, UNPARSEABLE_ENTRY);

    let one = stderr(&sandbox.logcraft(&["list"]));
    let prefix = format!("Error: 1 entry file cannot be read:\n  {path}: not a valid entry: ");
    let suffix = format!("\n{FIX_HINT_ONE}\n");
    let serde_message = one
        .strip_prefix(&prefix)
        .and_then(|rest| rest.strip_suffix(&suffix))
        .unwrap_or_else(|| panic!("unexpected stderr:\n{one}"));
    assert!(
        !serde_message.is_empty() && !serde_message.contains('\n'),
        "serde message must be one non-empty line: {serde_message:?}"
    );

    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/config.yml", CONFIG);
    sandbox.write(".changelogs/20260101000000-a.yaml", UNPARSEABLE_ENTRY);
    sandbox.write(".changelogs/config.yaml", CONFIG);

    let two = stderr(&sandbox.logcraft(&["list"]));
    let lines: Vec<&str> = two.lines().collect();
    assert_eq!(lines.len(), 4, "{two}");
    assert_eq!(lines[0], "Error: 2 entry files cannot be read:");
    assert!(
        lines[1].starts_with("  .changelogs/20260101000000-a.yaml: not a valid entry: "),
        "{two}"
    );
    assert_eq!(
        lines[2],
        "  .changelogs/config.yaml: logcraft reads .changelogs/config.yml, so this file is ignored; rename it to config.yml"
    );
    assert_eq!(lines[3], FIX_HINT_MANY);
}
