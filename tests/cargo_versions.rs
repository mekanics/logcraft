//! A root `Cargo.toml` releases one version. Issue #70.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

const CONFIG: &str = "version_files:\n  - Cargo.toml\n";

const VALID_ENTRY: &str = "title: Do the thing\ntype: fix\nbump: patch\n";

/// A root whose crate and workspace declare different literal versions.
const DISAGREEING_ROOT: &str = "\
[workspace]
members = [\"member\"]

[workspace.package]
version = \"2.0.0\"

[package]
name = \"root\"
version = \"1.0.0\"
";

struct Sandbox {
    root: TempDir,
    path: String,
}

impl Sandbox {
    fn bare() -> Self {
        let root = TempDir::new().unwrap();
        fs::create_dir_all(root.path().join("home")).unwrap();
        fs::create_dir_all(root.path().join("repo")).unwrap();
        Self {
            root,
            path: std::env::var("PATH").expect("PATH"),
        }
    }

    fn repo(&self) -> PathBuf {
        self.root.path().join("repo")
    }

    fn write(&self, relative: &str, content: &str) {
        let path = self.repo().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.repo().join(relative)).unwrap()
    }

    /// Stdin is always null, and the child sees only this sandbox.
    fn logcraft(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_logcraft"))
            .env_clear()
            .env("PATH", &self.path)
            .env("HOME", self.root.path().join("home"))
            .current_dir(self.repo())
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

/// L14: `version`, in text and JSON, fails on a root whose two versions disagree.
#[test]
fn version_fails_when_package_and_workspace_versions_disagree() {
    let sandbox = Sandbox::bare();
    sandbox.write(".changelogs/config.yml", CONFIG);
    sandbox.write(".changelogs/20260101000000-a.yml", VALID_ENTRY);
    sandbox.write("Cargo.toml", DISAGREEING_ROOT);

    for args in [&["version"][..], &["version", "--format", "json"][..]] {
        let output = sandbox.logcraft(args);

        assert_eq!(
            output.status.code(),
            Some(1),
            "{args:?}: {}",
            stderr(&output)
        );
        assert_eq!(stdout(&output), "", "{args:?}");
        let err = stderr(&output);
        assert!(err.contains("package.version is 1.0.0"), "{args:?}: {err}");
        assert!(
            err.contains("workspace.package.version is 2.0.0"),
            "{args:?}: {err}"
        );
    }
    assert_eq!(sandbox.read("Cargo.toml"), DISAGREEING_ROOT);
}
