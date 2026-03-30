use std::collections::HashMap;
use std::path::Path;

use crate::config::load_config;
use crate::entry::load_entries;
use crate::error::ChangelogError;
use crate::semver::{detect_version_from_files, resolve_bump, Version};

pub fn run() -> Result<(), ChangelogError> {
    let config = load_config()?;
    let unreleased_dir = Path::new(&config.unreleased_dir);
    let entries = load_entries(unreleased_dir)?;

    let count = entries.len();
    println!("Unreleased entries: {}", count);

    if count == 0 {
        println!("  (none)");
        return Ok(());
    }

    // Count by type
    let mut type_counts: HashMap<String, usize> = HashMap::new();
    let entry_list: Vec<_> = entries.iter().map(|(_, e)| e.clone()).collect();
    for entry in &entry_list {
        *type_counts.entry(entry.entry_type.to_string()).or_insert(0) += 1;
    }
    let mut type_vec: Vec<(String, usize)> = type_counts.into_iter().collect();
    type_vec.sort_by_key(|(k, _)| k.clone());
    let summary: Vec<String> = type_vec
        .iter()
        .map(|(t, c)| format!("{}: {}", t, c))
        .collect();
    println!("  {}", summary.join("  "));

    // Resolve next version
    let bump = resolve_bump(&entry_list);
    let bump_str = match &bump {
        crate::entry::BumpLevel::Major => "major",
        crate::entry::BumpLevel::Minor => "minor",
        crate::entry::BumpLevel::Patch => "patch",
    };

    // Find current version
    let current_version =
        detect_version_from_files(&config.version_files).or_else(|| config.current_version.clone());

    if let Some(ver_str) = current_version {
        match Version::parse(&ver_str) {
            Ok(ver) => {
                let next = ver.bump(&bump);
                println!("Next version: {} ({} bump)", next, bump_str);
            }
            Err(_) => {
                println!(
                    "Next bump: {} (current version could not be parsed: {})",
                    bump_str, ver_str
                );
            }
        }
    } else {
        println!("Next bump: {} (no current version detected)", bump_str);
    }

    Ok(())
}
