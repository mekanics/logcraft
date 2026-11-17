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
    /// Built-in bump for this type. Custom types have none.
    pub fn builtin_bump(&self) -> Option<BumpLevel> {
        match self {
            EntryType::Breaking => Some(BumpLevel::Major),
            EntryType::Feat => Some(BumpLevel::Minor),
            EntryType::Fix | EntryType::Chore | EntryType::Docs => Some(BumpLevel::Patch),
            EntryType::Custom(_) => None,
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
            EntryType::Custom(_) => 99,
        }
    }
}

impl std::fmt::Display for EntryType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // f.pad, not write!, so that width specifiers apply — `logcraft list`
        // aligns its TYPE column with `{:<10}`.
        f.pad(match self {
            EntryType::Breaking => "breaking",
            EntryType::Feat => "feat",
            EntryType::Fix => "fix",
            EntryType::Chore => "chore",
            EntryType::Docs => "docs",
            EntryType::Custom(s) => s.as_str(),
        })
    }
}

/// Trimmed `value` when it contains a non-whitespace character.
pub fn non_blank(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn blank_as_none<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(Option::<String>::deserialize(deserializer)?.and_then(|value| non_blank(&value)))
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
    #[serde(
        default,
        deserialize_with = "blank_as_none",
        skip_serializing_if = "Option::is_none"
    )]
    pub author: Option<String>,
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
        // Skip hidden files and the config file that live alongside entries in .changelogs/
        let filename = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let is_hidden = filename.starts_with('.');
        let is_config = filename == "config.yml";
        if !is_hidden && !is_config && path.extension().and_then(|e| e.to_str()) == Some("yml") {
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

    let issue_part = entry
        .issue_ref
        .as_deref()
        .map(|r| r.trim_start_matches('#').replace('/', "-"));

    let slug: String = entry
        .title
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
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

// --- Config-aware resolver functions ---

/// Resolve the CHANGELOG section heading for an entry type.
/// Priority: type_definitions[id].heading → built-in display_heading() → raw type string
pub fn resolve_heading<'a>(
    entry_type: &'a EntryType,
    config: &'a crate::config::Config,
) -> std::borrow::Cow<'a, str> {
    let type_str = entry_type.to_string();
    if let Some(def) = config.type_definitions.get(&type_str) {
        if let Some(ref h) = def.heading {
            return std::borrow::Cow::Borrowed(h.as_str());
        }
    }
    std::borrow::Cow::Borrowed(entry_type.display_heading())
}

/// Configured bump for a type, if one exists.
/// Priority: `type_definitions[id].bump` → `builtin_bump()` → `None`.
pub fn configured_default_bump(
    entry_type: &EntryType,
    config: &crate::config::Config,
) -> Option<BumpLevel> {
    let type_str = entry_type.to_string();
    if let Some(def) = config.type_definitions.get(&type_str) {
        if let Some(bump) = def.bump.clone() {
            return Some(bump);
        }
    }
    entry_type.builtin_bump()
}

/// Resolve the default bump level for the gen prompt pre-selection.
/// Priority: `configured_default_bump` → `Patch`.
pub fn resolve_default_bump(entry_type: &EntryType, config: &crate::config::Config) -> BumpLevel {
    configured_default_bump(entry_type, config).unwrap_or(BumpLevel::Patch)
}

/// Resolve the sort order for CHANGELOG section ordering.
/// Priority: type_definitions[id].order → built-in sort_order() → 99
pub fn resolve_order(entry_type: &EntryType, config: &crate::config::Config) -> i32 {
    let type_str = entry_type.to_string();
    if let Some(def) = config.type_definitions.get(&type_str) {
        if let Some(o) = def.order {
            return o;
        }
    }
    entry_type.sort_order() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #98: a blank author loads as no author.
    #[test]
    fn empty_author_yaml_loads_as_none() {
        let yaml = "title: Title\ntype: fix\nbump: patch\nauthor: ''\n";
        let entry: Entry = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(entry.author, None);
    }

    #[test]
    fn test_generate_filename_with_issue_ref() {
        let entry = Entry {
            title: "Add dark mode support".into(),
            entry_type: EntryType::Feat,
            bump: BumpLevel::Minor,
            author: Some("alex".into()),
            issue_ref: Some("#123".into()),
        };
        let filename = generate_filename(&entry);
        let re = regex::Regex::new(r"^\d{14}-123-add-dark-mode-support\.yml$").unwrap();
        assert!(
            re.is_match(&filename),
            "filename '{}' did not match pattern",
            filename
        );
    }

    #[test]
    fn test_entry_type_display_honours_width_for_table_alignment() {
        assert_eq!(format!("{:<10}|", EntryType::Feat), "feat      |");
        assert_eq!(
            format!("{:<10}|", EntryType::Custom("perf".into())),
            "perf      |"
        );
        // Unpadded formatting must be unchanged — resolvers key off this string.
        assert_eq!(EntryType::Breaking.to_string(), "breaking");
    }

    #[test]
    fn test_unknown_custom_type_falls_back_to_raw_name() {
        let config = crate::config::Config::default();
        let et = EntryType::Custom("refactor".into());
        let heading = resolve_heading(&et, &config);
        assert_eq!(heading, "refactor");
    }

    #[test]
    fn test_resolve_default_bump_from_type_definitions() {
        let mut config = crate::config::Config::default();
        config.type_definitions.insert(
            "perf".into(),
            crate::config::TypeDef {
                heading: None,
                bump: Some(BumpLevel::Minor),
                order: None,
            },
        );
        let et = EntryType::Custom("perf".into());
        assert_eq!(resolve_default_bump(&et, &config), BumpLevel::Minor);
    }

    #[test]
    fn test_config_without_type_definitions_is_backward_compatible() {
        let config = crate::config::Config::default();
        assert!(config.type_definitions.is_empty());
        assert_eq!(resolve_heading(&EntryType::Feat, &config), "Features");
        assert_eq!(
            resolve_default_bump(&EntryType::Feat, &config),
            BumpLevel::Minor
        );
        assert_eq!(resolve_order(&EntryType::Chore, &config), 3);
    }
}
