use serde::Serialize;

use crate::entry::{Entry, EntryType};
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

pub fn group_entries(entries: &[Entry]) -> Vec<(EntryType, Vec<&Entry>)> {
    let mut groups: Vec<(EntryType, Vec<&Entry>)> = vec![];

    for entry in entries {
        // Find existing group for this type
        let pos = groups.iter().position(|(t, _)| t == &entry.entry_type);

        if let Some(idx) = pos {
            groups[idx].1.push(entry);
        } else {
            groups.push((entry.entry_type.clone(), vec![entry]));
        }
    }

    // Sort groups by sort_order
    groups.sort_by_key(|(t, _)| t.sort_order());
    groups
}

pub fn render_markdown(version: &str, date: &str, groups: &[(EntryType, Vec<&Entry>)]) -> String {
    let mut out = String::new();
    out.push_str(&format!("## [{}] - {}\n", version, date));

    for (entry_type, entries) in groups {
        if entries.is_empty() {
            continue;
        }
        out.push('\n');
        out.push_str(&format!("### {}\n", entry_type.display_heading()));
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
        let groups = group_entries(&entries);
        let refs: Vec<(EntryType, Vec<&Entry>)> = groups
            .iter()
            .map(|(t, e)| (t.clone(), e.iter().copied().collect()))
            .collect();
        let md = render_markdown("1.2.0", "2026-03-29", &refs);
        assert!(md.contains("## [1.2.0] - 2026-03-29"));
        assert!(md.contains("### Features"));
        assert!(md.contains("- Add dark mode support (#123) (alex)"));
    }

    #[test]
    fn test_render_markdown_feat_and_fix_order() {
        let feat = make_entry("New feature", EntryType::Feat, None, "alice");
        let fix = make_entry("Bug fix", EntryType::Fix, None, "bob");
        // Pass fix before feat to confirm sorting works
        let entries = [fix, feat];
        let groups = group_entries(&entries);
        let refs: Vec<(EntryType, Vec<&Entry>)> = groups
            .iter()
            .map(|(t, e)| (t.clone(), e.iter().copied().collect()))
            .collect();
        let md = render_markdown("1.0.0", "2026-03-29", &refs);
        // Features should appear before Fixes
        let feat_pos = md.find("### Features").unwrap();
        let fix_pos = md.find("### Fixes").unwrap();
        assert!(feat_pos < fix_pos, "Features should appear before Fixes");
        // No Breaking Changes section
        assert!(!md.contains("### Breaking Changes"));
    }
}
