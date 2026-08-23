use std::collections::HashMap;
use std::path::Path;

use crate::config::{load_config, CHANGELOGS_DIR};
use crate::entry::load_entries;
use crate::error::ChangelogError;
use crate::semver::{resolve_bump, Version};
use crate::version_file::VersionFiles;

pub fn run() -> Result<(), ChangelogError> {
    let config = load_config()?;
    let files = VersionFiles::open(&config.version_files)?;
    let entries = load_entries(Path::new(CHANGELOGS_DIR))?;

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

    let current_version = files
        .current()
        .map(str::to_string)
        .or_else(|| config.current_version.clone());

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use serial_test::serial;
    use tempfile::TempDir;

    #[test]
    #[serial]
    fn status_errors_on_unknown_listed_file() {
        let dir = TempDir::new().unwrap();
        let changelogs = dir.path().join(".changelogs");
        std::fs::create_dir_all(&changelogs).unwrap();
        let config = Config {
            version_files: vec!["setup.py".into()],
            ..Config::default()
        };
        std::fs::write(
            changelogs.join("config.yml"),
            serde_yaml::to_string(&config).unwrap(),
        )
        .unwrap();
        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(dir.path()).unwrap();
        let result = run();
        std::env::set_current_dir(prev).unwrap();
        let err = result.expect_err("unknown version file must fail even with no entries");
        assert!(err.to_string().contains("version file"), "got: {err}");
    }
}
