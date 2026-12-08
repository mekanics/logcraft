use std::path::PathBuf;

use crate::config::Config;
use crate::entry::{BumpLevel, Entry};
use crate::error::ChangelogError;
use crate::semver::{resolve_bump, PreId, PreTag, Version};
use crate::version_file::VersionFiles;

/// Where the current version was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CurrentSource {
    /// The first listed version file.
    File(PathBuf),
    /// `current_version` in `.changelogs/config.yml`.
    Config,
}

/// Names the source as a user would: the version file's path, or the config file.
impl std::fmt::Display for CurrentSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CurrentSource::File(path) => write!(f, "{}", path.display()),
            CurrentSource::Config => f.write_str(".changelogs/config.yml"),
        }
    }
}

/// thiserror reads a field named `source` as the error's cause, so
/// `ChangelogError::CarriedOnStable { source }` needs this impl to compile.
/// Nothing in logcraft walks error sources.
impl std::error::Error for CurrentSource {}

/// Current version, the bump from the pending and carried entries, and the version those produce.
pub struct NextRelease {
    pub current: Option<Version>,
    /// Where `current` was read. `None` iff `current` is.
    // Only tests read it until `status` reports it (#137).
    #[allow(dead_code)]
    pub source: Option<CurrentSource>,
    /// `None` iff pending and carried entries are both empty.
    pub bump: Option<BumpLevel>,
    /// `Some` iff `current` and `bump` are both `Some`.
    pub next: Option<Version>,
}

/// Resolve the next release from the version source, the pending entries, and the
/// carried entries in `.changelogs/prerelease/`.
///
/// An unparseable current version is an error. No pending or carried entries yields
/// `bump: None` and `next: None` rather than `resolve_bump`'s patch default.
///
/// The bump `L` is the highest over pending and carried entries, and `T = C.bump(L)`.
/// Without `pre`, the next version is `T`. With `pre = ID`, it is `T-ID.k`, where `k`
/// continues the counter of a current `T-ID.n` and is 1 otherwise.
///
/// Errors, in order: `pre` with no pending entries is `NoEntries` (a prerelease ships
/// something new); carried entries on a stable current version are `CarriedOnStable`;
/// a computed prerelease at or below the current version is `NotNewer`.
pub fn next_release(
    config: &Config,
    files: &VersionFiles,
    entries: &[Entry],
    carried: &[Entry],
    pre: Option<&PreTag>,
) -> Result<NextRelease, ChangelogError> {
    if pre.is_some() && entries.is_empty() {
        return Err(ChangelogError::NoEntries);
    }
    // ADR-004: the first listed version file wins; the config value is read
    // only when no version files are listed.
    let (current, source) = match files.current_version()? {
        Some(version) => (
            Some(version),
            files.paths().first().cloned().map(CurrentSource::File),
        ),
        None => match config.current_version.as_deref() {
            Some(value) => (
                Some(files.parse_version(value)?),
                Some(CurrentSource::Config),
            ),
            None => (None, None),
        },
    };
    // `resolve_bump` returns Patch for an empty slice. Callers must not see that
    // as a real bump: nothing pending or carried means there is no next version.
    let bump = if entries.is_empty() && carried.is_empty() {
        None
    } else {
        let all: Vec<Entry> = entries.iter().chain(carried).cloned().collect();
        Some(resolve_bump(&all))
    };
    if let (false, Some(version), Some(source)) = (carried.is_empty(), &current, &source) {
        if !version.is_prerelease() {
            return Err(ChangelogError::CarriedOnStable {
                count: carried.len(),
                current: version.to_string(),
                source: source.clone(),
            });
        }
    }
    let next = match (&current, &bump) {
        (Some(version), Some(level)) => {
            let target = version.bump(level);
            match pre {
                Some(tag) => Some(prerelease_of(version, target, tag)?),
                None => Some(target),
            }
        }
        _ => None,
    };
    Ok(NextRelease {
        current,
        source,
        bump,
        next,
    })
}

