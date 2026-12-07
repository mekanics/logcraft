//! Which files in `.changelogs/` are entries, and how commands treat bad ones. Issue #109.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

const CONFIG: &str = "current_version: \"1.0.0\"\n";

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

    fn write(&self, relative: &str, content: &str) {
        let path = self.repo().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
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
