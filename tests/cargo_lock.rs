//! `bundle` keeps a listed `Cargo.lock` in step with the release. Issue #70.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

const CONFIG: &str = "version_files:\n  - Cargo.toml\n  - Cargo.lock\n";

const FEAT_ENTRY: &str = "title: Add the thing\ntype: feat\nbump: minor\n";

const ENTRY_PATH: &str = ".changelogs/20260101000000-a.yml";

struct Sandbox {
    root: TempDir,
    path: String,
}

impl Sandbox {
    fn new() -> Self {
        let root = TempDir::new().unwrap();
        fs::create_dir_all(root.path().join("home")).unwrap();
        fs::create_dir_all(root.path().join("repo")).unwrap();
        let sandbox = Self {
            root,
            path: std::env::var("PATH").expect("PATH"),
        };
        sandbox.write(".changelogs/config.yml", CONFIG);
        sandbox.write(ENTRY_PATH, FEAT_ENTRY);
        sandbox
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

    fn exists(&self, relative: &str) -> bool {
        self.repo().join(relative).exists()
    }

    /// Stdin is always null, and the child sees only this sandbox.
    fn command(&self, program: &Path) -> Command {
        let mut cmd = Command::new(program);
        cmd.env_clear()
            .env("PATH", &self.path)
            .env("HOME", self.root.path().join("home"))
            .current_dir(self.repo())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        cmd
    }

    fn logcraft(&self, args: &[&str]) -> Output {
        self.command(Path::new(env!("CARGO_BIN_EXE_logcraft")))
            .args(args)
            .output()
            .expect("spawn logcraft")
    }

    /// The cargo running this test. Its own `rustc` is passed through because
    /// the cleared environment can break a `rustc` proxy found on `PATH`.
    fn cargo(&self, args: &[&str]) -> Output {
        let cargo = PathBuf::from(std::env::var("CARGO").expect("CARGO is set by cargo test"));
        let mut cmd = self.command(&cargo);
        let rustc = cargo.with_file_name("rustc");
        if rustc.exists() {
            cmd.env("RUSTC", rustc);
        }
        cmd.args(args).output().expect("spawn cargo")
    }

    fn generate_lockfile(&self) {
        let output = self.cargo(&["generate-lockfile", "--offline"]);
        assert!(output.status.success(), "{}", stderr(&output));
    }

    /// The lock still matches every manifest: what `cargo build --locked` needs.
    fn assert_locked(&self) {
        let output = self.cargo(&[
            "metadata",
            "--locked",
            "--offline",
            "--format-version",
            "1",
        ]);
        assert!(
            output.status.success(),
            "the lock is stale: {}",
            stderr(&output)
        );
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is utf-8")
}

/// The `version` of the sourceless `[[package]]` entry named `name`.
fn locked_version(lock: &str, name: &str) -> String {
    let header = format!("name = \"{name}\"\nversion = \"");
    let start = lock
        .find(&header)
        .unwrap_or_else(|| panic!("no entry for {name}: {lock}"))
        + header.len();
    let end = start + lock[start..].find('"').unwrap();
    lock[start..end].to_string()
}

/// L11: a single crate's lock moves with its manifest.
#[test]
fn bundle_bumps_a_single_crates_lock_entry() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "Cargo.toml",
        "[package]\nname = \"solo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    sandbox.write("src/lib.rs", "");
    sandbox.generate_lockfile();

    let output = sandbox.logcraft(&["bundle"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(sandbox.read("Cargo.toml").contains("version = \"0.2.0\""));
    assert_eq!(locked_version(&sandbox.read("Cargo.lock"), "solo"), "0.2.0");
    sandbox.assert_locked();
}

/// L12: a workspace's inheritors move with the root; a member with its own version does not.
#[test]
fn bundle_bumps_only_the_inheriting_members_lock_entries() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/*\"]\nresolver = \"2\"\n\n[workspace.package]\nversion = \"1.0.0\"\nedition = \"2021\"\n",
    );
    for name in ["alpha", "beta"] {
        sandbox.write(
            &format!("crates/{name}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion.workspace = true\nedition.workspace = true\n"),
        );
        sandbox.write(&format!("crates/{name}/src/lib.rs"), "");
    }
    let pinned = "[package]\nname = \"pinned\"\nversion = \"3.0.0\"\nedition = \"2021\"\n";
    sandbox.write("crates/pinned/Cargo.toml", pinned);
    sandbox.write("crates/pinned/src/lib.rs", "");
    sandbox.generate_lockfile();

    let output = sandbox.logcraft(&["bundle"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(sandbox.read("Cargo.toml").contains("version = \"1.1.0\""));
    assert_eq!(sandbox.read("crates/pinned/Cargo.toml"), pinned);
    let lock = sandbox.read("Cargo.lock");
    assert_eq!(locked_version(&lock, "alpha"), "1.1.0");
    assert_eq!(locked_version(&lock, "beta"), "1.1.0");
    assert_eq!(locked_version(&lock, "pinned"), "3.0.0");
    sandbox.assert_locked();
}

/// L13: a lock that cannot be read fails `bundle` before it writes anything.
#[test]
fn bundle_without_the_manifest_beside_the_lock_writes_nothing() {
    let sandbox = Sandbox::new();
    sandbox.write(".changelogs/config.yml", "version_files:\n  - Cargo.lock\n");
    let lock = "version = 4\n\n[[package]]\nname = \"solo\"\nversion = \"0.1.0\"\n";
    sandbox.write("Cargo.lock", lock);

    let output = sandbox.logcraft(&["bundle"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains(
            "Cargo.lock: Cargo.lock needs the Cargo.toml next to it, which was not found"
        ),
        "{}",
        stderr(&output)
    );
    assert!(!sandbox.exists("CHANGELOG.md"));
    assert!(sandbox.exists(ENTRY_PATH));
    assert_eq!(sandbox.read("Cargo.lock"), lock);
}
