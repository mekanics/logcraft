use std::path::Path;

use crate::config::{load_config, CHANGELOGS_DIR};
use crate::entry::load_entries;
use crate::error::ChangelogError;
use crate::semver::{resolve_bump, Version};
use crate::version_file::VersionFiles;

pub fn run() -> Result<(), ChangelogError> {
    let config = load_config()?;
    let entries = load_entries(Path::new(CHANGELOGS_DIR))?;
    let entry_list: Vec<_> = entries.into_iter().map(|(_, e)| e).collect();

    let bump = resolve_bump(&entry_list);

    let files = VersionFiles::open(&config.version_files)?;
    let current_version = files
        .current()
        .map(str::to_string)
        .or_else(|| config.current_version.clone())
        .ok_or_else(|| ChangelogError::InvalidVersion("No current version found. Set current_version in .changelogs/config.yml or add version_files.".into()))?;

    let ver = Version::parse(&current_version)?;
    let next = ver.bump(&bump);

    // Print ONLY the version string (CI-friendly)
    println!("{}", next);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use serial_test::serial;
    use tempfile::TempDir;

    fn run_in(dir: &std::path::Path) -> Result<(), ChangelogError> {
        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(dir).unwrap();
        let result = run();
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
        let err = run_in(dir.path()).expect_err("unknown version file must fail");
        assert!(err.to_string().contains("version file"), "got: {err}");
    }
}
