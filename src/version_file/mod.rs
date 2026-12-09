mod cargo_lock;
mod cargo_toml;
mod msbuild;
mod package_json;
mod pyproject;
mod toml_field;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::config::cwd_relative;
use crate::error::ChangelogError;
use crate::semver::Version;

#[derive(Debug)]
struct Snapshot {
    path: PathBuf,
    source: String,
    version: String,
    format: Format,
    /// Crates whose lock entries carry the version; empty unless `CargoLock`.
    owners: Vec<String>,
}

/// The manifests logcraft knows how to read and write, keyed by filename or extension.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    CargoToml,
    CargoLock,
    PackageJson,
    PyProject,
    MsBuild,
}

/// Whether this configured path names a format that can write a prerelease.
pub(crate) fn supports_prerelease_writes(path: &str) -> bool {
    cwd_relative(path)
        .ok()
        .and_then(|path| Format::from_path(Path::new(path)))
        .is_some_and(Format::spells_semver_prereleases)
}

/// Every listed file's new content, built in memory and not yet written.
#[derive(Debug)]
pub struct Rendered {
    images: Vec<(PathBuf, String)>,
}

impl Rendered {
    /// Write the images in listed order.
    pub fn apply(self) -> Result<(), ChangelogError> {
        for (path, contents) in self.images {
            std::fs::write(path, contents)?;
        }
        Ok(())
    }
}

/// Exact set of version files: fail-closed snapshot, surgical write.
#[derive(Debug)]
pub struct VersionFiles {
    files: Vec<Snapshot>,
    paths: Vec<PathBuf>,
}

impl VersionFiles {
    /// Admit the exact set. Empty list is a successful no-write handle.
    pub fn open(paths: &[String]) -> Result<Self, ChangelogError> {
        if paths.is_empty() {
            return Ok(Self {
                files: Vec::new(),
                paths: Vec::new(),
            });
        }

        let mut files = Vec::with_capacity(paths.len());
        let mut listed = Vec::with_capacity(paths.len());
        let mut seen = HashSet::new();

        for raw in paths {
            let rel = cwd_relative(raw).map_err(|msg| invalid(raw.trim(), &msg))?;
            if !seen.insert(rel.to_string()) {
                return Err(invalid(rel, "listed more than once"));
            }
            let path = Path::new(rel);
            let format =
                Format::from_path(path).ok_or_else(|| invalid(rel, "not a known version file"))?;
            let source = match std::fs::read_to_string(path) {
                Ok(s) => s,
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                    return Err(invalid(rel, "file not found"));
                }
                Err(err) => return Err(err.into()),
            };
            let owners = match format {
                Format::CargoLock => {
                    cargo_lock::owners(path.parent().unwrap_or_else(|| Path::new("")))
                        .map_err(|reason| invalid(rel, &reason))?
                }
                _ => Vec::new(),
            };
            let version = format
                .extract(&source, &owners)
                .map_err(|reason| invalid(rel, &reason))?;
            files.push(Snapshot {
                path: path.to_path_buf(),
                source,
                version,
                format,
                owners,
            });
            listed.push(path.to_path_buf());
        }

