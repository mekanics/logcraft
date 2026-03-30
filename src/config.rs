use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::path::Path;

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
    #[serde(default = "Config::default_released_dir")]
    pub released_dir: String,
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
            released_dir: Self::default_released_dir(),
            type_definitions: IndexMap::new(),
        }
    }
}

impl Config {
    pub fn default_unreleased_dir() -> String {
        "changelogs/unreleased".into()
    }

    pub fn default_released_dir() -> String {
        "changelogs/released".into()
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
    load_config_from(Path::new(".changelog.yml"))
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
    let content = serde_yaml::to_string(config)?;
    std::fs::write(".changelog.yml", content)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_load_valid_config() {
        let dir = TempDir::new().unwrap();
        let config_path = dir.path().join(".changelog.yml");
        let yaml = r#"
default_author: alex
current_version: "1.0.0"
version_files:
  - Cargo.toml
  - package.json
unreleased_dir: changelogs/unreleased
released_dir: changelogs/released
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
        assert_eq!(config.unreleased_dir, "changelogs/unreleased");
        assert_eq!(config.released_dir, "changelogs/released");
        assert_eq!(
            config.type_definitions["fix"].heading.as_deref(),
            Some("Bug Fixes")
        );
    }

    #[test]
    fn test_load_missing_config_returns_defaults() {
        let dir = TempDir::new().unwrap();
        let config_path = dir.path().join(".changelog.yml");
        let config = load_config_from(&config_path).unwrap();
        assert!(config.default_author.is_none());
        assert!(config.current_version.is_none());
        assert!(config.version_files.is_empty());
        assert_eq!(config.unreleased_dir, "changelogs/unreleased");
        assert_eq!(config.released_dir, "changelogs/released");
        assert!(config.type_definitions.is_empty());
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
}
