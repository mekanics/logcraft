use std::path::Path;

use crate::commands::OutputFormat;
use crate::config::{load_config, CHANGELOGS_DIR};
use crate::entry::{load_carried_entries, load_entries};
use crate::error::ChangelogError;
use crate::format::{to_json, VersionOutput};
use crate::release::next_release;
use crate::semver::PreTag;
use crate::version_file::VersionFiles;

pub fn run(format: OutputFormat, pre: Option<PreTag>) -> Result<(), ChangelogError> {
    let pre = pre.as_ref();
    let rendered = match format {
        OutputFormat::Text => prepare(pre)?.next_version,
        OutputFormat::Json => to_json(&prepare(pre)?)?,
    };
    println!("{rendered}");
    Ok(())
}

fn prepare(pre: Option<&PreTag>) -> Result<VersionOutput, ChangelogError> {
    let config = load_config()?;
    let entries: Vec<_> = load_entries(Path::new(CHANGELOGS_DIR))?
        .into_iter()
        .map(|(_, entry)| entry)
        .collect();
    // R5: a prerelease ships something new, so `--pre` with nothing pending fails before
    // a malformed carried entry or a missing version file can mask the empty set.
    if pre.is_some() && entries.is_empty() {
        return Err(ChangelogError::NoEntries);
    }
    let carried: Vec<_> = load_carried_entries()?
        .into_iter()
        .map(|(_, entry)| entry)
        .collect();
    // No entries wins over a missing or unparseable version, matching bundle.
    // Carried entries alone still release the final version.
    if entries.is_empty() && carried.is_empty() {
        return Err(ChangelogError::NoEntries);
    }

    let files = VersionFiles::open(&config.version_files)?;
    let release = next_release(&config, &files, &entries, &carried, pre)?;
    // Pending or carried entries exist, so `bump` is set and `next` is set iff `current` is.
    match (release.current, release.bump, release.next) {
        (Some(current), Some(bump), Some(next)) => Ok(VersionOutput {
            current_version: current.to_string(),
            next_version: next.to_string(),
            bump,
        }),
        _ => Err(ChangelogError::InvalidVersion(
            "No current version found. Set current_version in .changelogs/config.yml or add version_files.".into(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use serial_test::serial;
    use tempfile::TempDir;

    fn next_in(dir: &std::path::Path) -> Result<String, ChangelogError> {
        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(dir).unwrap();
        let result = prepare(None).map(|output| output.next_version);
        std::env::set_current_dir(prev).unwrap();
        result
    }

    #[test]
    #[serial]
    fn version_errors_on_unknown_listed_file() {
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
        std::fs::write(
            changelogs.join("entry.yml"),
            "title: x\ntype: feat\nbump: minor\nauthor: t\n",
        )
        .unwrap();
        let err = next_in(dir.path()).expect_err("unknown version file must fail");
        assert!(err.to_string().contains("version file"), "got: {err}");
    }

    #[test]
    #[serial]
    fn version_prints_four_part_for_an_msbuild_project() {
        let dir = TempDir::new().unwrap();
        let changelogs = dir.path().join(".changelogs");
        std::fs::create_dir_all(&changelogs).unwrap();
        let config = Config {
            version_files: vec!["App.csproj".into()],
            ..Config::default()
        };
        std::fs::write(
            changelogs.join("config.yml"),
            serde_yaml::to_string(&config).unwrap(),
        )
        .unwrap();
        std::fs::write(
            changelogs.join("entry.yml"),
            "title: x\ntype: feat\nbump: minor\nauthor: t\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("App.csproj"),
            "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <Version>1.0.0.0</Version>\n  </PropertyGroup>\n</Project>\n",
        )
        .unwrap();
        let next = next_in(dir.path()).expect("four-part MSBuild version must parse");
        assert_eq!(next, "1.1.0.0");
    }

    /// #136 T136-10: `version` graduates a prerelease current version read from `package.json`.
    #[test]
    #[serial]
    fn version_graduates_a_prerelease_package_json() {
        let dir = TempDir::new().unwrap();
        let changelogs = dir.path().join(".changelogs");
        std::fs::create_dir_all(&changelogs).unwrap();
        let config = Config {
            version_files: vec!["package.json".into()],
            ..Config::default()
        };
        std::fs::write(
            changelogs.join("config.yml"),
            serde_yaml::to_string(&config).unwrap(),
        )
        .unwrap();
        std::fs::write(
            changelogs.join("entry.yml"),
            "title: x\ntype: feat\nbump: minor\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("package.json"),
            "{\"name\":\"x\",\"version\":\"1.0.0-rc.1\"}\n",
        )
        .unwrap();
        let next = next_in(dir.path()).expect("a prerelease current version must parse");
        assert_eq!(next, "1.0.0");
    }
}
