use std::path::Path;

use crate::config::load_config;
use crate::entry::load_entries;
use crate::error::ChangelogError;
use crate::semver::{detect_version_from_files, resolve_bump, Version};

pub fn run() -> Result<(), ChangelogError> {
    let config = load_config()?;
    let unreleased_dir = Path::new(&config.unreleased_dir);
    let entries = load_entries(unreleased_dir)?;
    let entry_list: Vec<_> = entries.into_iter().map(|(_, e)| e).collect();

    let bump = resolve_bump(&entry_list);

    // Find current version: version_files → config.current_version
    let current_version = detect_version_from_files(&config.version_files)
        .or_else(|| config.current_version.clone())
        .ok_or_else(|| ChangelogError::InvalidVersion("No current version found. Set current_version in .changelogs/config.yml or add version_files.".into()))?;

    let ver = Version::parse(&current_version)?;
    let next = ver.bump(&bump);

    // Print ONLY the version string (CI-friendly)
    println!("{}", next);

    Ok(())
}
