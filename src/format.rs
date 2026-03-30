use serde::Serialize;

use crate::config::Config;
use crate::entry::{resolve_heading, resolve_omit, resolve_order, Entry, EntryType};
use crate::error::ChangelogError;

#[derive(Debug, Serialize)]
pub struct BundleOutput {
    pub version: String,
    pub date: String,
    pub entries: Vec<BundleEntry>,
}

#[derive(Debug, Serialize)]
pub struct BundleEntry {
    pub entry_type: EntryType,
    pub title: String,
    pub issue_ref: Option<String>,
    pub author: String,
    pub bump: crate::entry::BumpLevel,
}

pub fn group_entries<'a>(
    entries: &'a [Entry],
    config: &Config,
) -> Vec<(EntryType, Vec<&'a Entry>)> {
    let mut groups: Vec<(EntryType, Vec<&Entry>)> = vec![];

    for entry in entries {
        let pos = groups.iter().position(|(t, _)| t == &entry.entry_type);
        if let Some(idx) = pos {
            groups[idx].1.push(entry);
        } else {
            groups.push((entry.entry_type.clone(), vec![entry]));
        }
    }

    // Sort groups by config-aware order
    groups.sort_by_key(|(t, _)| resolve_order(t, config));
    groups
}

pub fn render_markdown(
    version: &str,
    date: &str,
    groups: &[(EntryType, Vec<&Entry>)],
    config: &Config,
) -> String {
    let mut out = String::new();
    out.push_str(&format!("## [{}] - {}\n", version, date));

    for (entry_type, entries) in groups {
        if entries.is_empty() {
            continue;
        }
        // Skip omitted types
        if resolve_omit(entry_type, config) {
            continue;
        }
        let heading = resolve_heading(entry_type, config);
        out.push('\n');
        out.push_str(&format!("### {}\n", heading));
        for entry in entries {
            let issue_part = entry
                .issue_ref
                .as_deref()
                .map(|r| format!(" ({})", r))
                .unwrap_or_default();
            out.push_str(&format!(
                "- {}{} ({})\n",
                entry.title, issue_part, entry.author
            ));
        }
    }

    out
}

