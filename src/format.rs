use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;

use crate::check::{remedy, Problem, Requirement, SkipReason};
use crate::config::Config;
use crate::entry::{resolve_heading, resolve_order, BumpLevel, Entry, EntryType};
use crate::error::ChangelogError;

/// `count` and the noun that agrees with it: `1 entry`, `2 entries`. Zero takes the plural.
pub fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// One pending entry as every JSON command reports it.
///
/// `author` and `issue_ref` are always present: null when the entry has none.
/// `Entry` omits an absent author when it writes YAML; that must not carry over.
#[derive(Debug, Serialize)]
pub struct EntryView {
    pub file: String,
    pub title: String,
    #[serde(rename = "type")]
    pub entry_type: EntryType,
    pub bump: BumpLevel,
    pub heading: String,
    pub author: Option<String>,
    pub issue_ref: Option<String>,
    /// Shipped in a prerelease and waiting in `.changelogs/prerelease/`.
    pub carried: bool,
}

impl EntryView {
    pub fn new(path: &Path, entry: &Entry, config: &Config) -> Self {
        Self {
            file: repo_relative(path),
            title: entry.title.clone(),
            entry_type: entry.entry_type.clone(),
            bump: entry.bump.clone(),
            heading: resolve_heading(&entry.entry_type, config).into_owned(),
            author: entry.author.clone(),
            issue_ref: entry.issue_ref.clone(),
            carried: false,
        }
    }

    /// The same view, marked as a carried entry.
    pub fn carried(mut self) -> Self {
        self.carried = true;
        self
    }
}

