use crate::entry::{BumpLevel, Entry};
use crate::error::ChangelogError;

#[derive(Debug, Clone, PartialEq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    /// MSBuild's optional fourth component. `None` for three-part versions.
    pub build: Option<u64>,
}

impl Version {
    /// `allow_build` gates the fourth component. Callers that know the listed
    /// formats go through `VersionFiles::parse_version` instead.
    pub(crate) fn parse(s: &str, allow_build: bool) -> Result<Self, ChangelogError> {
        let input = s.trim();
        let s = input.strip_prefix('v').unwrap_or(input);
        if s.contains('-') || s.contains('+') {
            return Err(ChangelogError::InvalidVersion(format!(
                "{input}: prerelease and build-metadata suffixes are not supported"
            )));
        }
        let parts: Vec<&str> = s.split('.').collect();
        match parts.as_slice() {
            [major, minor, patch] => Ok(Self {
                major: parse_part(major, input)?,
                minor: parse_part(minor, input)?,
                patch: parse_part(patch, input)?,
                build: None,
            }),
            [major, minor, patch, build] if allow_build => Ok(Self {
                major: parse_part(major, input)?,
                minor: parse_part(minor, input)?,
                patch: parse_part(patch, input)?,
                build: Some(parse_part(build, input)?),
            }),
            [_, _, _, _] => Err(ChangelogError::InvalidVersion(format!(
                "{input}: four-part versions are only accepted in MSBuild version files"
            ))),
            _ => Err(ChangelogError::InvalidVersion(input.to_string())),
        }
    }

    pub fn bump(&self, level: &BumpLevel) -> Self {
        let build = self.build.map(|_| 0);
        match level {
            BumpLevel::Major => Self {
                major: self.major + 1,
                minor: 0,
                patch: 0,
                build,
            },
            BumpLevel::Minor => Self {
                major: self.major,
                minor: self.minor + 1,
                patch: 0,
                build,
            },
            BumpLevel::Patch => Self {
                major: self.major,
                minor: self.minor,
                patch: self.patch + 1,
                build,
            },
        }
    }
}

fn parse_part(part: &str, original: &str) -> Result<u64, ChangelogError> {
    part.parse::<u64>()
        .map_err(|_| ChangelogError::InvalidVersion(original.to_string()))
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.build {
            Some(build) => write!(f, "{}.{}.{}.{}", self.major, self.minor, self.patch, build),
            None => write!(f, "{}.{}.{}", self.major, self.minor, self.patch),
        }
    }
}

