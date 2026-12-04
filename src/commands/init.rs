use std::path::Path;

use crate::config::{save_config, Config, CHANGELOGS_DIR};
use crate::error::ChangelogError;

pub fn run() -> Result<(), ChangelogError> {
    let dir = Path::new(CHANGELOGS_DIR);
    let config_path = dir.join("config.yml");

    if !dir.exists() {
        std::fs::create_dir_all(dir)?;
        println!("Created {CHANGELOGS_DIR}/");
    }

    if config_path.exists() {
        eprintln!("Warning: {CHANGELOGS_DIR}/config.yml already exists, skipping.");
    } else {
        let config = Config::default();
        save_config(&config)?;
        println!("Created {CHANGELOGS_DIR}/config.yml");
    }

    println!(
        "Next: run `logcraft agents` and paste its output into AGENTS.md so coding agents \
         follow this project's changelog rules."
    );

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
                dir.join(CHANGELOGS_DIR).exists(),
                ".changelogs dir should exist"
            );
            let config_path = dir.join(CHANGELOGS_DIR).join("config.yml");
            assert!(config_path.exists(), ".changelogs/config.yml should exist");
            let content = std::fs::read_to_string(&config_path).unwrap();
            let parsed: Config = serde_yaml::from_str(&content).unwrap();
            assert!(
                parsed.changelog_path.is_none(),
                "init must not emit the default changelog_path key"
            );
            assert!(
                !content.contains("changelog_path"),
                "init must not emit the default changelog_path key"
            );
            assert!(
                !content.contains("commit:"),
                "init must not emit the default commit key"
            );
        });
    }

    #[test]
    #[serial]
    fn test_init_idempotent() {
        run_in_dir(|dir| {
            run().unwrap();
            let content_before =
                std::fs::read_to_string(dir.join(CHANGELOGS_DIR).join("config.yml")).unwrap();

            // Run again — should not error or overwrite
            run().unwrap();
            let content_after =
                std::fs::read_to_string(dir.join(CHANGELOGS_DIR).join("config.yml")).unwrap();

            assert_eq!(
                content_before, content_after,
                "config should not be overwritten on second init"
            );
        });
    }
}
