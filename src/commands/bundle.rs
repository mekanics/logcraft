use chrono::Local;
use std::path::Path;

use crate::config::{load_config, CHANGELOGS_DIR};
use crate::entry::load_entries;
use crate::error::ChangelogError;
use crate::format::{group_entries, render_json, render_markdown, BundleEntry, BundleOutput};
use crate::semver::{detect_version_from_files, resolve_bump, Version};

#[derive(Debug, Clone, PartialEq)]
pub enum OutputFormat {
    Markdown,
    Json,
}

pub struct BundleArgs {
    pub version: Option<String>,
    pub dry_run: bool,
    pub keep: bool,
    pub format: OutputFormat,
}

pub fn run(args: BundleArgs) -> Result<(), ChangelogError> {
    let config = load_config()?;
    let changelog_path = config.changelog_path()?;
    let entry_pairs = load_entries(Path::new(CHANGELOGS_DIR))?;

    if entry_pairs.is_empty() {
        return Err(ChangelogError::NoEntries);
    }

    let entry_list: Vec<_> = entry_pairs.iter().map(|(_, e)| e.clone()).collect();
    let paths: Vec<_> = entry_pairs.iter().map(|(p, _)| p.clone()).collect();

    // Determine version
    let version = if let Some(v) = args.version {
        v
    } else {
        // Auto-calculate from highest bump
        let bump = resolve_bump(&entry_list);
        let current_version = detect_version_from_files(&config.version_files)
            .or_else(|| config.current_version.clone())
            .ok_or_else(|| {
                ChangelogError::InvalidVersion(
                    "No current version found. Use `logcraft bundle <VERSION>` or set current_version in .changelogs/config.yml.".into(),
                )
            })?;
        let ver = Version::parse(&current_version)?;
        ver.bump(&bump).to_string()
    };

    let date = Local::now().format("%Y-%m-%d").to_string();

    let output_text = match args.format {
        OutputFormat::Markdown => {
            let groups = group_entries(&entry_list, &config);
            let refs: Vec<_> = groups
                .iter()
                .map(|(t, e)| (t.clone(), e.to_vec()))
                .collect();
            render_markdown(&version, &date, &refs, &config)
        }
        OutputFormat::Json => {
            let bundle_entries: Vec<BundleEntry> = entry_list
                .iter()
                .map(|e| BundleEntry {
                    entry_type: e.entry_type.clone(),
                    title: e.title.clone(),
                    issue_ref: e.issue_ref.clone(),
                    author: e.author.clone(),
                    bump: e.bump.clone(),
                })
                .collect();
            let output = BundleOutput {
                version: version.clone(),
                date: date.clone(),
                entries: bundle_entries,
            };
            render_json(&output)?
        }
    };

    // Dry-run: show what would happen without making changes
    if args.dry_run {
        println!("{}", output_text);
        if !args.keep {
            println!("\n[dry-run] Would delete {} entry file(s):", paths.len());
            for path in &paths {
                println!("  {}", path.display());
            }
        }
        println!("\n[dry-run] No files were changed.");
        return Ok(());
    }

    // Write to the changelog file
    if args.format == OutputFormat::Markdown {
        prepend_to_changelog(changelog_path, &output_text)?;
        println!("Updated {}", changelog_path);
    } else {
        println!("{}", output_text);
    }

    // Delete or keep entry files
    if !args.keep {
        let count = paths.len();
        for path in &paths {
            std::fs::remove_file(path)?;
        }
        println!("Deleted {count} entry file(s) from {CHANGELOGS_DIR}/");
    } else {
        println!("Kept {} entry file(s) (--keep flag set)", paths.len());
    }

    Ok(())
}