pub fn resolve_bump(entries: &[Entry]) -> BumpLevel {
    entries
        .iter()
        .map(|e| e.bump.clone())
        .max()
        .unwrap_or(BumpLevel::Patch)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entry::{BumpLevel, Entry, EntryType};

    fn make_entry(bump: BumpLevel) -> Entry {
        Entry {
            title: "test".into(),
            entry_type: EntryType::Feat,
            bump,
            author: Some("test".into()),
            issue_ref: None,
        }
    }

    fn v(major: u64, minor: u64, patch: u64, build: Option<u64>) -> Version {
        Version {
            major,
            minor,
            patch,
            build,
        }
    }

    #[test]
    fn test_resolve_bump_patch_and_minor() {
        let entries = vec![make_entry(BumpLevel::Patch), make_entry(BumpLevel::Minor)];
        assert_eq!(resolve_bump(&entries), BumpLevel::Minor);
    }

    #[test]
    fn test_resolve_bump_minor_and_major() {
        let entries = vec![make_entry(BumpLevel::Minor), make_entry(BumpLevel::Major)];
        assert_eq!(resolve_bump(&entries), BumpLevel::Major);
    }

    #[test]
    fn parse_three_part_leaves_build_none() {
        assert_eq!(Version::parse("1.2.3", false).unwrap(), v(1, 2, 3, None));
        assert_eq!(Version::parse("v1.2.3", true).unwrap(), v(1, 2, 3, None));
    }

    #[test]
    fn parse_four_part_when_allowed() {
        assert_eq!(
            Version::parse("1.2.3.4", true).unwrap(),
            v(1, 2, 3, Some(4))
        );
    }

    #[test]
    fn parse_four_part_rejected_when_not_allowed() {
        let err = Version::parse("1.2.3.4", false).unwrap_err();
        let message = err.to_string();
        assert!(message.contains("1.2.3.4"), "got: {message}");
        assert!(
            message.contains("MSBuild"),
            "error should say four-part is MSBuild-only, got: {message}"
        );
    }

    #[test]
    fn parse_five_part_rejected_either_way() {
        assert!(Version::parse("1.2.3.4.5", false).is_err());
        assert!(Version::parse("1.2.3.4.5", true).is_err());
    }

    #[test]
    fn parse_prerelease_rejected_either_way() {
        for input in ["1.2.0-beta.1", "1.2.3-rc.1"] {
            let err = Version::parse(input, false).unwrap_err();
            let message = err.to_string();
            assert!(
                message.contains(input),
                "error should name {input}, got: {message}"
            );
            assert!(
                message.contains("prerelease"),
                "error should name the suffix, not four-part MSBuild, got: {message}"
            );
            assert!(
                !message.contains("MSBuild"),
                "a prerelease is not a four-part version, got: {message}"
            );
            let allowed = Version::parse(input, true).unwrap_err().to_string();
            assert!(allowed.contains("prerelease"), "got: {allowed}");
        }
    }

    #[test]
    fn parse_rejects_a_non_version() {
        let err = Version::parse("banana", false).unwrap_err();
        assert!(err.to_string().contains("banana"), "got: {err}");
    }

    #[test]
    fn parse_strips_a_single_leading_v() {
        let parsed = Version::parse("v1.2.3", false).unwrap();
        assert_eq!(parsed, v(1, 2, 3, None));
        assert_eq!(parsed.to_string(), "1.2.3");
    }

    #[test]
    fn parse_rejects_more_than_one_leading_v() {
        for input in ["vv1.2.3", "vvv1.2.3"] {
            for allow_build in [false, true] {
                let err = Version::parse(input, allow_build).unwrap_err();
                assert!(
                    matches!(err, ChangelogError::InvalidVersion(_)),
                    "{input} must be InvalidVersion, got: {err:?}"
                );
            }
        }
    }

    #[test]
    fn parse_multiple_leading_v_error_names_the_input() {
        for input in ["vv1.2.3", "vvv1.2.3"] {
            let message = Version::parse(input, false).unwrap_err().to_string();
            assert!(
                message.contains(input),
                "error should name {input}, got: {message}"
            );
        }
    }

    #[test]
    fn display_round_trips_both_shapes() {
        assert_eq!(Version::parse("1.2.3", false).unwrap().to_string(), "1.2.3");
        assert_eq!(
            Version::parse("1.2.3.0", true).unwrap().to_string(),
            "1.2.3.0"
        );
    }

    #[test]
    fn bump_without_build_stays_three_part() {
        let bumped = Version::parse("1.2.3", false)
            .unwrap()
            .bump(&BumpLevel::Patch);
        assert_eq!(bumped, v(1, 2, 4, None));
        assert_eq!(bumped.to_string(), "1.2.4");
    }

    #[test]
    fn bump_resets_build_at_every_level() {
        let start = Version::parse("1.2.3.7", true).unwrap();
        assert_eq!(start.bump(&BumpLevel::Patch), v(1, 2, 4, Some(0)));
        assert_eq!(start.bump(&BumpLevel::Minor), v(1, 3, 0, Some(0)));
        assert_eq!(start.bump(&BumpLevel::Major), v(2, 0, 0, Some(0)));
    }

    #[test]
    fn test_version_bump_minor() {
        let bumped = v(1, 2, 3, None).bump(&BumpLevel::Minor);
        assert_eq!(bumped, v(1, 3, 0, None));
    }

    #[test]
    fn test_version_bump_major() {
        let bumped = v(1, 2, 3, None).bump(&BumpLevel::Major);
        assert_eq!(bumped, v(2, 0, 0, None));
    }
}
