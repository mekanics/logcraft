mod cargo_toml;
mod package_json;
mod pyproject;
mod toml_field;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::config::cwd_relative;
use crate::error::ChangelogError;

#[derive(Debug)]
struct Snapshot {
    path: PathBuf,
    source: String,
    version: String,
    format: Format,
}

/// The manifests logcraft knows how to read and write, keyed by filename.
#[derive(Clone, Copy, Debug)]
enum Format {
    CargoToml,
    PackageJson,
    PyProject,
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
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or_else(|| invalid(rel, "unknown filename"))?;
            let format =
                Format::from_filename(name).ok_or_else(|| invalid(rel, "unknown filename"))?;
            let source = match std::fs::read_to_string(path) {
                Ok(s) => s,
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                    return Err(invalid(rel, "file not found"));
                }
                Err(err) => return Err(err.into()),
            };
            let version = format
                .extract(&source)
                .map_err(|reason| invalid(rel, &reason))?;
            files.push(Snapshot {
                path: path.to_path_buf(),
                source,
                version,
                format,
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

    pub fn paths(&self) -> &[PathBuf] {
        &self.paths
    }

    /// Write `next` into every listed file. No-op on an empty set.
    pub fn write(&self, next: &str) -> Result<(), ChangelogError> {
        if self.files.is_empty() {
            return Ok(());
        }

        let mut images = Vec::with_capacity(self.files.len());
        for file in &self.files {
            let contents = file
                .format
                .splice(&file.source, next)
                .map_err(|reason| invalid(file.path.to_string_lossy().as_ref(), &reason))?;
            images.push((&file.path, contents));
        }
        for (path, contents) in images {
            std::fs::write(path, contents)?;
        }
        Ok(())
    }
}

fn invalid(path: &str, reason: &str) -> ChangelogError {
    let display = if path.is_empty() { "<empty>" } else { path };
    ChangelogError::InvalidVersionFile(format!("{display}: {reason}"))
}

impl Format {
    fn from_filename(name: &str) -> Option<Self> {
        match name {
            "Cargo.toml" => Some(Self::CargoToml),
            "package.json" => Some(Self::PackageJson),
            "pyproject.toml" => Some(Self::PyProject),
            _ => None,
        }
    }

    fn extract(self, source: &str) -> Result<String, String> {
        match self {
            Self::CargoToml => cargo_toml::extract(source),
            Self::PackageJson => package_json::extract(source),
            Self::PyProject => pyproject::extract(source),
        }
    }

    fn splice(self, source: &str, next: &str) -> Result<String, String> {
        match self {
            Self::CargoToml => cargo_toml::splice(source, next),
            Self::PackageJson => package_json::splice(source, next),
            Self::PyProject => pyproject::splice(source, next),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;
    use tempfile::TempDir;

    const CARGO: &str = "[package]\nname = \"foo\"\nversion = \"1.0.0\"\n";

    fn with_dir<F: FnOnce(&std::path::Path)>(f: F) {
        let dir = TempDir::new().unwrap();
        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(dir.path()).unwrap();
        f(dir.path());
        std::env::set_current_dir(prev).unwrap();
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
    fn open_duplicate_path_is_invalid() {
        let err = VersionFiles::open(&["Cargo.toml".into(), "Cargo.toml".into()]).unwrap_err();
        assert!(
            err.to_string().contains("listed more than once"),
            "got: {err}"
        );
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
}
