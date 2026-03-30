use chrono::Local;
use std::path::Path;

use crate::config::load_config;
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
    pub no_move: bool,
    pub format: OutputFormat,
}

pub fn run(args: BundleArgs) -> Result<(), ChangelogError> {
    let config = load_config()?;
    let unreleased_dir = Path::new(&config.unreleased_dir);
    let entry_pairs = load_entries(unreleased_dir)?;

    if entry_pairs.is_empty() {
        return Err(ChangelogError::NoEntries(config.unreleased_dir.clone()));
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
                    "No current version found. Use `changelog bundle <VERSION>` or set current_version in .changelog.yml.".into(),
                )
            })?;
        let ver = Version::parse(&current_version)?;
        ver.bump(&bump).to_string()
    };

    let date = Local::now().format("%Y-%m-%d").to_string();

    let output_text = match args.format {
        OutputFormat::Markdown => {
            let groups = group_entries(&entry_list);
            let refs: Vec<_> = groups
                .iter()
                .map(|(t, e)| (t.clone(), e.iter().copied().collect::<Vec<_>>()))
                .collect();
            render_markdown(&version, &date, &refs)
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

    if args.dry_run {
        println!("{}", output_text);
        println!("\n[dry-run] No files were changed.");
        return Ok(());
    }

    // Write to CHANGELOG.md
    if args.format == OutputFormat::Markdown {
        prepend_to_changelog("CHANGELOG.md", &output_text)?;
        println!("Updated CHANGELOG.md");
    } else {
        println!("{}", output_text);
    }

    // Move entry files to released/<version>/
    if !args.no_move {
        let released_dir = Path::new(&config.released_dir).join(&version);
        std::fs::create_dir_all(&released_dir)?;
        for path in &paths {
            if let Some(filename) = path.file_name() {
                let dest = released_dir.join(filename);
                std::fs::rename(path, &dest)?;
            }
        }
        println!(
            "Moved {} entry file(s) to {}/",
            paths.len(),
            released_dir.display()
        );
    }

    Ok(())
}

fn prepend_to_changelog(path: &str, content: &str) -> Result<(), ChangelogError> {
    let existing = if Path::new(path).exists() {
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
