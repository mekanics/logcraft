use std::path::PathBuf;

use thiserror::Error;

use crate::format::counted;
use crate::release::CurrentSource;

/// A `gen` flag the invocation left unset. Declaration order is the CLI order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Flag {
    Title,
    Type,
    Bump,
    Author,
}

/// Every flag `gen` could not prompt for, because `stream` is not a terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingFlags {
    pub stream: &'static str,
    pub flags: Vec<(Flag, String)>,
}

impl std::fmt::Display for MissingFlags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut flags = self.flags.clone();
        flags.sort_by_key(|(flag, _)| *flag);
        let names = flags
            .iter()
            .map(|(flag, _)| flag.cli_name())
            .collect::<Vec<_>>()
            .join(", ");
        let hints = flags
            .iter()
            .map(|(_, hint)| hint.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        write!(
            f,
            "missing {names} ({stream} is not a terminal, so logcraft cannot prompt). Re-run with {hints}.",
            stream = self.stream,
        )
    }
}

impl Flag {
    fn cli_name(self) -> &'static str {
        match self {
            Flag::Title => "--title",
            Flag::Type => "--type",
            Flag::Bump => "--bump",
            Flag::Author => "--author",
        }
    }
}

#[derive(Debug, Error)]
pub enum ChangelogError {
    #[error("No .changelogs/config.yml found. Run `logcraft init` first.")]
    #[allow(dead_code)]
    ConfigNotFound,

    #[error("Invalid version string: {0}")]
    InvalidVersion(String),

    #[error("No unreleased entries found in .changelogs")]
    NoEntries,

    #[error("Git error: {0}")]
    Git(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("YAML parse error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Invalid changelog_path: {0}")]
    InvalidChangelogPath(String),

    #[error("Invalid version file: {0}")]
    InvalidVersionFile(String),

    /// A prerelease bound for a format that spells prereleases differently (#138 removes this).
    #[error("{path}: prerelease versions are not supported in this format yet")]
    PrereleaseFormat { path: String },

    #[error("{0}")]
    MissingFlags(MissingFlags),

    /// `check` found problems; the report is already on stdout. `summarized` is true when
    /// that report ends with its own summary line (the text format), so stderr stays empty.
    #[error("check failed: {}", counted(*.problems, "problem", "problems"))]
    CheckFailed { problems: usize, summarized: bool },

    /// `check` could not decide, so it must not pass.
    #[error("cannot check: {0}")]
    CannotCheck(String),

    /// Files in `.changelogs/` that are not entries. Commands that read pending entries refuse to run.
    #[error("{}", unreadable_entries_message(.0))]
    UnreadableEntries(Vec<(PathBuf, String)>),

    /// Carried entries wait for a final release, but the current version is already stable.
    #[error("{}", carried_on_stable_message(*.count, .current, .origin))]
    CarriedOnStable {
        count: usize,
        current: String,
        /// Where the stable current version was read.
        origin: CurrentSource,
    },

    /// A bundle would move an entry onto a file of the same name: a prerelease a pending
    /// entry onto a carried one in `.changelogs/prerelease/`, a final `--keep` a carried
    /// entry onto a pending one in `.changelogs/`. `dir` is the directory moved into.
    #[error("{to} already exists; cannot move {from} into {dir}/")]
    MoveTargetExists {
        from: String,
        to: String,
        dir: String,
    },

    /// A computed prerelease would not sort above the current version.
    #[error("{next} would not be newer than {current}; use a later identifier or bundle the final release")]
    NotNewer { next: String, current: String },
}

fn carried_on_stable_message(count: usize, current: &str, origin: &CurrentSource) -> String {
    let entries = counted(count, "entry", "entries");
    match origin {
        CurrentSource::File(path) => format!(
            ".changelogs/prerelease/ holds {entries} but the current version {current} in {} \
             is not a prerelease; bundle the final release explicitly or move the entries back to \
             .changelogs/",
            path.display()
        ),
        CurrentSource::Config => format!(
            ".changelogs/prerelease/ holds {entries} but current_version {current} in \
             .changelogs/config.yml is not a prerelease; set it to the last prerelease you bundled, \
             bundle the final release explicitly, or move the entries back to .changelogs/"
        ),
    }
}

/// The count, one `  <path>: <reason>` line per file, and the remedy. No trailing newline.
fn unreadable_entries_message(files: &[(PathBuf, String)]) -> String {
    let (noun, pronoun) = if files.len() == 1 {
        ("entry file", "it")
    } else {
        ("entry files", "them")
    };
    let mut lines = vec![format!("{} {noun} cannot be read:", files.len())];
    lines.extend(
        files
            .iter()
            .map(|(path, reason)| format!("  {}: {reason}", path.display())),
    );
    lines.push(format!(
        "Fix or delete {pronoun}, then run this again. `logcraft check` lists every problem."
    ));
    lines.join("\n")
}

impl ChangelogError {
    /// True when the command already told the user on stdout, so `main` prints no `Error:` line.
    pub fn already_reported(&self) -> bool {
        matches!(
            self,
            ChangelogError::CheckFailed {
                summarized: true,
                ..
            }
        )
    }

    /// 2 when the invocation was incomplete or `check` could not decide, 1 for every other failure.
    pub fn exit_code(&self) -> i32 {
        match self {
            ChangelogError::MissingFlags(_) | ChangelogError::CannotCheck(_) => 2,
            _ => 1,
        }
    }
}