pub fn render_json(output: &BundleOutput) -> Result<String, ChangelogError> {
    Ok(serde_json::to_string_pretty(output)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, TypeDef};
    use crate::entry::{BumpLevel, Entry, EntryType};

    fn make_entry(
        title: &str,
        entry_type: EntryType,
        issue_ref: Option<&str>,
        author: &str,
    ) -> Entry {
        Entry {
            title: title.into(),
            entry_type,
            bump: BumpLevel::Minor,
            author: author.into(),
            issue_ref: issue_ref.map(|s| s.into()),
        }
    }

    #[test]
    fn test_render_markdown_single_feat() {
        let entry = make_entry(
            "Add dark mode support",
            EntryType::Feat,
            Some("#123"),
            "alex",
        );
        let entries = [entry];
        let config = Config::default();
        let groups = group_entries(&entries, &config);
        let refs: Vec<(EntryType, Vec<&Entry>)> = groups
            .iter()
            .map(|(t, e)| (t.clone(), e.iter().copied().collect()))
            .collect();
        let md = render_markdown("1.2.0", "2026-03-29", &refs, &config);
        assert!(md.contains("## [1.2.0] - 2026-03-29"));
        assert!(md.contains("### Features"));
        assert!(md.contains("- Add dark mode support (#123) (alex)"));
    }

    #[test]
    fn test_render_markdown_feat_and_fix_order() {
        let feat = make_entry("New feature", EntryType::Feat, None, "alice");
        let fix = make_entry("Bug fix", EntryType::Fix, None, "bob");
        let entries = [fix, feat];
        let config = Config::default();
        let groups = group_entries(&entries, &config);
        let refs: Vec<(EntryType, Vec<&Entry>)> = groups
            .iter()
            .map(|(t, e)| (t.clone(), e.iter().copied().collect()))
            .collect();
        let md = render_markdown("1.0.0", "2026-03-29", &refs, &config);
        let feat_pos = md.find("### Features").unwrap();
        let fix_pos = md.find("### Fixes").unwrap();
        assert!(feat_pos < fix_pos, "Features should appear before Fixes");
        assert!(!md.contains("### Breaking Changes"));
    }

    #[test]
    fn test_custom_type_uses_type_definitions_heading() {
        let mut config = Config::default();
        config.type_definitions.insert(
            "perf".into(),
            TypeDef {
                heading: Some("Performance Improvements".into()),
                bump: None,
                order: Some(3),
                omit: None,
            },
        );
        let entry = make_entry(
            "Speed up parsing",
            EntryType::Custom("perf".into()),
            None,
            "alex",
        );
        let entries = [entry];
        let groups = group_entries(&entries, &config);
        let refs: Vec<(EntryType, Vec<&Entry>)> = groups
            .iter()
            .map(|(t, e)| (t.clone(), e.iter().copied().collect()))
            .collect();
        let md = render_markdown("1.0.0", "2026-03-29", &refs, &config);
        assert!(md.contains("### Performance Improvements"));
        assert!(!md.contains("### perf"));
    }

    #[test]
    fn test_builtin_heading_override() {
        let mut config = Config::default();
        config.type_definitions.insert(
            "fix".into(),
            TypeDef {
                heading: Some("Bug Fixes".into()),
                bump: None,
                order: None,
                omit: None,
            },
        );
        let entry = make_entry("Fix login redirect", EntryType::Fix, None, "bob");
        let entries = [entry];
        let groups = group_entries(&entries, &config);
        let refs: Vec<(EntryType, Vec<&Entry>)> = groups
            .iter()
            .map(|(t, e)| (t.clone(), e.iter().copied().collect()))
            .collect();
        let md = render_markdown("1.0.0", "2026-03-29", &refs, &config);
        assert!(md.contains("### Bug Fixes"));
        assert!(!md.contains("### Fixes"));
    }

    #[test]
    fn test_omit_type_excluded_from_changelog() {
        let mut config = Config::default();
        config.type_definitions.insert(
            "chore".into(),
            TypeDef {
                heading: Some("Chores".into()),
                bump: None,
                order: None,
                omit: Some(true),
            },
        );
        let chore = make_entry("Update deps", EntryType::Chore, None, "bot");
        let feat = make_entry("New feature", EntryType::Feat, None, "alice");
        let entries = [chore, feat];
        let groups = group_entries(&entries, &config);
        let refs: Vec<(EntryType, Vec<&Entry>)> = groups
            .iter()
            .map(|(t, e)| (t.clone(), e.iter().copied().collect()))
            .collect();
        let md = render_markdown("1.0.0", "2026-03-29", &refs, &config);
        assert!(!md.contains("### Chores"), "Chores section must be absent");
        assert!(!md.contains("Update deps"), "Chore entry must be absent");
        assert!(md.contains("### Features"), "Features must still appear");
    }

    #[test]
    fn test_type_definitions_sort_order() {
        let mut config = Config::default();
        config.type_definitions.insert(
            "security".into(),
            TypeDef {
                heading: Some("Security".into()),
                bump: None,
                order: Some(0), // before feat (order 1)
                omit: None,
            },
        );
        let feat = make_entry("New feature", EntryType::Feat, None, "alice");
        let security = make_entry("CVE fix", EntryType::Custom("security".into()), None, "bob");
        let entries = [feat, security];
        let groups = group_entries(&entries, &config);
        let refs: Vec<(EntryType, Vec<&Entry>)> = groups
            .iter()
            .map(|(t, e)| (t.clone(), e.iter().copied().collect()))
            .collect();
        let md = render_markdown("1.0.0", "2026-03-29", &refs, &config);
        let security_pos = md.find("### Security").unwrap();
        let features_pos = md.find("### Features").unwrap();
        assert!(
            security_pos < features_pos,
            "Security should appear before Features"
        );
    }
}
