use std::path::Path;

use crate::entry::{BumpLevel, Entry};
use crate::error::ChangelogError;

#[derive(Debug, Clone, PartialEq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl Version {
    pub fn parse(s: &str) -> Result<Self, ChangelogError> {
        let s = s.trim().trim_start_matches('v');
        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() != 3 {
            return Err(ChangelogError::InvalidVersion(s.to_string()));
        }
        let major = parts[0]
            .parse::<u64>()
            .map_err(|_| ChangelogError::InvalidVersion(s.to_string()))?;
        let minor = parts[1]
            .parse::<u64>()
            .map_err(|_| ChangelogError::InvalidVersion(s.to_string()))?;
        let patch = parts[2]
            .parse::<u64>()
            .map_err(|_| ChangelogError::InvalidVersion(s.to_string()))?;
        Ok(Self {
            major,
            minor,
            patch,
        })
    }

    pub fn bump(&self, level: &BumpLevel) -> Self {
        match level {
            BumpLevel::Major => Self {
                major: self.major + 1,
                minor: 0,
                patch: 0,
            },
            BumpLevel::Minor => Self {
                major: self.major,
                minor: self.minor + 1,
                patch: 0,
            },
            BumpLevel::Patch => Self {
                major: self.major,
                minor: self.minor,
                patch: self.patch + 1,
            },
        }
    }

    pub fn to_string(&self) -> String {
        format!("{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

pub fn resolve_bump(entries: &[Entry]) -> BumpLevel {
    entries
        .iter()
        .map(|e| e.bump.clone())
        .max()
        .unwrap_or(BumpLevel::Patch)
}

pub fn detect_version_from_files(files: &[String]) -> Option<String> {
    for file in files {
        if let Some(version) = detect_from_file(Path::new(file)) {
            return Some(version);
        }
    }
    None
}

fn detect_from_file(path: &Path) -> Option<String> {
    let filename = path.file_name()?.to_str()?;
    let content = std::fs::read_to_string(path).ok()?;

    match filename {
        "Cargo.toml" => {
            // Search for `version = "..."` line
            let re = regex::Regex::new(r#"^version\s*=\s*"([^"]+)""#).unwrap();
            for line in content.lines() {
                if let Some(caps) = re.captures(line) {
                    return Some(caps[1].to_string());
                }
            }
            None
        }
        "package.json" => {
            let json: serde_json::Value = serde_json::from_str(&content).ok()?;
            json.get("version")?.as_str().map(|s| s.to_string())
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entry::{BumpLevel, Entry, EntryType};
    use tempfile::TempDir;

    fn make_entry(bump: BumpLevel) -> Entry {
        Entry {
            title: "test".into(),
            entry_type: EntryType::Feat,
            bump,
            author: "test".into(),
            issue_ref: None,
        }
    }

    #[test]
    fn test_resolve_bump_patch_and_minor() {
        let entries = vec![make_entry(BumpLevel::Patch), make_entry(BumpLevel::Minor)];
        assert_eq!(resolve_bump(&entries), BumpLevel::Minor);
    }

    #[test]
    fn test_resolve_bump_minor_and_major() {
        let entries = vec![make_entry(BumpLevel::Minor), make_entry(BumpLevel::Major)];
        assert_eq!(resolve_bump(&entries), BumpLevel::Major);
    }

    #[test]
    fn test_version_bump_minor() {
        let v = Version {
            major: 1,
            minor: 2,
            patch: 3,
        };
        let bumped = v.bump(&BumpLevel::Minor);
        assert_eq!(
            bumped,
            Version {
                major: 1,
                minor: 3,
                patch: 0
            }
        );
    }

    #[test]
    fn test_version_bump_major() {
        let v = Version {
            major: 1,
            minor: 2,
            patch: 3,
        };
        let bumped = v.bump(&BumpLevel::Major);
        assert_eq!(
            bumped,
            Version {
                major: 2,
                minor: 0,
                patch: 0
            }
        );
    }

    #[test]
    fn test_detect_version_from_cargo_toml() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("Cargo.toml");
        std::fs::write(&path, "[package]\nname = \"foo\"\nversion = \"1.4.2\"\n").unwrap();
        let result = detect_version_from_files(&[path.to_str().unwrap().to_string()]);
        assert_eq!(result, Some("1.4.2".into()));
    }

    #[test]
    fn test_detect_version_from_package_json() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("package.json");
        std::fs::write(&path, r#"{"name":"foo","version":"2.0.0"}"#).unwrap();
        let result = detect_version_from_files(&[path.to_str().unwrap().to_string()]);
        assert_eq!(result, Some("2.0.0".into()));
    }
}
