use crate::entry::{BumpLevel, Entry};
use crate::error::ChangelogError;

/// One dot-separated prerelease identifier (semver §9).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PreId {
    Num(u64),
    Alpha(String),
}

/// The identifier `--pre` names, such as `rc`: `^[A-Za-z][0-9A-Za-z-]*$`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreTag(String);

impl PreTag {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::str::FromStr for PreTag {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut bytes = s.bytes();
        let valid = bytes.next().is_some_and(|b| b.is_ascii_alphabetic())
            && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if valid {
            Ok(Self(s.to_string()))
        } else {
            Err("--pre must start with a letter and use only letters, digits and hyphens".into())
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    /// MSBuild's optional fourth component. `None` for three-part versions.
    pub build: Option<u64>,
    /// Prerelease identifiers. Empty = stable.
    pub pre: Vec<PreId>,
}

impl Version {
    /// Grammar: `[v]X.Y.Z[.B][-<id>(.<id>)*]`, where each id is
    /// `[0-9A-Za-z-]+`. The prerelease starts at the first `-`.
    ///
    /// `allow_build` gates the fourth component. Callers that know the listed
    /// formats go through `VersionFiles::parse_version` instead.
    pub(crate) fn parse(s: &str, allow_build: bool) -> Result<Self, ChangelogError> {
        let input = s.trim();
        if input.contains('+') {
            return Err(ChangelogError::InvalidVersion(format!(
                "{input}: build metadata (+…) is not supported"
            )));
        }
        let s = input.strip_prefix('v').unwrap_or(input);
        let (core, pre) = match s.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (s, None),
        };
        let parts: Vec<&str> = core.split('.').collect();
        let (major, minor, patch, build) = match parts.as_slice() {
            [major, minor, patch] => (
                parse_part(major, input)?,
                parse_part(minor, input)?,
                parse_part(patch, input)?,
                None,
            ),
            [major, minor, patch, build] if allow_build => (
                parse_part(major, input)?,
                parse_part(minor, input)?,
                parse_part(patch, input)?,
                Some(parse_part(build, input)?),
            ),
            [_, _, _, _] => {
                return Err(ChangelogError::InvalidVersion(format!(
                    "{input}: four-part versions are only accepted in MSBuild version files"
                )))
            }
            _ => return Err(ChangelogError::InvalidVersion(input.to_string())),
        };
        let pre = match pre {
            Some(pre) => pre
                .split('.')
                .map(|id| parse_pre_id(id, input))
                .collect::<Result<_, _>>()?,
            None => Vec::new(),
        };
        Ok(Self {
            major,
            minor,
            patch,
            build,
            pre,
        })
    }

    pub fn is_prerelease(&self) -> bool {
        !self.pre.is_empty()
    }

    /// A prerelease graduates: when every component below `level` is zero, the
    /// bump releases the base version (`1.0.0-rc.1` + minor is `1.0.0`).
    /// Otherwise the bump applies as for a stable version. The result is
    /// always stable.
    pub fn bump(&self, level: &BumpLevel) -> Self {
        let build_is_zero = self.build.unwrap_or(0) == 0;
        let fits = match level {
            BumpLevel::Major => self.minor == 0 && self.patch == 0 && build_is_zero,
            BumpLevel::Minor => self.patch == 0 && build_is_zero,
            BumpLevel::Patch => build_is_zero,
        };
        if self.is_prerelease() && fits {
            return Self {
                pre: Vec::new(),
                ..self.clone()
            };
        }
        let build = self.build.map(|_| 0);
        match level {
            BumpLevel::Major => Self {
                major: self.major + 1,
                minor: 0,
                patch: 0,
                build,
                pre: Vec::new(),
            },
            BumpLevel::Minor => Self {
                major: self.major,
                minor: self.minor + 1,
                patch: 0,
                build,
                pre: Vec::new(),
            },
            BumpLevel::Patch => Self {
                major: self.major,
                minor: self.minor,
                patch: self.patch + 1,
                build,
                pre: Vec::new(),
            },
        }
    }
}

fn parse_part(part: &str, original: &str) -> Result<u64, ChangelogError> {
    part.parse::<u64>()
        .map_err(|_| ChangelogError::InvalidVersion(original.to_string()))
}

/// An all-digit identifier is numeric and may not carry a leading zero
/// (semver §9); anything else from `[0-9A-Za-z-]+` is alphanumeric.
fn parse_pre_id(id: &str, original: &str) -> Result<PreId, ChangelogError> {
    let invalid = || ChangelogError::InvalidVersion(original.to_string());
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err(invalid());
    }
    if id.bytes().all(|b| b.is_ascii_digit()) {
        if id.len() > 1 && id.starts_with('0') {
            return Err(invalid());
        }
        return id.parse::<u64>().map(PreId::Num).map_err(|_| invalid());
    }
    Ok(PreId::Alpha(id.to_string()))
}

