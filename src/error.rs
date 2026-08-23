use thiserror::Error;

#[derive(Debug, Error)]
pub enum ChangelogError {
    #[error("No .changelogs/config.yml found. Run `logcraft init` first.")]
    #[allow(dead_code)]
    ConfigNotFound,

    #[error("Invalid version string: {0}")]
    InvalidVersion(String),

    #[error("No unreleased entries found in .changelogs")]
    NoEntries,

    #[error("Git error: {0}")]
    Git(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("YAML parse error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Invalid changelog_path: {0}")]
    InvalidChangelogPath(String),

    #[error("Invalid version file: {0}")]
    InvalidVersionFile(String),
}