/// `target-ID.k`: `k` is one past the current counter when the current version is
/// `target-ID.n` on the same base, and 1 otherwise. Refuses a result that is not newer.
fn prerelease_of(
    current: &Version,
    target: Version,
    tag: &PreTag,
) -> Result<Version, ChangelogError> {
    let same_base = (current.major, current.minor, current.patch, current.build)
        == (target.major, target.minor, target.patch, target.build);
    let counter = match current.pre.as_slice() {
        [PreId::Alpha(id), PreId::Num(n)] if same_base && id == tag.as_str() => {
            n.checked_add(1).ok_or_else(|| {
                ChangelogError::InvalidVersion(format!(
                    "{current}: the {id} counter cannot go past {n}"
                ))
            })?
        }
        _ => 1,
    };
    let next = Version {
        pre: vec![PreId::Alpha(tag.as_str().to_string()), PreId::Num(counter)],
        ..target
    };
    if next <= *current {
        return Err(ChangelogError::NotNewer {
            next: next.to_string(),
            current: current.to_string(),
        });
    }
    Ok(next)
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
        let release = next_release(&config, &files, &[], &[], None).unwrap();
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
        let release = next_release(&config, &files, &entries, &[], None).unwrap();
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
        let release = next_release(&config, &files, &entries, &[], None).unwrap();
        assert_eq!(release.current.unwrap().to_string(), "2.0.0");
        assert_eq!(release.next.unwrap().to_string(), "2.1.0");
    }

    fn entry(bump: BumpLevel) -> Entry {
        let entry_type = match bump {
            BumpLevel::Major => crate::entry::EntryType::Breaking,
            BumpLevel::Minor => crate::entry::EntryType::Feat,
            BumpLevel::Patch => crate::entry::EntryType::Fix,
        };
        Entry {
            title: "A change".into(),
            entry_type,
            bump,
            author: None,
            issue_ref: None,
        }
    }

    fn config_at(current: &str) -> Config {
        Config {
            current_version: Some(current.into()),
            ..Config::default()
        }
    }

    fn pre(id: &str) -> PreTag {
        id.parse().unwrap()
    }

    /// Run the rule with `current_version` in the config and no version files.
    fn release_from_config(
        current: &str,
        pending: &[Entry],
        carried: &[Entry],
        tag: Option<&str>,
    ) -> Result<NextRelease, ChangelogError> {
        let files = VersionFiles::open(&[]).unwrap();
        let tag = tag.map(pre);
        next_release(&config_at(current), &files, pending, carried, tag.as_ref())
    }

    /// #137 T137-2: the next-version table, including the rc counter resetting when the base
    /// changes (`0.10.0-rc.2` + breaking is `1.0.0-rc.1`, not `1.0.0-rc.3`).
    #[test]
    fn next_release_follows_the_prerelease_table() {
        let cases = [
            ("0.9.0", BumpLevel::Minor, Some("rc"), "0.10.0-rc.1"),
            ("0.10.0-rc.1", BumpLevel::Minor, Some("rc"), "0.10.0-rc.2"),
            ("0.10.0-rc.2", BumpLevel::Major, Some("rc"), "1.0.0-rc.1"),
            ("1.0.0-beta.3", BumpLevel::Major, Some("rc"), "1.0.0-rc.1"),
            (
                "1.0.0-alpha",
                BumpLevel::Major,
                Some("alpha"),
                "1.0.0-alpha.1",
            ),
            ("1.0.0-rc.2", BumpLevel::Major, None, "1.0.0"),
        ];
        for (current, bump, tag, expected) in cases {
            let release = release_from_config(current, &[entry(bump.clone())], &[], tag)
                .unwrap_or_else(|e| panic!("{current} + {bump:?} --pre {tag:?}: {e}"));
            assert_eq!(
                release.next.unwrap().to_string(),
                expected,
                "{current} + {bump:?} --pre {tag:?}"
            );
            assert_eq!(release.source, Some(CurrentSource::Config));
        }
    }

    /// #137 T137-2: an identifier that sorts below the current prerelease is refused.
    #[test]
    fn next_release_refuses_a_prerelease_that_is_not_newer() {
        let err = release_from_config("1.0.0-rc.1", &[entry(BumpLevel::Major)], &[], Some("beta"))
            .err()
            .expect("1.0.0-beta.1 is older than 1.0.0-rc.1");
        match err {
            ChangelogError::NotNewer { next, current } => {
                assert_eq!(next, "1.0.0-beta.1");
                assert_eq!(current, "1.0.0-rc.1");
            }
            other => panic!("expected NotNewer, got {other:?}"),
        }
    }

    /// #137: carried entries count toward the bump, so a breaking change shipped in an rc
    /// keeps the next rc on the major base.
    #[test]
    fn next_release_bumps_over_pending_and_carried_entries() {
        let release = release_from_config(
            "0.10.0-rc.1",
            &[entry(BumpLevel::Patch)],
            &[entry(BumpLevel::Major)],
            Some("rc"),
        )
        .unwrap();
        assert_eq!(release.bump, Some(BumpLevel::Major));
        assert_eq!(release.next.unwrap().to_string(), "1.0.0-rc.1");
    }

    /// #137 T137-3: carried entries alone release the final version without `--pre`.
    #[test]
    fn next_release_with_only_carried_entries_releases_the_final_version() {
        let release =
            release_from_config("1.0.0-rc.2", &[], &[entry(BumpLevel::Minor)], None).unwrap();
        assert_eq!(release.bump, Some(BumpLevel::Minor));
        assert_eq!(release.next.unwrap().to_string(), "1.0.0");
    }

    /// #137 T137-3 (R5): `--pre` with no pending entries is NoEntries, even with carried
    /// entries, so `version --pre` never predicts a release `bundle --pre` refuses.
    #[test]
    fn next_release_with_pre_and_no_pending_entries_is_no_entries() {
        let err = release_from_config("1.0.0-rc.1", &[], &[entry(BumpLevel::Minor)], Some("rc"))
            .err()
            .expect("--pre needs a pending entry");
        assert!(
            matches!(err, ChangelogError::NoEntries),
            "expected NoEntries, got {err:?}"
        );
    }

    /// #137 T137-5: carried entries on a stable config current_version are refused, naming
    /// the config as the source.
    #[test]
    fn next_release_refuses_carried_entries_on_a_stable_config_version() {
        let err = release_from_config(
            "1.0.0",
            &[entry(BumpLevel::Patch)],
            &[entry(BumpLevel::Minor), entry(BumpLevel::Patch)],
            None,
        )
        .err()
        .expect("carried entries need a prerelease current version");
        let message = err.to_string();
        assert!(
            message.starts_with(
                ".changelogs/prerelease/ holds 2 entries but current_version 1.0.0 in .changelogs/config.yml is not a prerelease;"
            ),
            "got: {message}"
        );
        match err {
            ChangelogError::CarriedOnStable {
                count,
                current,
                source,
            } => {
                assert_eq!(count, 2);
                assert_eq!(current, "1.0.0");
                assert_eq!(source, CurrentSource::Config);
            }
            other => panic!("expected CarriedOnStable, got {other:?}"),
        }
    }

    /// #137 T137-4: carried entries on a stable version file are refused, naming the file as
    /// the source, instead of folding the rc entries into a patch release.
    #[test]
    #[serial_test::serial]
    fn next_release_refuses_carried_entries_on_a_stable_version_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let _restore = RestoreDir(std::env::current_dir().unwrap());
        std::env::set_current_dir(dir.path()).unwrap();
        std::fs::write("package.json", r#"{"name":"x","version":"1.0.0"}"#).unwrap();

        let config = Config {
            version_files: vec!["package.json".into()],
            ..Config::default()
        };
        let files = VersionFiles::open(&config.version_files).unwrap();
        let err = next_release(
            &config,
            &files,
            &[entry(BumpLevel::Patch)],
            &[entry(BumpLevel::Minor)],
            None,
        )
        .err()
        .expect("carried entries need a prerelease current version");
        let message = err.to_string();
        assert!(
            message.starts_with(
                ".changelogs/prerelease/ holds 1 entry but the current version 1.0.0 in package.json is not a prerelease;"
            ),
            "got: {message}"
        );
        match err {
            ChangelogError::CarriedOnStable {
                count,
                current,
                source,
            } => {
                assert_eq!(count, 1);
                assert_eq!(current, "1.0.0");
                assert_eq!(source, CurrentSource::File("package.json".into()));
            }
            other => panic!("expected CarriedOnStable, got {other:?}"),
        }
    }

    /// #137: a prerelease counter at u64::MAX on the same base is InvalidVersion, not a panic
    /// or a wrap to 0.
    #[test]
    fn next_release_refuses_a_prerelease_counter_overflow() {
        let current = format!("1.0.0-rc.{}", u64::MAX);
        let err = release_from_config(&current, &[entry(BumpLevel::Minor)], &[], Some("rc"))
            .err()
            .expect("the counter cannot go past u64::MAX");
        assert!(
            matches!(err, ChangelogError::InvalidVersion(_)),
            "expected InvalidVersion, got {err:?}"
        );
    }
}
