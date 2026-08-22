use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::path::{Component, Path};

use crate::error::ChangelogError;

/// Per-type configuration for headings, bump defaults, sort order, and omit behaviour.
/// All fields are optional — only specify what you want to override from built-in defaults.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TypeDef {
    /// Human-readable section heading in CHANGELOG.md (e.g. "Bug Fixes" for "fix")
    pub heading: Option<String>,
    /// Default bump level pre-selected in `logcraft gen` prompt
    pub bump: Option<crate::entry::BumpLevel>,
    /// Sort order in CHANGELOG sections (lower = first). Default: built-in order or 99.
    pub order: Option<i32>,
    /// If true, exclude section from CHANGELOG output (still counts for bump resolution)
    pub omit: Option<bool>,
}

impl TypeDef {
    pub fn is_omit(&self) -> bool {
        self.omit.unwrap_or(false)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub default_author: Option<String>,
    #[serde(default)]
    pub current_version: Option<String>,
    #[serde(default)]
    pub version_files: Vec<String>,
    #[serde(default = "Config::default_unreleased_dir")]
    pub unreleased_dir: String,
    /// The repo's changelog file, CWD-relative. Unset means CHANGELOG.md.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changelog_path: Option<String>,
    /// Type definitions map: controls headings, bump defaults, order, omit per type.
    /// Keys are type IDs (e.g. "feat", "fix", "security"). Insertion order = gen prompt order.
    /// Built-in types (feat, fix, breaking, chore, docs) are always available as fallback.
    #[serde(default)]
    pub type_definitions: IndexMap<String, TypeDef>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            default_author: None,
            current_version: None,
            version_files: vec![],
            unreleased_dir: Self::default_unreleased_dir(),
            changelog_path: None,
            type_definitions: IndexMap::new(),
        }
    }
}

impl Config {
    pub fn default_unreleased_dir() -> String {
        ".changelogs".into()
    }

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
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(ChangelogError::InvalidChangelogPath(
                "must not be empty".into(),
            ));
        }
        let path = Path::new(trimmed);
        if path.is_absolute() {
            return Err(ChangelogError::InvalidChangelogPath(format!(
                "{trimmed} is not a CWD-relative path"
            )));
        }
        if path.components().any(|c| matches!(c, Component::ParentDir)) {
            return Err(ChangelogError::InvalidChangelogPath(format!(
                "{trimmed} must not contain '..'"
            )));
        }
        Ok(trimmed)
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

pub fn load_config() -> Result<Config, ChangelogError> {
    load_config_from(Path::new(".changelogs/config.yml"))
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
    let dir = Path::new(".changelogs");
    if !dir.exists() {
        std::fs::create_dir_all(dir)?;
    }
    let content = serde_yaml::to_string(config)?;
    std::fs::write(".changelogs/config.yml", content)?;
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
    fn test_config_default_unreleased_dir() {
        let config = Config::default();
        assert_eq!(config.unreleased_dir, ".changelogs");
    }

    #[test]
    fn test_config_no_released_dir() {
        // Compile-time check: Config struct must not have released_dir field.
        // This test just instantiates Config::default() — if released_dir existed
        // and were required, it would fail to compile.
        let config = Config::default();
        assert_eq!(config.unreleased_dir, ".changelogs");
        // If released_dir field existed, the line below would need to compile:
        // let _ = config.released_dir; — it should not compile.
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
unreleased_dir: .changelogs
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
        assert_eq!(config.unreleased_dir, ".changelogs");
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
        assert_eq!(config.unreleased_dir, ".changelogs");
        assert!(config.type_definitions.is_empty());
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
unreleased_dir: .changelogs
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
        assert_eq!(config.unreleased_dir, ".changelogs");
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
        assert_eq!(config.unreleased_dir, ".changelogs");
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
        std::fs::write(&config_path, "unreleased_dir: .changelogs\n").unwrap();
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
}
