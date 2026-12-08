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

    /// A one-commit git repo beside the project, holding the crate `name` at `version`,
    /// for a `git = "file://..."` dependency.
    fn git_crate(&self, name: &str, version: &str) -> PathBuf {
        let dir = self.root.path().join("git").join(name);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"{version}\"\nedition = \"2021\"\n"),
        )
        .unwrap();
        fs::write(dir.join("src/lib.rs"), "").unwrap();
        let identity = [
            "-c",
            "user.name=Test",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
        ];
        for args in [
            &["init", "-q", "-b", "main"][..],
            &["add", "-A"][..],
            &["commit", "-q", "-m", "Initial commit"][..],
        ] {
            let output = self
                .command(Path::new("git"))
                .current_dir(&dir)
                .args(identity)
                .args(args)
                .output()
                .expect("spawn git");
            assert!(output.status.success(), "git {args:?}: {}", stderr(&output));
        }
        dir
    }

    /// The lock still matches every manifest: what `cargo build --locked` needs.
    fn assert_locked(&self) {
        let output = self.cargo(&["metadata", "--locked", "--offline", "--format-version", "1"]);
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
    // alpha also depends on beta by path: beta is a listed member and a path
    // dependency, and must be bumped once.
    for (name, dependencies) in [
        ("alpha", "\n[dependencies]\nbeta = { path = \"../beta\" }\n"),
        ("beta", ""),
    ] {
        sandbox.write(
            &format!("crates/{name}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion.workspace = true\nedition.workspace = true\n{dependencies}"),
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

/// L15: Cargo makes a path dependency inside the workspace root a member even when
/// `workspace.members` does not list it, so its lock entry moves with the root.
#[test]
fn bundle_bumps_a_path_dependency_that_is_an_implicit_member() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "Cargo.toml",
        "[package]\nname = \"root\"\nversion.workspace = true\nedition = \"2021\"\n\n[workspace]\n\n[workspace.package]\nversion = \"0.1.0\"\n\n[dependencies]\nsub = { path = \"sub\" }\n",
    );
    sandbox.write(
        "sub/Cargo.toml",
        "[package]\nname = \"sub\"\nversion.workspace = true\nedition = \"2021\"\n",
    );
    sandbox.write("src/lib.rs", "");
    sandbox.write("sub/src/lib.rs", "");
    sandbox.generate_lockfile();

    let output = sandbox.logcraft(&["bundle"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(sandbox.read("Cargo.toml").contains("version = \"0.2.0\""));
    let lock = sandbox.read("Cargo.lock");
    assert_eq!(locked_version(&lock, "root"), "0.2.0");
    assert_eq!(locked_version(&lock, "sub"), "0.2.0");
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

/// The workspace manifests for members `a` and `b` that inherit 0.1.0, where `a`
/// depends on `b` by path, plus `extra` in `a`'s dependencies.
fn write_two_member_workspace(sandbox: &Sandbox, extra: &str) {
    sandbox.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"a\", \"b\"]\nresolver = \"2\"\n\n[workspace.package]\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    sandbox.write(
        "a/Cargo.toml",
        &format!("[package]\nname = \"a\"\nversion.workspace = true\nedition.workspace = true\n\n[dependencies]\nb = {{ path = \"../b\" }}\n{extra}"),
    );
    sandbox.write(
        "b/Cargo.toml",
        "[package]\nname = \"b\"\nversion.workspace = true\nedition.workspace = true\n",
    );
    sandbox.write("a/src/lib.rs", "");
    sandbox.write("b/src/lib.rs", "");
}

/// A v2 lock names every dependency as `"name version"`, so a member that depends on
/// another member must point at its new version.
#[test]
fn bundle_bumps_references_between_members_in_a_v2_lock() {
    let sandbox = Sandbox::new();
    write_two_member_workspace(&sandbox, "");
    sandbox.write(
        "Cargo.lock",
        "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\n\
         [[package]]\nname = \"a\"\nversion = \"0.1.0\"\ndependencies = [\n \"b 0.1.0\",\n]\n\n\
         [[package]]\nname = \"b\"\nversion = \"0.1.0\"\n",
    );
    sandbox.assert_locked();

    let output = sandbox.logcraft(&["bundle"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(sandbox.read("Cargo.lock").contains(" \"b 0.2.0\",\n"));
    sandbox.assert_locked();
}

/// Cargo writes `"b 0.1.0"` for the member when a git crate also named `b` is in the
/// graph. `--offline` refuses to check out even a `file://` repo, so the lock is
/// generated without it; nothing but the local repo is fetched.
#[test]
fn bundle_bumps_a_member_reference_that_cargo_disambiguates_by_version() {
    let sandbox = Sandbox::new();
    let git = sandbox.git_crate("b", "0.9.0");
    write_two_member_workspace(
        &sandbox,
        &format!(
            "b-git = {{ package = \"b\", git = \"file://{}\" }}\n",
            git.display()
        ),
    );
    let output = sandbox.cargo(&["generate-lockfile"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        sandbox.read("Cargo.lock").contains(" \"b 0.1.0\",\n"),
        "the fixture must make cargo name the member by version: {}",
        sandbox.read("Cargo.lock")
    );

    let output = sandbox.logcraft(&["bundle"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lock = sandbox.read("Cargo.lock");
    assert_eq!(locked_version(&lock, "a"), "0.2.0");
    assert_eq!(locked_version(&lock, "b"), "0.2.0");
    assert!(lock.contains(" \"b 0.9.0\",\n"), "{lock}");
    sandbox.assert_locked();
}

/// When the release takes a member to the version of a git crate with the same
/// name, `"b 0.2.0"` would name both, so the git crate's reference gains its source
/// as Cargo would write it.
#[test]
fn bundle_names_a_same_named_crate_by_source_when_a_member_takes_its_version() {
    let sandbox = Sandbox::new();
    let git = sandbox.git_crate("b", "0.2.0");
    write_two_member_workspace(
        &sandbox,
        &format!(
            "b-git = {{ package = \"b\", git = \"file://{}\" }}\n",
            git.display()
        ),
    );
    let output = sandbox.cargo(&["generate-lockfile"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        sandbox.read("Cargo.lock").contains(" \"b 0.2.0\",\n"),
        "the fixture must make cargo name the git crate without a source: {}",
        sandbox.read("Cargo.lock")
    );

    let output = sandbox.logcraft(&["bundle"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lock = sandbox.read("Cargo.lock");
    assert_eq!(locked_version(&lock, "b"), "0.2.0");
    assert!(
        lock.contains(&format!(" \"b 0.2.0 (git+file://{})\",\n", git.display())),
        "{lock}"
    );
    sandbox.assert_locked();
}

/// #136 T136-12: `status`, `version` and `bundle` agree on graduating a prerelease crate,
/// and the lock moves with the manifest.
#[test]
fn bundle_graduates_a_prerelease_crate_and_its_lock_entry() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "Cargo.toml",
        "[package]\nname = \"solo\"\nversion = \"1.0.0-rc.1\"\nedition = \"2021\"\n",
    );
    sandbox.write("src/lib.rs", "");
    sandbox.generate_lockfile();

    let status = sandbox.logcraft(&["status", "--format", "json"]);
    assert_eq!(status.status.code(), Some(0), "{}", stderr(&status));
    let value: serde_json::Value =
        serde_json::from_slice(&status.stdout).expect("status prints one JSON value");
    assert_eq!(value["current_version"], "1.0.0-rc.1");
    assert_eq!(value["next_version"], "1.0.0");

    let version = sandbox.logcraft(&["version"]);
    assert_eq!(version.status.code(), Some(0), "{}", stderr(&version));
    assert_eq!(String::from_utf8(version.stdout).unwrap().trim(), "1.0.0");

    let output = sandbox.logcraft(&["bundle"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(sandbox.read("Cargo.toml").contains("version = \"1.0.0\""));
    assert_eq!(locked_version(&sandbox.read("Cargo.lock"), "solo"), "1.0.0");
    sandbox.assert_locked();
}