/// `.changelogs/<name>.yml` with forward slashes on every OS.
pub fn repo_relative(path: &Path) -> String {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

#[derive(Debug, Serialize)]
pub struct ListOutput {
    pub entries: Vec<EntryView>,
}

#[derive(Debug, Serialize)]
pub struct StatusOutput {
    /// Pending entries only; carried entries are counted in `carried`.
    pub pending: usize,
    pub by_type: BTreeMap<String, usize>,
    /// Entries in `.changelogs/prerelease/`, waiting for the final release.
    pub carried: usize,
    /// Over pending and carried entries.
    pub bump: Option<BumpLevel>,
    pub current_version: Option<String>,
    pub next_version: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct VersionOutput {
    pub current_version: String,
    pub next_version: String,
    pub bump: BumpLevel,
}

#[derive(Debug, Serialize)]
pub struct BundleOutput {
    pub version: String,
    pub date: String,
    pub entries: Vec<EntryView>,
}

#[derive(Debug, Serialize)]
pub struct ProblemView {
    pub code: &'static str,
    pub message: String,
}

/// An entry file that failed `check`. Valid entries are not listed.
#[derive(Debug, Serialize)]
pub struct CheckEntryView {
    pub file: String,
    pub problems: Vec<ProblemView>,
}

/// The `--base` half of `check`. `matched_paths` is filled only when `status` is `missing`.
#[derive(Debug, Serialize)]
pub struct EntryRequiredView {
    pub base: String,
    pub status: &'static str,
    pub matched_paths: Vec<String>,
    pub skipped_by: Option<&'static str>,
}

/// What `check` found. Field names and `code` values are the contract; `message` text is not.
#[derive(Debug, Serialize)]
pub struct CheckOutput {
    pub ok: bool,
    pub entries: Vec<CheckEntryView>,
    /// Null without `--base`.
    pub entry_required: Option<EntryRequiredView>,
    /// The `gen` command to run; set only when the entry is missing.
    pub remedy: Option<String>,
    /// Entry files examined, for the text report only.
    #[serde(skip)]
    pub checked: usize,
}

impl EntryRequiredView {
    fn new(base: &str, requirement: &Requirement) -> Self {
        let (status, matched_paths, skipped_by) = match requirement {
            Requirement::NotEvaluated | Requirement::NotRequired => ("not_required", vec![], None),
            Requirement::Satisfied => ("satisfied", vec![], None),
            Requirement::Skipped(SkipReason::Trailer) => ("skipped", vec![], Some("trailer")),
            Requirement::Skipped(SkipReason::AllowMissing) => {
                ("skipped", vec![], Some("allow_missing"))
            }
            Requirement::Missing { matched } => ("missing", matched.clone(), None),
        };
        Self {
            base: base.to_string(),
            status,
            matched_paths,
            skipped_by,
        }
    }
}

impl CheckOutput {
    pub fn new(
        checked: usize,
        failing: Vec<(&Path, Vec<Problem>)>,
        base: Option<&str>,
        requirement: &Requirement,
        config: &Config,
    ) -> Self {
        let entries: Vec<CheckEntryView> = failing
            .into_iter()
            .map(|(path, problems)| CheckEntryView {
                file: repo_relative(path),
                problems: problems
                    .iter()
                    .map(|problem| ProblemView {
                        code: problem.code(),
                        message: problem.message(),
                    })
                    .collect(),
            })
            .collect();

        let entry_required = match (base, requirement) {
            (None, _) | (_, Requirement::NotEvaluated) => None,
            (Some(base), requirement) => Some(EntryRequiredView::new(base, requirement)),
        };
        let missing = matches!(requirement, Requirement::Missing { .. });

        Self {
            ok: entries.is_empty() && !missing,
            entries,
            entry_required,
            remedy: missing.then(|| remedy(config)),
            checked,
        }
    }

    /// Entry problems plus one for a missing entry.
    pub fn problem_count(&self) -> usize {
        let missing = self
            .entry_required
            .as_ref()
            .is_some_and(|required| required.status == "missing");
        self.entries
            .iter()
            .map(|entry| entry.problems.len())
            .sum::<usize>()
            + usize::from(missing)
    }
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
        let heading = resolve_heading(entry_type, config);
        out.push('\n');
        out.push_str(&format!("### {}\n", heading));
        for entry in entries {
            let issue_part = entry
                .issue_ref
                .as_deref()
                .map(|r| format!(" ({})", r))
                .unwrap_or_default();
            let author_part = entry
                .author
                .as_deref()
                .map(|name| format!(" ({name})"))
                .unwrap_or_default();
            out.push_str(&format!("- {}{}{}\n", entry.title, issue_part, author_part));
        }
    }

    out
}

pub fn to_json<T: Serialize>(value: &T) -> Result<String, ChangelogError> {
    Ok(serde_json::to_string_pretty(value)?)
}

/// GitHub / Common Changelog / Keep a Changelog file heading.
pub const FILE_HEADING: &str = "# Changelog";

/// True when `existing` already opens with an ATX H1 (`# ` at column 0).
pub fn has_file_heading(existing: &str) -> bool {
    first_content_line(existing).is_some_and(is_atx_h1)
}

/// Assemble the changelog file from existing bytes and a new release.
pub fn compose_changelog(existing: &str, section: &str) -> String {
    let section = section.trim_end();
    match split_heading_block(existing) {
        Some((prefix, rest)) => join_heading_release_rest(prefix, section, rest),
        None if existing.trim().is_empty() => {
            format!("{FILE_HEADING}\n\n{section}\n")
        }
        None => {
            let body = existing.trim_start_matches(['\n', '\r']);
            format!("{FILE_HEADING}\n\n{section}\n\n{body}")
        }
    }
}

fn first_content_line(existing: &str) -> Option<&str> {
    existing
        .lines()
        .map(trim_cr)
        .find(|line| !line.trim().is_empty())
}

fn trim_cr(line: &str) -> &str {
    line.trim_end_matches('\r')
}

fn is_atx_h1(line: &str) -> bool {
    let line = trim_cr(line);
    line.starts_with("# ") || line.starts_with("#\t")
}

fn is_atx_h2_plus(line: &str) -> bool {
    let line = trim_cr(line);
    let hashes = line.chars().take_while(|c| *c == '#').count();
    if !(2..=6).contains(&hashes) {
        return false;
    }
    matches!(line.as_bytes().get(hashes), None | Some(b' ') | Some(b'\t'))
}

/// Split after the opening H1 and any preamble, before the first level-2+ ATX heading.
fn split_heading_block(existing: &str) -> Option<(&str, &str)> {
    let mut saw_h1 = false;
    let mut rest_start = None;
    let mut pos = 0;
    for line in existing.split_inclusive('\n') {
        let content = trim_cr(line.trim_end_matches('\n'));
        if !saw_h1 {
            if content.trim().is_empty() {
                pos += line.len();
                continue;
            }
            if is_atx_h1(content) {
                saw_h1 = true;
                pos += line.len();
                continue;
            }
            return None;
        }
        if is_atx_h2_plus(content) {
            rest_start = Some(pos);
            break;
        }
        pos += line.len();
    }
    if !saw_h1 {
        return None;
    }
    let rest_at = rest_start.unwrap_or(existing.len());
    Some((&existing[..rest_at], &existing[rest_at..]))
}

fn join_heading_release_rest(prefix: &str, section: &str, rest: &str) -> String {
    let prefix = prefix.trim_end();
    let rest = rest.trim_start_matches(['\n', '\r']);
    if rest.is_empty() {
        format!("{prefix}\n\n{section}\n")
    } else {
        format!("{prefix}\n\n{section}\n\n{rest}")
    }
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
            author: Some(author.into()),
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
            .map(|(t, e)| (t.clone(), e.to_vec()))
            .collect();
        let md = render_markdown("1.2.0", "2026-03-29", &refs, &config);
        assert!(md.contains("## [1.2.0] - 2026-03-29"));
        assert!(md.contains("### Features"));
        assert!(md.contains("- Add dark mode support (#123) (alex)"));
        assert!(
            !md.contains(FILE_HEADING),
            "render_markdown must not emit the file heading"
        );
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
            .map(|(t, e)| (t.clone(), e.to_vec()))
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
            .map(|(t, e)| (t.clone(), e.to_vec()))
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
            },
        );
        let entry = make_entry("Fix login redirect", EntryType::Fix, None, "bob");
        let entries = [entry];
        let groups = group_entries(&entries, &config);
        let refs: Vec<(EntryType, Vec<&Entry>)> = groups
            .iter()
            .map(|(t, e)| (t.clone(), e.to_vec()))
            .collect();
        let md = render_markdown("1.0.0", "2026-03-29", &refs, &config);
        assert!(md.contains("### Bug Fixes"));
        assert!(!md.contains("### Fixes"));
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
            },
        );
        let feat = make_entry("New feature", EntryType::Feat, None, "alice");
        let security = make_entry("CVE fix", EntryType::Custom("security".into()), None, "bob");
        let entries = [feat, security];
        let groups = group_entries(&entries, &config);
        let refs: Vec<(EntryType, Vec<&Entry>)> = groups
            .iter()
            .map(|(t, e)| (t.clone(), e.to_vec()))
            .collect();
        let md = render_markdown("1.0.0", "2026-03-29", &refs, &config);
        let security_pos = md.find("### Security").unwrap();
        let features_pos = md.find("### Features").unwrap();
        assert!(
            security_pos < features_pos,
            "Security should appear before Features"
        );
    }

    const RELEASE: &str = "## [1.1.0] - 2026-03-29\n\n### Features\n- New thing\n";

    #[test]
    fn compose_changelog_empty_existing_starts_with_file_heading() {
        let composed = compose_changelog("", RELEASE);
        assert!(
            composed.starts_with("# Changelog\n"),
            "new changelog must open with the file heading, got: {composed}"
        );
        let heading_at = composed.find("# Changelog").unwrap();
        let release_at = composed.find("## [1.1.0]").unwrap();
        assert!(
            heading_at < release_at,
            "file heading must precede the release"
        );
    }

    #[test]
    fn compose_changelog_whitespace_only_existing_treated_as_empty() {
        let composed = compose_changelog("  \n\n", RELEASE);
        assert!(composed.starts_with("# Changelog\n"));
        assert!(composed.contains("## [1.1.0]"));
    }

    #[test]
    fn compose_changelog_injects_file_heading_on_headingless_body() {
        let composed = compose_changelog("## old\n", RELEASE);
        assert!(composed.starts_with("# Changelog\n"));
        assert_eq!(
            composed
                .lines()
                .filter(|line| *line == "# Changelog")
                .count(),
            1,
            "file heading must be injected once, got: {composed}"
        );
        let heading_at = composed.find("# Changelog").unwrap();
        let new_at = composed.find("## [1.1.0]").unwrap();
        let old_at = composed.find("## old").unwrap();
        assert!(
            heading_at < new_at && new_at < old_at,
            "heading, then new release, then old body, got: {composed}"
        );
    }

    #[test]
    fn compose_changelog_does_not_duplicate_existing_file_heading() {
        let existing = "# Changelog\n\n## old\n";
        let composed = compose_changelog(existing, RELEASE);
        assert_eq!(
            composed
                .lines()
                .filter(|line| *line == "# Changelog")
                .count(),
            1,
            "must not duplicate the file heading, got: {composed}"
        );
        let heading_at = composed.find("# Changelog").unwrap();
        let new_at = composed.find("## [1.1.0]").unwrap();
        let old_at = composed.find("## old").unwrap();
        assert!(
            heading_at < new_at && new_at < old_at,
            "new release must sit between file heading and old body, got: {composed}"
        );
    }

    #[test]
    fn compose_changelog_preserves_custom_file_heading() {
        let composed = compose_changelog("# History\n\n## old\n", RELEASE);
        assert!(
            composed.starts_with("# History\n"),
            "custom file heading must be preserved, got: {composed}"
        );
        assert!(
            !composed.lines().any(|line| line == "# Changelog"),
            "must not inject # Changelog over a custom H1, got: {composed}"
        );
        let heading_at = composed.find("# History").unwrap();
        let new_at = composed.find("## [1.1.0]").unwrap();
        let old_at = composed.find("## old").unwrap();
        assert!(heading_at < new_at && new_at < old_at);
    }

    #[test]
    fn compose_changelog_keeps_preamble_above_new_release() {
        let existing = "# Changelog\n\nAll notable changes.\n\n## old\n";
        let composed = compose_changelog(existing, RELEASE);
        let heading_at = composed.find("# Changelog").unwrap();
        let preamble_at = composed.find("All notable changes.").unwrap();
        let new_at = composed.find("## [1.1.0]").unwrap();
        let old_at = composed.find("## old").unwrap();
        assert!(
            heading_at < preamble_at && preamble_at < new_at && new_at < old_at,
            "preamble must stay above the new release, got: {composed}"
        );
    }

    #[test]
    fn compose_changelog_heading_only_file_gets_release_under_h1() {
        let composed = compose_changelog("# Changelog\n", RELEASE);
        assert!(composed.starts_with("# Changelog\n"));
        let heading_at = composed.find("# Changelog").unwrap();
        let release_at = composed.find("## [1.1.0]").unwrap();
        assert!(heading_at < release_at);
        assert!(!composed.contains("## old"));
    }

    /// #98: an entry with no author renders the issue and no empty parentheses.
    #[test]
    fn render_markdown_omits_author_parentheses_when_author_is_absent() {
        let entry = Entry {
            title: "Title".into(),
            entry_type: EntryType::Fix,
            bump: BumpLevel::Patch,
            author: None,
            issue_ref: Some("#98".into()),
        };
        let entries = [entry];
        let config = Config::default();
        let groups = group_entries(&entries, &config);
        let refs: Vec<(EntryType, Vec<&Entry>)> = groups
            .iter()
            .map(|(t, e)| (t.clone(), e.to_vec()))
            .collect();
        let md = render_markdown("1.0.0", "2026-03-29", &refs, &config);
        assert!(
            md.contains("- Title (#98)\n"),
            "absent author must not add parentheses, got: {md}"
        );
    }

    #[test]
    fn has_file_heading_detects_opening_atx_h1() {
        assert!(has_file_heading("# Changelog\n\n## old\n"));
        assert!(has_file_heading("# History\n"));
        assert!(has_file_heading("\n\n# Changelog\n"));
        assert!(!has_file_heading(""));
        assert!(!has_file_heading("## [0.2.0] - 2026-08-22\n"));
        assert!(!has_file_heading("#NoSpace\n"));
    }
}
