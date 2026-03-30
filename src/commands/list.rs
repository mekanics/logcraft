use std::path::Path;

use crate::config::load_config;
use crate::entry::{load_entries, resolve_heading, resolve_omit};
use crate::error::ChangelogError;

pub fn run() -> Result<(), ChangelogError> {
    let config = load_config()?;
    let unreleased_dir = Path::new(&config.unreleased_dir);
    let entries = load_entries(unreleased_dir)?;

    if entries.is_empty() {
        println!("No unreleased entries found in {}", config.unreleased_dir);
        return Ok(());
    }

    // Print table header
    println!(
        "{:<10} {:<8} {:<30} {:<45} {:<15} ISSUE REF",
        "TYPE", "BUMP", "HEADING", "TITLE", "AUTHOR"
    );
    println!("{}", "-".repeat(115));

    for (_path, entry) in &entries {
        let bump_str = match entry.bump {
            crate::entry::BumpLevel::Major => "major",
            crate::entry::BumpLevel::Minor => "minor",
            crate::entry::BumpLevel::Patch => "patch",
        };
        let issue = entry.issue_ref.as_deref().unwrap_or("-");
        let title = if entry.title.len() > 43 {
            format!("{}...", &entry.title[..40])
        } else {
            entry.title.clone()
        };
        let heading = resolve_heading(&entry.entry_type, &config);
        let heading_cell = if resolve_omit(&entry.entry_type, &config) {
            format!("{} [omit]", heading)
        } else {
            heading.into_owned()
        };
        println!(
            "{:<10} {:<8} {:<30} {:<45} {:<15} {}",
            entry.entry_type, bump_str, heading_cell, title, entry.author, issue
        );
    }

    Ok(())
}