fn prepend_to_changelog(path: impl AsRef<Path>, content: &str) -> Result<(), ChangelogError> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let existing = if path.exists() {
        std::fs::read_to_string(path)?
    } else {
        String::new()
    };

    let new_content = if existing.is_empty() {
        content.to_string()
    } else {
        format!("{}\n{}", content, existing)
    };

    std::fs::write(path, new_content)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use serial_test::serial;
    use tempfile::TempDir;

    fn make_entry_yaml(title: &str) -> String {
        format!(
            r#"title: "{title}"
type: feat
bump: minor
author: test
"#,
            title = title
        )
    }

    fn setup_bundle_dir() -> (TempDir, std::path::PathBuf) {
        let dir = TempDir::new().unwrap();
        let changelogs = dir.path().join(".changelogs");
        std::fs::create_dir_all(&changelogs).unwrap();

        // Write a config
        let config = Config {
            current_version: Some("1.0.0".into()),
            ..Config::default()
        };
        let config_yaml = serde_yaml::to_string(&config).unwrap();
        std::fs::write(changelogs.join("config.yml"), config_yaml).unwrap();

        // Write two entry files
        std::fs::write(
            changelogs.join("entry-a.yml"),
            make_entry_yaml("Add feature A"),
        )
        .unwrap();
        std::fs::write(
            changelogs.join("entry-b.yml"),
            make_entry_yaml("Add feature B"),
        )
        .unwrap();

        (dir, changelogs)
    }

    /// Entries present, but no version discoverable from either source.
    fn setup_bundle_dir_without_version() -> TempDir {
        let dir = TempDir::new().unwrap();
        let changelogs = dir.path().join(".changelogs");
        std::fs::create_dir_all(&changelogs).unwrap();

        let config = Config {
            current_version: None,
            version_files: vec![],
            ..Config::default()
        };
        let config_yaml = serde_yaml::to_string(&config).unwrap();
        std::fs::write(changelogs.join("config.yml"), config_yaml).unwrap();
        std::fs::write(
            changelogs.join("entry-a.yml"),
            make_entry_yaml("Add feature A"),
        )
        .unwrap();

        dir
    }

    fn run_bundle_in(dir: &std::path::Path, args: BundleArgs) -> Result<(), ChangelogError> {
        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(dir).unwrap();
        let result = run(args);
        std::env::set_current_dir(prev).unwrap();
        result
    }

    #[test]
    #[serial]
    fn test_bundle_deletes_entry_files() {
        let (dir, changelogs) = setup_bundle_dir();
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                dry_run: false,
                keep: false,
                format: OutputFormat::Markdown,
            },
        )
        .unwrap();

        assert!(
            !changelogs.join("entry-a.yml").exists(),
            "entry-a.yml should be deleted"
        );
        assert!(
            !changelogs.join("entry-b.yml").exists(),
            "entry-b.yml should be deleted"
        );
        assert!(
            dir.path().join("CHANGELOG.md").exists(),
            "CHANGELOG.md should be created"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_keep_flag_preserves_entry_files() {
        let (dir, changelogs) = setup_bundle_dir();
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                dry_run: false,
                keep: true,
                format: OutputFormat::Markdown,
            },
        )
        .unwrap();

        assert!(
            changelogs.join("entry-a.yml").exists(),
            "entry-a.yml should still exist"
        );
        assert!(
            changelogs.join("entry-b.yml").exists(),
            "entry-b.yml should still exist"
        );
        assert!(
            dir.path().join("CHANGELOG.md").exists(),
            "CHANGELOG.md should be created"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_dry_run_lists_deletions() {
        let (dir, changelogs) = setup_bundle_dir();
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                dry_run: true,
                keep: false,
                format: OutputFormat::Markdown,
            },
        )
        .unwrap();

        // Files must NOT be deleted in dry-run
        assert!(
            changelogs.join("entry-a.yml").exists(),
            "entry-a.yml should not be deleted in dry-run"
        );
        assert!(
            changelogs.join("entry-b.yml").exists(),
            "entry-b.yml should not be deleted in dry-run"
        );
        // CHANGELOG.md must NOT be written in dry-run
        assert!(
            !dir.path().join("CHANGELOG.md").exists(),
            "CHANGELOG.md should not be created in dry-run"
        );
    }

    #[test]
    #[serial]
    fn test_missing_version_error_suggests_the_real_command() {
        let dir = setup_bundle_dir_without_version();
        let err = run_bundle_in(
            dir.path(),
            BundleArgs {
                version: None,
                dry_run: true,
                keep: true,
                format: OutputFormat::Markdown,
            },
        )
        .expect_err("bundling without any version source must fail");

        let message = err.to_string();
        assert!(
            message.contains("logcraft bundle"),
            "error should suggest a command the user can actually run, got: {}",
            message
        );
    }

    fn setup_bundle_dir_with_changelog_path(path: &str) -> TempDir {
        let (dir, _) = setup_bundle_dir();
        let config = Config {
            current_version: Some("1.0.0".into()),
            changelog_path: Some(path.into()),
            ..Config::default()
        };
        let config_yaml = serde_yaml::to_string(&config).unwrap();
        std::fs::write(dir.path().join(".changelogs/config.yml"), config_yaml).unwrap();
        dir
    }

    #[test]
    #[serial]
    fn test_bundle_writes_configured_changelog_path() {
        let dir = setup_bundle_dir_with_changelog_path("docs/history.md");
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                dry_run: false,
                keep: true,
                format: OutputFormat::Markdown,
            },
        )
        .unwrap();

        let changelog = dir.path().join("docs/history.md");
        assert!(
            changelog.exists(),
            "configured changelog file should be created"
        );
        let body = std::fs::read_to_string(&changelog).unwrap();
        assert!(
            body.contains("Add feature A"),
            "new section should be written to the configured path, got: {body}"
        );
        assert!(
            !dir.path().join("CHANGELOG.md").exists(),
            "default CHANGELOG.md should not be created"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_creates_missing_parent_dirs() {
        let dir = setup_bundle_dir_with_changelog_path("docs/history.md");
        assert!(
            !dir.path().join("docs").exists(),
            "parent dir must be absent before bundle"
        );
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                dry_run: false,
                keep: true,
                format: OutputFormat::Markdown,
            },
        )
        .unwrap();
        assert!(
            dir.path().join("docs").is_dir(),
            "parent dir should be created"
        );
        assert!(dir.path().join("docs/history.md").exists());
    }

    #[test]
    #[serial]
    fn test_bundle_prepends_existing_configured_file() {
        let dir = setup_bundle_dir_with_changelog_path("docs/history.md");
        std::fs::create_dir_all(dir.path().join("docs")).unwrap();
        std::fs::write(dir.path().join("docs/history.md"), "## old\n").unwrap();
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                dry_run: false,
                keep: true,
                format: OutputFormat::Markdown,
            },
        )
        .unwrap();
        let body = std::fs::read_to_string(dir.path().join("docs/history.md")).unwrap();
        let new_at = body.find("Add feature A").expect("new section missing");
        let old_at = body.find("## old").expect("prior body missing");
        assert!(new_at < old_at, "new section must prepend prior body");
    }

    #[test]
    #[serial]
    fn test_bundle_dry_run_does_not_write_configured_path() {
        let dir = setup_bundle_dir_with_changelog_path("docs/history.md");
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                dry_run: true,
                keep: false,
                format: OutputFormat::Markdown,
            },
        )
        .unwrap();
        assert!(
            !dir.path().join("docs/history.md").exists(),
            "dry-run must not create the configured changelog file"
        );
        assert!(
            !dir.path().join("docs").exists(),
            "dry-run must not create parents"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_json_does_not_write_configured_path() {
        let dir = setup_bundle_dir_with_changelog_path("docs/history.md");
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                dry_run: false,
                keep: true,
                format: OutputFormat::Json,
            },
        )
        .unwrap();
        assert!(
            !dir.path().join("docs/history.md").exists(),
            "json format must not write the changelog file"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_dry_run_rejects_invalid_changelog_path() {
        let dir = setup_bundle_dir_with_changelog_path("/tmp/history.md");
        let err = run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                dry_run: true,
                keep: true,
                format: OutputFormat::Markdown,
            },
        )
        .expect_err("invalid changelog_path must fail even on dry-run");
        assert!(
            err.to_string().contains("changelog_path"),
            "error should name the field, got: {err}"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_no_entries_names_changelogs_dir() {
        let dir = TempDir::new().unwrap();
        let err = run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                dry_run: true,
                keep: true,
                format: OutputFormat::Markdown,
            },
        )
        .expect_err("bundling with no pending entries must fail");
        let message = err.to_string();
        assert!(
            message.contains(".changelogs"),
            "error should name the entry directory, got: {message}"
        );
    }
}
