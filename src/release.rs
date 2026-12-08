use crate::config::Config;
use crate::entry::{BumpLevel, Entry};
use crate::error::ChangelogError;
use crate::semver::{resolve_bump, Version};
use crate::version_file::VersionFiles;

/// Current version, the bump from the pending entries, and the version those two produce.
pub struct NextRelease {
    pub current: Option<Version>,
    /// `None` iff there are no pending entries.
    pub bump: Option<BumpLevel>,
    /// `Some` iff `current` and `bump` are both `Some`.
    pub next: Option<Version>,
}

/// Resolve the next release from the version source and the pending entries.
///
/// An unparseable current version is an error. No pending entries yields
/// `bump: None` and `next: None` rather than `resolve_bump`'s patch default.
pub fn next_release(
    config: &Config,
    files: &VersionFiles,
    entries: &[Entry],
) -> Result<NextRelease, ChangelogError> {
    // ADR-004: the first listed version file wins; the config value is read
    // only when no version files are listed.
    let current = match files.current_version()? {
        Some(version) => Some(version),
        None => config
            .current_version
            .as_deref()
            .map(|source| files.parse_version(source))
            .transpose()?,
    };
    // `resolve_bump` returns Patch for an empty slice. Callers must not see that
    // as a real bump: nothing pending means there is no next version.
    let bump = if entries.is_empty() {
        None
    } else {
        Some(resolve_bump(entries))
    };
    let next = match (&current, &bump) {
        (Some(version), Some(level)) => Some(version.bump(level)),
        _ => None,
    };
    Ok(NextRelease {
        current,
        bump,
        next,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #99 T16: no pending entries means no bump and no next version, even when the current version parses.
    #[test]
    fn next_release_with_no_pending_entries_has_no_bump() {
        let config = Config {
            current_version: Some("1.2.3".into()),
            ..Config::default()
        };
        let files = VersionFiles::open(&[]).unwrap();
        let release = next_release(&config, &files, &[]).unwrap();
        assert_eq!(release.current.unwrap().to_string(), "1.2.3");
        assert_eq!(release.bump, None);
        assert_eq!(release.next, None);
    }

    /// #136 T136-8: a prerelease current version is read, and the next release graduates it.
    #[test]
    fn next_release_graduates_a_prerelease_current_version() {
        let config = Config {
            current_version: Some("1.0.0-rc.1".into()),
            ..Config::default()
        };
        let files = VersionFiles::open(&[]).unwrap();
        let entries = [Entry {
            title: "Add a feature".into(),
            entry_type: crate::entry::EntryType::Feat,
            bump: BumpLevel::Minor,
            author: None,
            issue_ref: None,
        }];
        let release = next_release(&config, &files, &entries).unwrap();
        assert_eq!(release.current.unwrap().to_string(), "1.0.0-rc.1");
        assert_eq!(release.bump, Some(BumpLevel::Minor));
        assert_eq!(release.next.unwrap().to_string(), "1.0.0");
    }

    /// Restores the previous CWD on drop, so a failing test does not strand the next one
    /// in a deleted directory.
    struct RestoreDir(std::path::PathBuf);

    impl Drop for RestoreDir {
        fn drop(&mut self) {
            let _ = std::env::set_current_dir(&self.0);
        }
    }

    /// #136 G1: the first listed version file wins over a stale config current_version (ADR-004).
    #[test]
    #[serial_test::serial]
    fn next_release_prefers_the_version_file_over_config_current_version() {
        let dir = tempfile::TempDir::new().unwrap();
        let _restore = RestoreDir(std::env::current_dir().unwrap());
        std::env::set_current_dir(dir.path()).unwrap();
        std::fs::write("package.json", r#"{"name":"x","version":"2.0.0"}"#).unwrap();

        let config = Config {
            current_version: Some("1.0.0".into()),
            version_files: vec!["package.json".into()],
            ..Config::default()
        };
        let files = VersionFiles::open(&config.version_files).unwrap();
        let entries = [Entry {
            title: "Add a feature".into(),
            entry_type: crate::entry::EntryType::Feat,
            bump: BumpLevel::Minor,
            author: None,
            issue_ref: None,
        }];
        let release = next_release(&config, &files, &entries).unwrap();
        assert_eq!(release.current.unwrap().to_string(), "2.0.0");
        assert_eq!(release.next.unwrap().to_string(), "2.1.0");
    }
}
