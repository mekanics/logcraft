use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::path::{Component, Path};

use crate::error::ChangelogError;

/// Layout directory for `config.yml` and pending entry files.
pub const CHANGELOGS_DIR: &str = ".changelogs";

/// Heading, default bump, and section order for one entry type. Every key is optional:
/// set only what should differ from the built-in defaults.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
pub struct TypeDef {
    /// Section heading for this type in the changelog, such as "Bug Fixes" for `fix`.
    pub heading: Option<String>,
    /// Default bump for the type: pre-selected in the `gen` picker, and used when `--bump` is omitted.
    pub bump: Option<crate::entry::BumpLevel>,
    /// Position of this type's section in the changelog; lower comes first. Unset uses the
    /// built-in order for built-in types and 99 for custom types.
    pub order: Option<i32>,
}

/// Which changes need a pending entry. Absent or empty `paths` means never required.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
pub struct EntryRequired {
    /// CWD-relative globs: `*` stays within one directory, `**` crosses directories.
    #[serde(default)]
    pub paths: Vec<String>,
}

/// `.changelogs/config.yml`: project settings for logcraft.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(title = "logcraft config", deny_unknown_fields))]
pub struct Config {
    /// Author `gen` writes when `--author` is omitted. Takes precedence over
    /// `GIT_AUTHOR_NAME` and `git config user.name`.
    #[serde(default)]
    pub default_author: Option<String>,
    /// Version `bundle` releases from when no file in `version_files` holds one.
    #[serde(default)]
    pub current_version: Option<String>,
    /// CWD-relative manifests, such as `Cargo.toml` or `package.json`, that hold the
    /// version. `bundle` reads the current version from them and writes the next one.
    #[serde(default)]
    pub version_files: Vec<String>,
    /// When true, `bundle` commits the files it changed in one git commit.
    #[serde(default)]
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub commit: bool,
    /// When true, `gen` requires an author: it prompts until one is given, and
    /// without a terminal it exits 2 naming `--author`. Default false; omit the key.
    #[serde(default)]
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub require_author: bool,
    /// The changelog file, CWD-relative. Unset means `CHANGELOG.md`.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changelog_path: Option<String>,
    /// Paths whose change needs a pending entry, enforced by `check --base`.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_required: Option<EntryRequired>,
    /// Heading, default bump, and order per entry type, keyed by type ID such as `feat`,
    /// `fix`, or a custom `security`. A key that is not a built-in type defines a custom type.
    /// When set, the `gen` picker offers these types in the order they are listed. The
    /// built-in types (`breaking`, `feat`, `fix`, `chore`, `docs`) stay valid either way.
    #[serde(default)]
    pub type_definitions: IndexMap<String, TypeDef>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            default_author: None,
            current_version: None,
            version_files: vec![],
            commit: false,
            require_author: false,
            changelog_path: None,
            entry_required: None,
            type_definitions: IndexMap::new(),
        }
    }
}

impl Config {
    pub fn default_changelog_path() -> &'static str {
        "CHANGELOG.md"
    }

    /// Resolved changelog file path (CWD-relative).
    ///
    /// Unset uses `CHANGELOG.md`. Rejects empty/whitespace, absolute paths, and
    /// any `..` component.
    pub fn changelog_path(&self) -> Result<&str, ChangelogError> {
        let raw = self
            .changelog_path
            .as_deref()
            .unwrap_or(Self::default_changelog_path());
        cwd_relative(raw).map_err(ChangelogError::InvalidChangelogPath)
    }

    /// Returns the list of type IDs for the gen prompt.
    /// If type_definitions is non-empty, uses its keys (insertion order preserved).
    /// Otherwise falls back to built-in defaults.
    pub fn prompt_types(&self) -> Vec<String> {
        if !self.type_definitions.is_empty() {
            self.type_definitions.keys().cloned().collect()
        } else {
            vec![
                "feat".into(),
                "fix".into(),
                "breaking".into(),
                "chore".into(),
                "docs".into(),
            ]
        }
    }
}

/// CWD-relative path confinement shared by changelog_path and version_files.
pub(crate) fn cwd_relative(raw: &str) -> Result<&str, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("must not be empty".into());
    }
    let path = Path::new(trimmed);
    if path.is_absolute() {
        return Err(format!("{trimmed} is not a CWD-relative path"));
    }
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(format!("{trimmed} must not contain '..'"));
    }
    Ok(trimmed)
}

pub fn load_config() -> Result<Config, ChangelogError> {
    load_config_from(&Path::new(CHANGELOGS_DIR).join("config.yml"))
}

