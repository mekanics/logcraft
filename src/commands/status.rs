use std::collections::BTreeMap;
use std::path::Path;

use crate::commands::OutputFormat;
use crate::config::{load_config, CHANGELOGS_DIR};
use crate::entry::{load_carried_entries, load_entries, BumpLevel};
use crate::error::ChangelogError;
use crate::format::{to_json, StatusOutput};
use crate::release::next_release;
use crate::version_file::VersionFiles;

pub fn run(format: OutputFormat) -> Result<(), ChangelogError> {
    let config = load_config()?;
    let loaded = load_entries(Path::new(CHANGELOGS_DIR))?;
    let files = VersionFiles::open(&config.version_files)?;
    let entries: Vec<_> = loaded.into_iter().map(|(_, entry)| entry).collect();
    let carried: Vec<_> = load_carried_entries()?
        .into_iter()
        .map(|(_, entry)| entry)
        .collect();
    let release = next_release(&config, &files, &entries, &carried, None)?;

    let mut by_type = BTreeMap::new();
    for entry in &entries {
        *by_type.entry(entry.entry_type.to_string()).or_insert(0) += 1;
    }

    let output = StatusOutput {
        pending: entries.len(),
        by_type,
        carried: carried.len(),
        bump: release.bump,
        current_version: release.current.map(|version| version.to_string()),
        next_version: release.next.map(|version| version.to_string()),
    };

    let rendered = match format {
        OutputFormat::Json => to_json(&output)?,
        OutputFormat::Text => render_text(&output),
    };
    println!("{rendered}");
    Ok(())
}

fn render_text(output: &StatusOutput) -> String {
    let mut lines = vec![format!("Unreleased entries: {}", output.pending)];
    if output.pending == 0 && output.carried == 0 {
        lines.push("  (none)".to_string());
        return lines.join("\n");
    }

    if output.pending > 0 {
        let summary = output
            .by_type
            .iter()
            .map(|(entry_type, count)| format!("{entry_type}: {count}"))
            .collect::<Vec<_>>()
            .join("  ");
        lines.push(format!("  {summary}"));
    }
    if output.carried > 0 {
        lines.push(format!("Carried from prereleases: {}", output.carried));
    }

    match (&output.next_version, &output.bump) {
        (Some(next), Some(bump)) => {
            lines.push(format!("Next version: {next} ({} bump)", bump_label(bump)));
        }
        (None, Some(bump)) => {
            lines.push(format!(
                "Next bump: {} (no current version detected)",
                bump_label(bump)
            ));
        }
        _ => {}
    }
    lines.join("\n")
}

fn bump_label(level: &BumpLevel) -> &'static str {
    match level {
        BumpLevel::Major => "major",
        BumpLevel::Minor => "minor",
        BumpLevel::Patch => "patch",
    }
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
        let result = run(crate::commands::OutputFormat::Text);
        std::env::set_current_dir(prev).unwrap();
        let err = result.expect_err("unknown version file must fail even with no entries");
        assert!(err.to_string().contains("version file"), "got: {err}");
    }
}
