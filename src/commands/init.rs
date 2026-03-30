use std::path::Path;

use crate::config::{save_config, Config};
use crate::error::ChangelogError;

pub fn run() -> Result<(), ChangelogError> {
    let config_path = Path::new(".changelogs/.changelog.yml");

    // Create .changelogs/ directory first
    let dir = Path::new(".changelogs");
    if !dir.exists() {
        std::fs::create_dir_all(dir)?;
        println!("Created .changelogs/");
    }

    // Write config if it doesn't exist
    if config_path.exists() {
        eprintln!("Warning: .changelogs/.changelog.yml already exists, skipping.");
    } else {
        let config = Config::default();
        save_config(&config)?;
        println!("Created .changelogs/.changelog.yml");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn run_in_dir<F: FnOnce(&std::path::Path)>(f: F) {
        let dir = TempDir::new().unwrap();
        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(dir.path()).unwrap();
        f(dir.path());
        std::env::set_current_dir(prev).unwrap();
    }

    #[test]
    fn test_init_creates_changelogs_dir() {
        run_in_dir(|dir| {
            run().unwrap();
            assert!(
                dir.join(".changelogs").exists(),
                ".changelogs dir should exist"
            );
            assert!(
                dir.join(".changelogs/.changelog.yml").exists(),
                ".changelogs/.changelog.yml should exist"
            );
            // Verify it contains valid YAML with correct unreleased_dir
            let content = std::fs::read_to_string(dir.join(".changelogs/.changelog.yml")).unwrap();
            assert!(
                content.contains(".changelogs"),
                "config should reference .changelogs"
            );
        });
    }

    #[test]
    fn test_init_idempotent() {
        run_in_dir(|dir| {
            run().unwrap();
            let content_before =
                std::fs::read_to_string(dir.join(".changelogs/.changelog.yml")).unwrap();

            // Run again — should not error or overwrite
            run().unwrap();
            let content_after =
                std::fs::read_to_string(dir.join(".changelogs/.changelog.yml")).unwrap();

            assert_eq!(
                content_before, content_after,
                "config should not be overwritten on second init"
            );
        });
    }
}