impl Ord for PreId {
    /// Semver §11.4: numeric below alphanumeric, numbers by value, the rest
    /// by ASCII bytes.
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        match (self, other) {
            (PreId::Num(a), PreId::Num(b)) => a.cmp(b),
            (PreId::Num(_), PreId::Alpha(_)) => Ordering::Less,
            (PreId::Alpha(_), PreId::Num(_)) => Ordering::Greater,
            (PreId::Alpha(a), PreId::Alpha(b)) => a.as_bytes().cmp(b.as_bytes()),
        }
    }
}

impl PartialOrd for PreId {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl std::fmt::Display for PreId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PreId::Num(n) => write!(f, "{n}"),
            PreId::Alpha(s) => f.write_str(s),
        }
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.build {
            Some(build) => write!(f, "{}.{}.{}.{}", self.major, self.minor, self.patch, build)?,
            None => write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?,
        }
        for (i, id) in self.pre.iter().enumerate() {
            f.write_str(if i == 0 { "-" } else { "." })?;
            write!(f, "{id}")?;
        }
        Ok(())
    }
}

impl Ord for Version {
    /// Semver §11, with `build` compared as an `Option` so `cmp` agrees with
    /// `==`. At equal cores a stable version sorts above any prerelease.
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        (self.major, self.minor, self.patch, self.build)
            .cmp(&(other.major, other.minor, other.patch, other.build))
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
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
            pre: Vec::new(),
        }
    }

    fn alpha(id: &str) -> PreId {
        PreId::Alpha(id.to_string())
    }

    /// #137: `--pre` takes an identifier that starts with a letter, then letters, digits and hyphens.
    #[test]
    fn pre_tag_accepts_a_letter_led_identifier() {
        for input in ["rc", "beta-2", "RC1", "a"] {
            let tag: PreTag = input
                .parse()
                .unwrap_or_else(|e| panic!("{input} must parse: {e}"));
            assert_eq!(tag.as_str(), input);
        }
    }

    /// #137: an identifier that is empty, starts with a digit or hyphen, or holds another
    /// character is refused, so `--pre 1x` cannot produce `1.1.0-1x.1`.
    #[test]
    fn pre_tag_rejects_a_malformed_identifier() {
        for input in ["1x", "r_c", "", "-rc", "rc.1", "r c"] {
            let err = input
                .parse::<PreTag>()
                .expect_err(&format!("{input:?} must be refused"));
            assert_eq!(
                err,
                "--pre must start with a letter and use only letters, digits and hyphens"
            );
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

    /// #136 T136-1: a prerelease parses whether or not a fourth part is allowed.
    #[test]
    fn parse_prerelease_accepted_either_way() {
        let cases = [
            (
                "1.2.0-beta.1",
                (1, 2, 0),
                vec![alpha("beta"), PreId::Num(1)],
            ),
            ("1.2.3-rc.1", (1, 2, 3), vec![alpha("rc"), PreId::Num(1)]),
        ];
        for (input, (major, minor, patch), pre) in cases {
            for allow_build in [false, true] {
                let parsed = Version::parse(input, allow_build)
                    .unwrap_or_else(|e| panic!("{input} (allow_build={allow_build}): {e}"));
                let mut expected = v(major, minor, patch, None);
                expected.pre = pre.clone();
                assert_eq!(parsed, expected, "{input} (allow_build={allow_build})");
            }
        }
    }

    /// #136 T136-2: a prerelease round-trips through parse and Display.
    #[test]
    fn prerelease_round_trips_through_display() {
        let cases = [
            ("1.0.0-rc.1", false, "1.0.0-rc.1"),
            ("v1.0.0-rc.1", false, "1.0.0-rc.1"),
            ("1.0.0-alpha", false, "1.0.0-alpha"),
            ("1.0.0-x-y.1", false, "1.0.0-x-y.1"),
            ("1.0.0-0", false, "1.0.0-0"),
            ("1.0.0.0-rc.1", true, "1.0.0.0-rc.1"),
        ];
        for (input, allow_build, expected) in cases {
            let parsed = Version::parse(input, allow_build)
                .unwrap_or_else(|e| panic!("{input} must parse: {e}"));
            assert_eq!(parsed.to_string(), expected, "{input}");
        }
        let hyphenated = Version::parse("1.0.0-x-y.1", false).unwrap();
        assert_eq!(hyphenated.pre, vec![alpha("x-y"), PreId::Num(1)]);
    }

    /// #136 T136-3: malformed prerelease identifiers are rejected and named.
    #[test]
    fn parse_rejects_malformed_prerelease_identifiers() {
        for input in [
            "1.0.0-rc.01",
            "1.0.0-",
            "1.0.0-rc..1",
            "1.0.0-rc_1",
            "1.0.0-rc.99999999999999999999",
        ] {
            for allow_build in [false, true] {
                let err = Version::parse(input, allow_build).unwrap_err();
                assert!(
                    matches!(err, ChangelogError::InvalidVersion(_)),
                    "{input} must be InvalidVersion, got: {err:?}"
                );
                let message = err.to_string();
                assert!(
                    message.contains(input),
                    "error should name {input}, got: {message}"
                );
            }
        }
    }

    /// #136 T136-4: build metadata is rejected with a message naming it.
    #[test]
    fn parse_rejects_build_metadata() {
        for input in ["1.0.0+sha.1", "1.0.0-rc.1+b"] {
            for allow_build in [false, true] {
                let err = Version::parse(input, allow_build).unwrap_err();
                assert!(
                    matches!(err, ChangelogError::InvalidVersion(_)),
                    "{input} must be InvalidVersion, got: {err:?}"
                );
                let message = err.to_string();
                assert!(message.contains(input), "got: {message}");
                assert!(
                    message.contains("build metadata (+…) is not supported"),
                    "got: {message}"
                );
            }
        }
    }

    /// #136 T136-5: a four-part prerelease is refused as MSBuild-only, not as a bad suffix.
    #[test]
    fn parse_four_part_prerelease_rejected_when_not_allowed() {
        let err = Version::parse("1.0.0.0-rc.1", false).unwrap_err();
        let message = err.to_string();
        assert!(message.contains("1.0.0.0-rc.1"), "got: {message}");
        assert!(
            message.contains("MSBuild"),
            "error should say four-part is MSBuild-only, got: {message}"
        );
    }

    /// #136 T136-6: versions order by semver §11, prereleases below their stable release.
    #[test]
    fn prerelease_ordering_follows_semver() {
        let chain = [
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
            "1.0.0",
        ];
        for pair in chain.windows(2) {
            let lower = Version::parse(pair[0], false).unwrap();
            let higher = Version::parse(pair[1], false).unwrap();
            assert!(lower < higher, "{} < {}", pair[0], pair[1]);
        }
        let four_part = ["1.0.0.0-rc.1", "1.0.0.0", "1.0.0.1-rc.1"];
        for pair in four_part.windows(2) {
            let lower = Version::parse(pair[0], true).unwrap();
            let higher = Version::parse(pair[1], true).unwrap();
            assert!(lower < higher, "{} < {}", pair[0], pair[1]);
        }
    }

    /// #136 T136-7: a bump from a prerelease graduates to its base when the bump fits.
    #[test]
    fn bump_graduates_a_prerelease() {
        let cases = [
            ("1.0.0-rc.1", false, BumpLevel::Major, "1.0.0"),
            ("1.0.0-rc.1", false, BumpLevel::Minor, "1.0.0"),
            ("1.0.0-rc.1", false, BumpLevel::Patch, "1.0.0"),
            ("1.2.0-rc.1", false, BumpLevel::Major, "2.0.0"),
            ("1.2.3-rc.1", false, BumpLevel::Minor, "1.3.0"),
            ("1.0.1.0-rc.1", true, BumpLevel::Patch, "1.0.1.0"),
            ("1.0.1.3-rc.1", true, BumpLevel::Patch, "1.0.2.0"),
        ];
        for (input, allow_build, level, expected) in cases {
            let start = Version::parse(input, allow_build)
                .unwrap_or_else(|e| panic!("{input} must parse: {e}"));
            assert_eq!(
                start.bump(&level).to_string(),
                expected,
                "{input} + {level:?}"
            );
        }
    }

    /// #136 R7: a missing build component sorts below `.0`, so `cmp` agrees with `==`.
    #[test]
    fn three_part_sorts_below_the_same_four_part_with_build_zero() {
        let three = Version::parse("1.0.0", true).unwrap();
        let four = Version::parse("1.0.0.0", true).unwrap();
        assert!(three < four, "1.0.0 < 1.0.0.0");
        assert_ne!(three, four);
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