        Ok(Self {
            files,
            paths: listed,
        })
    }

    /// First listed file's version. `None` iff the set is empty.
    pub fn current(&self) -> Option<&str> {
        self.files.first().map(|f| f.version.as_str())
    }

    /// First file's version, parsed under this set's syntax. `Ok(None)` iff the set is empty.
    pub fn current_version(&self) -> Result<Option<Version>, ChangelogError> {
        self.current().map(|s| self.parse_version(s)).transpose()
    }

    pub fn paths(&self) -> &[PathBuf] {
        &self.paths
    }

    /// Parse under the syntax every listed format accepts.
    pub fn parse_version(&self, s: &str) -> Result<Version, ChangelogError> {
        Version::parse(s, self.allows_build_component())
    }

    /// False for an empty set: three-part only, matching today's behaviour.
    fn allows_build_component(&self) -> bool {
        !self.files.is_empty()
            && self
                .files
                .iter()
                .all(|f| f.format.permits_build_component())
    }

    /// Every image built in memory, no I/O. A prerelease with a pyproject or MSBuild file
    /// listed is refused, naming the first such file, before any image is built (#138 removes this).
    pub fn render(&self, next: &Version) -> Result<Rendered, ChangelogError> {
        if next.is_prerelease() {
            if let Some(file) = self
                .files
                .iter()
                .find(|f| !f.format.spells_semver_prereleases())
            {
                return Err(ChangelogError::PrereleaseFormat {
                    path: file.path.to_string_lossy().into_owned(),
                });
            }
        }

        let next = next.to_string();
        let mut images = Vec::with_capacity(self.files.len());
        for file in &self.files {
            let contents = file
                .format
                .splice(&file.source, &file.owners, &next)
                .map_err(|reason| invalid(file.path.to_string_lossy().as_ref(), &reason))?;
            images.push((file.path.clone(), contents));
        }
        Ok(Rendered { images })
    }

    /// Parse `next`, then write it into every listed file. An empty set writes nothing
    /// once `next` parses.
    #[cfg(test)]
    pub fn write(&self, next: &str) -> Result<(), ChangelogError> {
        self.render(&self.parse_version(next)?)?.apply()
    }
}

fn invalid(path: &str, reason: &str) -> ChangelogError {
    let display = if path.is_empty() { "<empty>" } else { path };
    ChangelogError::InvalidVersionFile(format!("{display}: {reason}"))
}

