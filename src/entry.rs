use chrono::Local;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::error::ChangelogError;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BumpLevel {
    Patch,
    Minor,
    Major,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryType {
    Breaking,
    Feat,
    Fix,
    Chore,
    Docs,
    #[serde(untagged)]
    Custom(String),
}

impl EntryType {
    pub fn default_bump(&self) -> BumpLevel {
        match self {
            EntryType::Breaking => BumpLevel::Major,
            EntryType::Feat => BumpLevel::Minor,
            EntryType::Fix | EntryType::Chore | EntryType::Docs => BumpLevel::Patch,
            EntryType::Custom(_) => BumpLevel::Patch,
        }
    }

    pub fn display_heading(&self) -> &str {
        match self {
            EntryType::Breaking => "Breaking Changes",
            EntryType::Feat => "Features",
            EntryType::Fix => "Fixes",
            EntryType::Chore => "Chores",
            EntryType::Docs => "Documentation",
            EntryType::Custom(s) => s.as_str(),
        }
    }

    pub fn sort_order(&self) -> u8 {
        match self {
            EntryType::Breaking => 0,
            EntryType::Feat => 1,
            EntryType::Fix => 2,
            EntryType::Chore => 3,
            EntryType::Docs => 4,
            EntryType::Custom(_) => 5,
        }
    }
}

impl std::fmt::Display for EntryType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EntryType::Breaking => write!(f, "breaking"),
            EntryType::Feat => write!(f, "feat"),
            EntryType::Fix => write!(f, "fix"),
            EntryType::Chore => write!(f, "chore"),
            EntryType::Docs => write!(f, "docs"),
            EntryType::Custom(s) => write!(f, "{}", s),
        }
    }
}

impl std::str::FromStr for EntryType {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s.to_lowercase().as_str() {
            "breaking" => EntryType::Breaking,
            "feat" => EntryType::Feat,
            "fix" => EntryType::Fix,
            "chore" => EntryType::Chore,
            "docs" => EntryType::Docs,
            other => EntryType::Custom(other.to_string()),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub title: String,
    #[serde(rename = "type")]
    pub entry_type: EntryType,
    pub bump: BumpLevel,
    pub author: String,
    pub issue_ref: Option<String>,
}

pub fn load_entries(dir: &Path) -> Result<Vec<(PathBuf, Entry)>, ChangelogError> {
    if !dir.exists() {
        return Ok(vec![]);
    }
    let mut entries = vec![];
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("yml") {
            let content = std::fs::read_to_string(&path)?;
            match serde_yaml::from_str::<Entry>(&content) {
                Ok(e) => entries.push((path, e)),
                Err(err) => eprintln!("Warning: skipping {:?}: {}", path, err),
            }
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(entries)
}

pub fn save_entry(dir: &Path, entry: &Entry) -> Result<PathBuf, ChangelogError> {
    std::fs::create_dir_all(dir)?;
    let filename = generate_filename(entry);
    let path = dir.join(&filename);
    let content = serde_yaml::to_string(entry)?;
    std::fs::write(&path, content)?;
    Ok(path)
}

pub fn generate_filename(entry: &Entry) -> String {
    let timestamp = Local::now().format("%Y%m%d%H%M%S").to_string();

    let issue_part = entry.issue_ref.as_deref().map(|r| {
        // Strip '#' and replace '/' with '-'
        r.trim_start_matches('#').replace('/', "-")
    });

    // Build slug: lowercase, spaces→hyphens, alphanumeric+hyphens, max 40 chars
    let slug: String = entry
        .title
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        // Collapse multiple consecutive hyphens into one
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let slug = if slug.len() > 40 {
        slug[..40].trim_end_matches('-').to_string()
    } else {
        slug
    };

    match issue_part {
        Some(issue) => format!("{}-{}-{}.yml", timestamp, issue, slug),
        None => format!("{}-{}.yml", timestamp, slug),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_filename_with_issue_ref() {
        let entry = Entry {
            title: "Add dark mode support".into(),
            entry_type: EntryType::Feat,
            bump: BumpLevel::Minor,
            author: "alex".into(),
            issue_ref: Some("#123".into()),
        };
        let filename = generate_filename(&entry);
        // Should match <14 digits>-123-add-dark-mode-support.yml
        let re = regex::Regex::new(r"^\d{14}-123-add-dark-mode-support\.yml$").unwrap();
        assert!(
            re.is_match(&filename),
            "filename '{}' did not match pattern",
            filename
        );
    }
}
