use std::path::Path;

use crate::config::load_config;
use crate::entry::load_entries;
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
        "{:<10} {:<8} {:<45} {:<15} {}",
        "TYPE", "BUMP", "TITLE", "AUTHOR", "ISSUE REF"
    );
    println!("{}", "-".repeat(90));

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
        println!(
            "{:<10} {:<8} {:<45} {:<15} {}",
            entry.entry_type,
            bump_str,
            title,
            entry.author,
            issue
        );
    }

    Ok(())
}