pub fn load_config_from(path: &Path) -> Result<Config, ChangelogError> {
    if !path.exists() {
        return Ok(Config::default());
    }
    let content = std::fs::read_to_string(path)?;
    let config: Config = serde_yaml::from_str(&content)?;
    Ok(config)
}

pub fn save_config(config: &Config) -> Result<(), ChangelogError> {
    let dir = Path::new(CHANGELOGS_DIR);
    if !dir.exists() {
        std::fs::create_dir_all(dir)?;
    }
    let content = crate::schema::header_line(crate::schema::CONFIG_SCHEMA_URL)
        + &serde_yaml::to_string(config)?;
    std::fs::write(dir.join("config.yml"), content)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;
    use tempfile::TempDir;

    fn with_dir<F: FnOnce(&std::path::Path)>(f: F) {
        let dir = TempDir::new().unwrap();
        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(dir.path()).unwrap();
        f(dir.path());
        std::env::set_current_dir(prev).unwrap();
    }

    #[test]
    fn test_load_config_from_changelogs_dir() {
        let dir = TempDir::new().unwrap();
        let changelogs_dir = dir.path().join(".changelogs");
        std::fs::create_dir_all(&changelogs_dir).unwrap();
        let config_path = changelogs_dir.join("config.yml");
        let yaml = r#"
default_author: alex
current_version: "2.0.0"
version_files:
  - Cargo.toml
type_definitions:
  feat:
    heading: "Features"
    bump: minor
    order: 1
"#;
        std::fs::write(&config_path, yaml).unwrap();
        let config = load_config_from(&config_path).unwrap();
        assert_eq!(config.default_author, Some("alex".into()));
        assert_eq!(config.current_version, Some("2.0.0".into()));
        assert_eq!(
            config.type_definitions["feat"].heading.as_deref(),
            Some("Features")
        );
    }

    #[test]
    fn test_load_config_no_file_returns_defaults() {
        let dir = TempDir::new().unwrap();
        let config_path = dir.path().join("config.yml");
        let config = load_config_from(&config_path).unwrap();
        assert!(config.default_author.is_none());
        assert!(config.current_version.is_none());
        assert!(config.version_files.is_empty());
        assert!(config.type_definitions.is_empty());
        assert!(!config.commit);
    }

    #[test]
    fn test_load_valid_config() {
        let dir = TempDir::new().unwrap();
        let config_path = dir.path().join("config.yml");
        let yaml = r#"
default_author: alex
current_version: "1.0.0"
version_files:
  - Cargo.toml
  - package.json
type_definitions:
  feat:
    heading: "Features"
    bump: minor
    order: 1
  fix:
    heading: "Bug Fixes"
    bump: patch
    order: 2
"#;
        std::fs::write(&config_path, yaml).unwrap();
        let config = load_config_from(&config_path).unwrap();
        assert_eq!(config.default_author, Some("alex".into()));
        assert_eq!(config.current_version, Some("1.0.0".into()));
        assert_eq!(config.version_files, vec!["Cargo.toml", "package.json"]);
        assert_eq!(
            config.type_definitions["fix"].heading.as_deref(),
            Some("Bug Fixes")
        );
    }

    #[test]
    fn test_load_missing_config_returns_defaults() {
        let dir = TempDir::new().unwrap();
        let config_path = dir.path().join("config.yml");
        let config = load_config_from(&config_path).unwrap();
        assert!(config.default_author.is_none());
        assert!(config.current_version.is_none());
        assert!(config.version_files.is_empty());
        assert!(config.type_definitions.is_empty());
    }

    #[test]
    #[serial]
    fn test_save_config_writes_to_changelogs_dir() {
        with_dir(|dir| {
            let config = Config::default();
            save_config(&config).unwrap();
            assert!(dir.join(".changelogs").exists());
            assert!(dir.join(".changelogs/config.yml").exists());
        });
    }

    #[test]
    fn test_prompt_types_falls_back_to_builtin_when_empty() {
        let config = Config::default();
        let types = config.prompt_types();
        assert!(types.contains(&"feat".to_string()));
        assert!(types.contains(&"fix".to_string()));
    }

    #[test]
    fn test_prompt_types_uses_type_definitions_keys() {
        let mut config = Config::default();
        config
            .type_definitions
            .insert("security".into(), TypeDef::default());
        config
            .type_definitions
            .insert("perf".into(), TypeDef::default());
        let types = config.prompt_types();
        assert_eq!(types, vec!["security", "perf"]);
    }

    #[test]
    fn test_config_default_changelog_path() {
        let config = Config::default();
        assert!(
            config.changelog_path.is_none(),
            "unset changelog_path must stay unset so the default applies"
        );
        assert_eq!(config.changelog_path().unwrap(), "CHANGELOG.md");
    }

    #[test]
    fn test_load_config_missing_changelog_path_defaults() {
        let dir = TempDir::new().unwrap();
        let config_path = dir.path().join("config.yml");
        std::fs::write(&config_path, "version_files: []\n").unwrap();
        let config = load_config_from(&config_path).unwrap();
        assert!(config.changelog_path.is_none());
        assert_eq!(config.changelog_path().unwrap(), "CHANGELOG.md");
    }

    #[test]
    fn test_load_config_null_changelog_path_defaults() {
        let dir = TempDir::new().unwrap();
        let config_path = dir.path().join("config.yml");
        std::fs::write(&config_path, "changelog_path:\n").unwrap();
        let config = load_config_from(&config_path).unwrap();
        assert!(config.changelog_path.is_none());
        assert_eq!(config.changelog_path().unwrap(), "CHANGELOG.md");
    }

    #[test]
    fn test_load_config_nested_changelog_path() {
        let dir = TempDir::new().unwrap();
        let config_path = dir.path().join("config.yml");
        std::fs::write(&config_path, "changelog_path: docs/history.md\n").unwrap();
        let config = load_config_from(&config_path).unwrap();
        assert_eq!(config.changelog_path.as_deref(), Some("docs/history.md"));
        assert_eq!(config.changelog_path().unwrap(), "docs/history.md");
    }

    #[test]
    fn test_changelog_path_trims_whitespace() {
        let config = Config {
            changelog_path: Some("  docs/history.md  ".into()),
            ..Config::default()
        };
        assert_eq!(config.changelog_path().unwrap(), "docs/history.md");
    }

    #[test]
    fn test_changelog_path_rejects_empty() {
        let config = Config {
            changelog_path: Some("   ".into()),
            ..Config::default()
        };
        let err = config.changelog_path().unwrap_err();
        assert!(
            err.to_string().contains("changelog_path"),
            "error should name the field, got: {err}"
        );
    }

    #[test]
    fn test_changelog_path_rejects_absolute() {
        let config = Config {
            changelog_path: Some("/tmp/history.md".into()),
            ..Config::default()
        };
        let err = config.changelog_path().unwrap_err();
        assert!(
            err.to_string().contains("changelog_path"),
            "error should name the field, got: {err}"
        );
    }

    #[test]
    fn test_changelog_path_rejects_parent_dir() {
        let config = Config {
            changelog_path: Some("foo/../CHANGELOG.md".into()),
            ..Config::default()
        };
        let err = config.changelog_path().unwrap_err();
        assert!(
            err.to_string().contains("changelog_path"),
            "error should name the field, got: {err}"
        );
    }

    #[test]
    fn test_this_repo_config_loads_without_commit() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".changelogs/config.yml");
        let config = load_config_from(&path).unwrap();
        assert_eq!(config.version_files, vec!["Cargo.toml", "Cargo.lock"]);
        assert!(!config.commit, "this repo must not set commit: true yet");
    }

    /// T26: a config without `entry_required` loads, and `init` output does not grow the key.
    #[test]
    fn test_config_without_entry_required_loads() {
        let dir = TempDir::new().unwrap();
        let config_path = dir.path().join("config.yml");
        std::fs::write(&config_path, "version_files: []\n").unwrap();
        let config = load_config_from(&config_path).unwrap();
        assert!(config.entry_required.is_none());
        let yaml = serde_yaml::to_string(&config).unwrap();
        assert!(!yaml.contains("entry_required"), "got: {yaml}");
    }

    /// T26: an empty `entry_required` map loads with no paths.
    #[test]
    fn test_empty_entry_required_loads_with_no_paths() {
        let dir = TempDir::new().unwrap();
        let config_path = dir.path().join("config.yml");
        std::fs::write(&config_path, "entry_required: {}\n").unwrap();
        let config = load_config_from(&config_path).unwrap();
        assert!(config.entry_required.unwrap().paths.is_empty());
    }

    /// T26: this repo's own config requires an entry for `src/` and `Cargo.toml` changes.
    #[test]
    fn test_this_repo_config_requires_entries_for_src_and_cargo_toml() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".changelogs/config.yml");
        let config = load_config_from(&path).unwrap();
        assert_eq!(
            config.entry_required.unwrap().paths,
            vec!["src/**", "Cargo.toml"]
        );
    }
}
