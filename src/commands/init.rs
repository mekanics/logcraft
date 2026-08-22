use std::path::Path;

use crate::config::{save_config, Config};
use crate::error::ChangelogError;

pub fn run() -> Result<(), ChangelogError> {
    let config_path = Path::new(".changelogs/config.yml");

    // Create .changelogs/ directory first
    let dir = Path::new(".changelogs");
    if !dir.exists() {
        std::fs::create_dir_all(dir)?;
        println!("Created .changelogs/");
    }

    // Write config if it doesn't exist
    if config_path.exists() {
        eprintln!("Warning: .changelogs/config.yml already exists, skipping.");
    } else {
        let config = Config::default();
        save_config(&config)?;
        println!("Created .changelogs/config.yml");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;
    use tempfile::TempDir;

    fn run_in_dir<F: FnOnce(&std::path::Path)>(f: F) {
        let dir = TempDir::new().unwrap();
        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(dir.path()).unwrap();
        f(dir.path());
        std::env::set_current_dir(prev).unwrap();
    }

    #[test]
    #[serial]
    fn test_init_creates_changelogs_dir() {
        run_in_dir(|dir| {
            run().unwrap();
            assert!(
                dir.join(".changelogs").exists(),
                ".changelogs dir should exist"
            );
            assert!(
                dir.join(".changelogs/config.yml").exists(),
                ".changelogs/config.yml should exist"
            );
            // Verify it contains valid YAML with correct unreleased_dir
            let content = std::fs::read_to_string(dir.join(".changelogs/config.yml")).unwrap();
            assert!(
                content.contains(".changelogs"),
                "config should reference .changelogs"
            );
            assert!(
                !content.contains("changelog_path"),
                "init must not emit the default changelog_path key"
            );
        });
    }

    #[test]
    #[serial]
    fn test_init_idempotent() {
        run_in_dir(|dir| {
            run().unwrap();
            let content_before =
                std::fs::read_to_string(dir.join(".changelogs/config.yml")).unwrap();

            // Run again — should not error or overwrite
            run().unwrap();
            let content_after =
                std::fs::read_to_string(dir.join(".changelogs/config.yml")).unwrap();

            assert_eq!(
                content_before, content_after,
                "config should not be overwritten on second init"
            );
        });
    }
}
