use std::path::Path;

use crate::commands::OutputFormat;
use crate::config::{load_config, CHANGELOGS_DIR};
use crate::entry::{load_carried_entries, load_entries, BumpLevel};
use crate::error::ChangelogError;
use crate::format::{to_json, EntryView, ListOutput};

pub fn run(format: OutputFormat) -> Result<(), ChangelogError> {
    let config = load_config()?;
    let loaded = load_entries(Path::new(CHANGELOGS_DIR))?;
    let carried = load_carried_entries()?;
    // Pending first, then carried: the text table groups them in this order.
    let entries: Vec<EntryView> = loaded
        .iter()
        .map(|(path, entry)| EntryView::new(path, entry, &config))
        .chain(
            carried
                .iter()
                .map(|(path, entry)| EntryView::new(path, entry, &config).carried()),
        )
        .collect();

    let rendered = match format {
        OutputFormat::Json => to_json(&ListOutput { entries })?,
        OutputFormat::Text => render_text(&entries),
    };
    println!("{rendered}");
    Ok(())
}

fn render_text(entries: &[EntryView]) -> String {
    if entries.is_empty() {
        return format!("No unreleased entries found in {CHANGELOGS_DIR}");
    }

    let mut lines = vec![
        format!(
            "{:<10} {:<8} {:<30} {:<45} {:<15} ISSUE REF",
            "TYPE", "BUMP", "HEADING", "TITLE", "AUTHOR"
        ),
        "-".repeat(115),
    ];
    let mut in_carried_group = false;
    for entry in entries {
        if entry.carried && !in_carried_group {
            lines.push("Carried from prereleases".to_string());
            in_carried_group = true;
        }
        let issue = entry.issue_ref.as_deref().unwrap_or("-");
        let author = entry.author.as_deref().unwrap_or("-");
        lines.push(format!(
            "{:<10} {:<8} {:<30} {:<45} {:<15} {}",
            entry.entry_type,
            bump_label(&entry.bump),
            entry.heading,
            truncate_title(&entry.title),
            author,
            issue
        ));
    }
    lines.join("\n")
}

/// Titles longer than 43 characters keep the first 40 characters, not bytes.
fn truncate_title(title: &str) -> String {
    if title.chars().count() > 43 {
        let kept: String = title.chars().take(40).collect();
        format!("{kept}...")
    } else {
        title.to_string()
    }
}

fn bump_label(level: &BumpLevel) -> &'static str {
    match level {
        BumpLevel::Major => "major",
        BumpLevel::Minor => "minor",
        BumpLevel::Patch => "patch",
    }
}