impl Format {
    fn from_path(path: &Path) -> Option<Self> {
        let name = path.file_name()?.to_str()?;
        match name {
            "Cargo.toml" => Some(Self::CargoToml),
            "Cargo.lock" => Some(Self::CargoLock),
            "package.json" => Some(Self::PackageJson),
            "pyproject.toml" => Some(Self::PyProject),
            "Directory.Build.props" => Some(Self::MsBuild),
            _ => match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
                "csproj" | "fsproj" | "vbproj" => Some(Self::MsBuild),
                _ => None,
            },
        }
    }

    /// `owners` is read only by `CargoLock`.
    fn extract(self, source: &str, owners: &[String]) -> Result<String, String> {
        match self {
            Self::CargoToml => cargo_toml::extract(source),
            Self::CargoLock => cargo_lock::extract(source, owners),
            Self::PackageJson => package_json::extract(source),
            Self::PyProject => pyproject::extract(source),
            Self::MsBuild => msbuild::extract(source),
        }
    }

    fn splice(self, source: &str, owners: &[String], next: &str) -> Result<String, String> {
        match self {
            Self::CargoToml => cargo_toml::splice(source, next),
            Self::CargoLock => cargo_lock::splice(source, owners, next),
            Self::PackageJson => package_json::splice(source, next),
            Self::PyProject => pyproject::splice(source, next),
            Self::MsBuild => msbuild::splice(source, next),
        }
    }

    fn permits_build_component(self) -> bool {
        matches!(self, Self::MsBuild)
    }

    /// False where the format spells prereleases differently from semver (#138).
    fn spells_semver_prereleases(self) -> bool {
        !matches!(self, Self::PyProject | Self::MsBuild)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;
    use tempfile::TempDir;

    const CARGO: &str = "[package]\nname = \"foo\"\nversion = \"1.0.0\"\n";

    /// Restores the previous CWD on drop, so a failing test does not strand the next one
    /// in a deleted directory.
    struct RestoreDir(std::path::PathBuf);

    impl Drop for RestoreDir {
        fn drop(&mut self) {
            let _ = std::env::set_current_dir(&self.0);
        }
    }

    fn with_dir<F: FnOnce(&std::path::Path)>(f: F) {
        let dir = TempDir::new().unwrap();
        let _restore = RestoreDir(std::env::current_dir().unwrap());
        std::env::set_current_dir(dir.path()).unwrap();
        f(dir.path());
    }

    #[test]
    fn open_empty_list_has_no_current_version() {
        let files = VersionFiles::open(&[]).unwrap();
        assert!(files.current().is_none());
        assert!(files.paths().is_empty());
        files.write("1.2.3").unwrap();
    }

    #[test]
    #[serial]
    fn open_cargo_toml_yields_its_version() {
        with_dir(|_| {
            std::fs::write(
                "Cargo.toml",
                "[package]\nname = \"foo\"\nversion = \"1.4.2\"\n",
            )
            .unwrap();
            let files = VersionFiles::open(&["Cargo.toml".into()]).unwrap();
            assert_eq!(files.current(), Some("1.4.2"));
        });
    }

    #[test]
    #[serial]
    fn open_package_json_yields_its_version() {
        with_dir(|_| {
            std::fs::write("package.json", r#"{"name":"foo","version":"2.0.0"}"#).unwrap();
            let files = VersionFiles::open(&["package.json".into()]).unwrap();
            assert_eq!(files.current(), Some("2.0.0"));
        });
    }

    /// #136: the empty set has no parsed version; a prerelease in the first file parses.
    #[test]
    #[serial]
    fn current_version_parses_the_first_files_prerelease() {
        assert!(VersionFiles::open(&[])
            .unwrap()
            .current_version()
            .unwrap()
            .is_none());
        with_dir(|_| {
            std::fs::write("package.json", r#"{"name":"foo","version":"1.0.0-rc.1"}"#).unwrap();
            let files = VersionFiles::open(&["package.json".into()]).unwrap();
            let current = files
                .current_version()
                .unwrap()
                .expect("one file is listed");
            assert_eq!(current.to_string(), "1.0.0-rc.1");
            assert!(current.is_prerelease());
        });
    }

    #[test]
    #[serial]
    fn open_pyproject_yields_its_version() {
        with_dir(|_| {
            std::fs::write(
                "pyproject.toml",
                "[project]\nname = \"foo\"\nversion = \"0.5.0\"\n",
            )
            .unwrap();
            let files = VersionFiles::open(&["pyproject.toml".into()]).unwrap();
            assert_eq!(files.current(), Some("0.5.0"));
        });
    }

    #[test]
    #[serial]
    fn open_duplicate_path_is_invalid() {
        with_dir(|_| {
            std::fs::write("Cargo.toml", CARGO).unwrap();
            let err = VersionFiles::open(&["Cargo.toml".into(), "Cargo.toml".into()]).unwrap_err();
            assert!(
                err.to_string().contains("listed more than once"),
                "got: {err}"
            );
        });
    }

    #[test]
    fn open_unknown_filename_is_invalid() {
        let err = VersionFiles::open(&["setup.py".into()]).unwrap_err();
        let message = err.to_string();
        assert!(
            message.contains("setup.py"),
            "error should name the file, got: {message}"
        );
        assert!(
            message.contains("version file"),
            "error should name the field, got: {message}"
        );
    }

    #[test]
    #[serial]
    fn open_missing_file_is_invalid() {
        with_dir(|_| {
            let err = VersionFiles::open(&["Cargo.toml".into()]).unwrap_err();
            let message = err.to_string();
            assert!(
                message.contains("Cargo.toml"),
                "error should name the file, got: {message}"
            );
        });
    }

    #[test]
    #[serial]
    fn open_unparseable_file_reports_the_reason() {
        with_dir(|_| {
            std::fs::write("Cargo.toml", "[package]\nname = \"foo\"\n").unwrap();
            let err = VersionFiles::open(&["Cargo.toml".into()]).unwrap_err();
            let message = err.to_string();
            assert!(
                message.contains("package.version"),
                "error should name the field it looked for, got: {message}"
            );
        });
    }

    #[test]
    fn open_absolute_path_is_invalid() {
        let err = VersionFiles::open(&["/tmp/Cargo.toml".into()]).unwrap_err();
        assert!(
            err.to_string().contains("version file"),
            "error should name the field, got: {err}"
        );
    }

    #[test]
    fn open_parent_dir_path_is_invalid() {
        let err = VersionFiles::open(&["foo/../Cargo.toml".into()]).unwrap_err();
        assert!(
            err.to_string().contains("version file"),
            "error should name the field, got: {err}"
        );
    }

    #[test]
    #[serial]
    fn open_two_files_current_is_the_first() {
        with_dir(|_| {
            std::fs::write("Cargo.toml", CARGO).unwrap();
            std::fs::write("package.json", r#"{"version":"0.9.0"}"#).unwrap();
            let files = VersionFiles::open(&["Cargo.toml".into(), "package.json".into()]).unwrap();
            assert_eq!(files.current(), Some("1.0.0"));
            assert_eq!(files.paths().len(), 2);
        });
    }

    #[test]
    #[serial]
    fn write_cargo_toml_replaces_only_the_version() {
        with_dir(|_| {
            let original = "[package]\nname = \"foo\"\nversion = \"1.0.0\"\nedition = \"2021\"\n";
            std::fs::write("Cargo.toml", original).unwrap();
            let files = VersionFiles::open(&["Cargo.toml".into()]).unwrap();
            files.write("1.1.0").unwrap();
            let after = std::fs::read_to_string("Cargo.toml").unwrap();
            assert!(after.contains("name = \"foo\""));
            assert!(after.contains("edition = \"2021\""));
            assert!(after.contains("version = \"1.1.0\""));
            assert!(!after.contains("version = \"1.0.0\""));
        });
    }

    #[test]
    #[serial]
    fn write_package_json_preserves_tabs_and_extra_keys() {
        with_dir(|_| {
            let original =
                "{\n\t\"name\": \"foo\",\n\t\"version\": \"1.0.0\",\n\t\"license\": \"MIT\"\n}\n";
            std::fs::write("package.json", original).unwrap();
            let files = VersionFiles::open(&["package.json".into()]).unwrap();
            files.write("2.0.0").unwrap();
            let after = std::fs::read_to_string("package.json").unwrap();
            assert!(after.contains('\t'), "tabs must survive, got: {after}");
            assert!(after.contains("\"name\": \"foo\""));
            assert!(after.contains("\"license\": \"MIT\""));
            assert!(after.contains("\"version\": \"2.0.0\""));
            assert!(!after.contains("\"version\": \"1.0.0\""));
        });
    }

    #[test]
    #[serial]
    fn write_stamps_every_listed_file() {
        with_dir(|_| {
            std::fs::write("Cargo.toml", CARGO).unwrap();
            std::fs::write("package.json", r#"{"version":"0.9.0"}"#).unwrap();
            std::fs::write("pyproject.toml", "[project]\nversion = \"0.8.0\"\n").unwrap();
            let files = VersionFiles::open(&[
                "Cargo.toml".into(),
                "package.json".into(),
                "pyproject.toml".into(),
            ])
            .unwrap();
            files.write("1.1.0").unwrap();
            for path in ["Cargo.toml", "package.json", "pyproject.toml"] {
                let after = std::fs::read_to_string(path).unwrap();
                assert!(after.contains("1.1.0"), "{path} was not stamped: {after}");
            }
        });
    }

    const LOCK: &str = "version = 4\n\n[[package]]\nname = \"foo\"\nversion = \"1.0.0\"\n";

    #[test]
    #[serial]
    fn open_cargo_lock_reads_the_owners_version_and_write_bumps_it() {
        with_dir(|_| {
            std::fs::write("Cargo.toml", CARGO).unwrap();
            std::fs::write("Cargo.lock", LOCK).unwrap();
            let files = VersionFiles::open(&["Cargo.toml".into(), "Cargo.lock".into()]).unwrap();
            assert_eq!(files.current(), Some("1.0.0"));
            files.write("1.1.0").unwrap();
            assert_eq!(
                std::fs::read_to_string("Cargo.lock").unwrap(),
                LOCK.replace("1.0.0", "1.1.0")
            );
            assert!(std::fs::read_to_string("Cargo.toml")
                .unwrap()
                .contains("version = \"1.1.0\""));
        });
    }

    #[test]
    #[serial]
    fn open_cargo_lock_in_a_subdirectory_reads_the_manifest_beside_it() {
        with_dir(|_| {
            std::fs::create_dir("app").unwrap();
            std::fs::write(
                "Cargo.toml",
                "[package]\nname = \"other\"\nversion = \"5.0.0\"\n",
            )
            .unwrap();
            std::fs::write("app/Cargo.toml", CARGO).unwrap();
            std::fs::write("app/Cargo.lock", LOCK).unwrap();
            let files = VersionFiles::open(&["app/Cargo.lock".into()]).unwrap();
            assert_eq!(files.current(), Some("1.0.0"));
        });
    }

    #[test]
    #[serial]
    fn open_cargo_lock_without_its_manifest_names_the_lock() {
        with_dir(|_| {
            std::fs::write("Cargo.lock", LOCK).unwrap();
            let err = VersionFiles::open(&["Cargo.lock".into()]).unwrap_err();
            assert_eq!(
                err.to_string(),
                ChangelogError::InvalidVersionFile(
                    "Cargo.lock: Cargo.lock needs the Cargo.toml next to it, which was not found"
                        .into()
                )
                .to_string()
            );
        });
    }

    #[test]
    fn only_the_exact_filename_cargo_lock_is_a_lock() {
        assert_eq!(
            Format::from_path(Path::new("sub/Cargo.lock")),
            Some(Format::CargoLock)
        );
        for path in ["cargo.lock", "Cargo.lock.bak", "other.lock"] {
            assert_eq!(Format::from_path(Path::new(path)), None, "{path}");
        }
    }

    fn write_csproj(path: &str, version: &str) {
        std::fs::write(
            path,
            format!(
                "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <Version>{version}</Version>\n  </PropertyGroup>\n</Project>\n"
            ),
        )
        .unwrap();
    }

    #[test]
    #[serial]
    fn open_admits_msbuild_filenames() {
        with_dir(|_| {
            write_csproj("App.csproj", "1.4.2");
            write_csproj("Lib.fsproj", "1.4.2");
            write_csproj("Lib.vbproj", "1.4.2");
            std::fs::write(
                "Directory.Build.props",
                "<Project>\n  <PropertyGroup>\n    <Version>1.4.2</Version>\n  </PropertyGroup>\n</Project>\n",
            )
            .unwrap();
            for path in [
                "App.csproj",
                "Lib.fsproj",
                "Lib.vbproj",
                "Directory.Build.props",
            ] {
                let files = VersionFiles::open(&[path.into()]).unwrap();
                assert_eq!(files.current(), Some("1.4.2"), "{path}");
            }
        });
    }

    #[test]
    #[serial]
    fn open_admits_uppercase_csproj_extension() {
        with_dir(|_| {
            write_csproj("App.CSPROJ", "2.0.0");
            let files = VersionFiles::open(&["App.CSPROJ".into()]).unwrap();
            assert_eq!(files.current(), Some("2.0.0"));
        });
    }

    #[test]
    fn open_rejects_unknown_msbuild_like_names() {
        for path in ["Foo.csprojj", "Directory.Build.targets"] {
            let err = VersionFiles::open(&[path.into()]).unwrap_err();
            let message = err.to_string();
            assert!(
                message.contains(path),
                "error should name the file, got: {message}"
            );
            assert!(
                message.contains("version file"),
                "error should name the field, got: {message}"
            );
        }
    }

    #[test]
    fn empty_set_forbids_four_part_versions() {
        let files = VersionFiles::open(&[]).unwrap();
        let err = files.parse_version("1.0.0.0").unwrap_err();
        assert!(
            err.to_string().contains("MSBuild"),
            "empty set must stay three-part, got: {err}"
        );
    }

    #[test]
    #[serial]
    fn msbuild_only_set_permits_four_part_versions() {
        with_dir(|_| {
            write_csproj("App.csproj", "1.0.0.0");
            let files = VersionFiles::open(&["App.csproj".into()]).unwrap();
            let parsed = files.parse_version("1.0.0.0").unwrap();
            assert_eq!(parsed.to_string(), "1.0.0.0");
        });
    }

    #[test]
    #[serial]
    fn mixed_msbuild_and_cargo_set_forbids_four_part_versions() {
        with_dir(|_| {
            write_csproj("App.csproj", "1.0.0.0");
            std::fs::write("Cargo.toml", CARGO).unwrap();
            let files = VersionFiles::open(&["App.csproj".into(), "Cargo.toml".into()]).unwrap();
            let err = files.parse_version("1.0.0.0").unwrap_err();
            assert!(
                err.to_string().contains("MSBuild"),
                "mixed set must refuse four-part, got: {err}"
            );
        });
    }

    #[test]
    #[serial]
    fn write_stamps_csproj_alongside_cargo_toml() {
        with_dir(|_| {
            std::fs::write("Cargo.toml", CARGO).unwrap();
            write_csproj("App.csproj", "1.0.0");
            let files = VersionFiles::open(&["Cargo.toml".into(), "App.csproj".into()]).unwrap();
            files.write("1.1.0").unwrap();
            let cargo = std::fs::read_to_string("Cargo.toml").unwrap();
            let csproj = std::fs::read_to_string("App.csproj").unwrap();
            assert!(cargo.contains("1.1.0"), "got: {cargo}");
            assert!(csproj.contains("<Version>1.1.0</Version>"), "got: {csproj}");
        });
    }

    const PACKAGE: &str = r#"{"name":"foo","version":"1.0.0"}"#;
    const PYPROJECT: &str = "[project]\nname = \"foo\"\nversion = \"1.0.0\"\n";
    const CSPROJ: &str = r#"<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><Version>1.0.0</Version></PropertyGroup></Project>"#;

    fn version(s: &str) -> Version {
        Version::parse(s, false).unwrap()
    }

    fn assert_prerelease_refused(listed: &str, contents: &str) {
        with_dir(|_| {
            std::fs::write("package.json", PACKAGE).unwrap();
            std::fs::write(listed, contents).unwrap();
            let files = VersionFiles::open(&["package.json".into(), listed.into()]).unwrap();
            let err = files.render(&version("1.1.0-rc.1")).unwrap_err();
            match &err {
                ChangelogError::PrereleaseFormat { path } => assert_eq!(path, listed),
                other => panic!("expected PrereleaseFormat, got: {other:?}"),
            }
            assert_eq!(
                err.to_string(),
                format!("{listed}: prerelease versions are not supported in this format yet")
            );
            assert_eq!(std::fs::read_to_string("package.json").unwrap(), PACKAGE);
            assert_eq!(std::fs::read_to_string(listed).unwrap(), contents);
        });
    }

    /// #137 T137-7: a prerelease bound for pyproject is refused before any file is written.
    #[test]
    #[serial]
    fn render_refuses_a_prerelease_for_pyproject_and_writes_nothing() {
        assert_prerelease_refused("pyproject.toml", PYPROJECT);
    }

    /// #137 T137-7: a prerelease bound for an MSBuild file is refused and names it.
    #[test]
    #[serial]
    fn render_refuses_a_prerelease_for_msbuild_and_writes_nothing() {
        assert_prerelease_refused("App.csproj", CSPROJ);
    }

    /// #137 T137-7: a prerelease renders for package.json, and apply writes it.
    #[test]
    #[serial]
    fn render_then_apply_writes_a_prerelease_into_package_json() {
        with_dir(|_| {
            std::fs::write("package.json", PACKAGE).unwrap();
            let files = VersionFiles::open(&["package.json".into()]).unwrap();
            let rendered = files.render(&version("1.1.0-rc.1")).unwrap();
            assert_eq!(std::fs::read_to_string("package.json").unwrap(), PACKAGE);
            rendered.apply().unwrap();
            let reopened = VersionFiles::open(&["package.json".into()]).unwrap();
            assert_eq!(reopened.current(), Some("1.1.0-rc.1"));
        });
    }

    /// #137 T137-7: a stable version still renders for pyproject.
    #[test]
    #[serial]
    fn render_accepts_a_stable_version_for_pyproject() {
        with_dir(|_| {
            std::fs::write("pyproject.toml", PYPROJECT).unwrap();
            let files = VersionFiles::open(&["pyproject.toml".into()]).unwrap();
            files.render(&version("1.1.0")).unwrap().apply().unwrap();
            let reopened = VersionFiles::open(&["pyproject.toml".into()]).unwrap();
            assert_eq!(reopened.current(), Some("1.1.0"));
        });
    }

    /// #137 T137-7: the empty set renders, and apply writes nothing.
    #[test]
    #[serial]
    fn render_on_an_empty_set_applies_nothing() {
        with_dir(|dir| {
            let files = VersionFiles::open(&[]).unwrap();
            files
                .render(&version("1.1.0-rc.1"))
                .unwrap()
                .apply()
                .unwrap();
            assert_eq!(std::fs::read_dir(dir).unwrap().count(), 0);
        });
    }
}
