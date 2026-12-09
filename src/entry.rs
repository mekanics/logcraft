use chrono::Local;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::check::Problem;
use crate::error::ChangelogError;

/// How far the release version moves for a change.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum BumpLevel {
    Patch,
    Minor,
    Major,
}

impl std::fmt::Display for BumpLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(match self {
            BumpLevel::Patch => "patch",
            BumpLevel::Minor => "minor",
            BumpLevel::Major => "major",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryType {
    Breaking,
    Feat,
    Fix,
    Chore,
    Docs,
    #[serde(untagged)]
    Custom(String),
}

impl EntryType {
    /// Built-in bump for this type. Custom types have none.
    pub fn builtin_bump(&self) -> Option<BumpLevel> {
        match self {
            EntryType::Breaking => Some(BumpLevel::Major),
            EntryType::Feat => Some(BumpLevel::Minor),
            EntryType::Fix | EntryType::Chore | EntryType::Docs => Some(BumpLevel::Patch),
            EntryType::Custom(_) => None,
        }
    }

    pub fn display_heading(&self) -> &str {
        match self {
            EntryType::Breaking => "Breaking Changes",
            EntryType::Feat => "Features",
            EntryType::Fix => "Fixes",
            EntryType::Chore => "Chores",
            EntryType::Docs => "Documentation",
            EntryType::Custom(s) => s.as_str(),
        }
    }

    pub fn sort_order(&self) -> u8 {
        match self {
            EntryType::Breaking => 0,
            EntryType::Feat => 1,
            EntryType::Fix => 2,
            EntryType::Chore => 3,
            EntryType::Docs => 4,
            EntryType::Custom(_) => 99,
        }
    }
}

impl std::fmt::Display for EntryType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // f.pad, not write!, so that width specifiers apply — `logcraft list`
        // aligns its TYPE column with `{:<10}`.
        f.pad(match self {
            EntryType::Breaking => "breaking",
            EntryType::Feat => "feat",
            EntryType::Fix => "fix",
            EntryType::Chore => "chore",
            EntryType::Docs => "docs",
            EntryType::Custom(s) => s.as_str(),
        })
    }
}

/// Trimmed `value` when it contains a non-whitespace character.
pub fn non_blank(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn blank_as_none<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(Option::<String>::deserialize(deserializer)?.and_then(|value| non_blank(&value)))
}

impl std::str::FromStr for EntryType {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s.to_lowercase().as_str() {
            "breaking" => EntryType::Breaking,
            "feat" => EntryType::Feat,
            "fix" => EntryType::Fix,
            "chore" => EntryType::Chore,
            "docs" => EntryType::Docs,
            other => EntryType::Custom(other.to_string()),
        })
    }
}

/// One pending change, stored as a YAML file in `.changelogs/`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(
    test,
    schemars(title = "logcraft changelog entry", deny_unknown_fields)
)]
pub struct Entry {
    /// What changed, written for the people who use the project. Must not be blank.
    #[cfg_attr(test, schemars(regex(pattern = r"\S")))]
    pub title: String,
    /// The entry type: one of the built-in types `breaking`, `feat`, `fix`, `chore`, and
    /// `docs`, or a custom type defined under `type_definitions` in `.changelogs/config.yml`.
    #[serde(rename = "type")]
    #[cfg_attr(test, schemars(with = "String"))]
    pub entry_type: EntryType,
    /// How far the release version moves for this change.
    pub bump: BumpLevel,
    /// Who made the change. A blank value counts as no author.
    #[serde(
        default,
        deserialize_with = "blank_as_none",
        skip_serializing_if = "Option::is_none"
    )]
    pub author: Option<String>,
    /// The issue the change belongs to, such as `"#93"` or `PROJ-101`.
    pub issue_ref: Option<String>,
}

/// What one file in `.changelogs/` turned out to be.
#[derive(Debug)]
pub enum Scanned {
    Entry(Entry),
    /// The serde message for a file that is not a valid entry.
    Unparseable(String),
    /// `.changelogs/config.yaml`: logcraft reads only `config.yml`, so this config is ignored.
    MisnamedConfig,
}

#[derive(Debug)]
pub struct ScannedEntry {
    pub path: PathBuf,
    pub scanned: Scanned,
}

/// The config file name logcraft would read if it had the `.yml` extension.
const MISNAMED_CONFIG: &str = "config.yaml";

/// A file name in `.changelogs/` that holds an entry: not hidden, not `config.yml`/`config.yaml`,
/// extension `.yml` or `.yaml`. The one definition `scan_entries` and the entry requirement share.
pub fn is_entry_file_name(name: &str) -> bool {
    !name.starts_with('.')
        && name != "config.yml"
        && name != MISNAMED_CONFIG
        && matches!(
            Path::new(name).extension().and_then(|e| e.to_str()),
            Some("yml" | "yaml")
        )
}

/// Every candidate entry file in `dir`, sorted by path, with nothing skipped or warned about.
/// Candidates are the files `is_entry_file_name` accepts, plus a misnamed `config.yaml`.
pub fn scan_entries(dir: &Path) -> Result<Vec<ScannedEntry>, ChangelogError> {
    if !dir.exists() {
        return Ok(vec![]);
    }
    let mut scanned = vec![];
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            continue;
        }
        // Lossy, not `to_str`: a name that is not UTF-8 must still be judged by its extension.
        let filename = path
            .file_name()
            .map(|n| n.to_string_lossy())
            .unwrap_or_default();
        let result = if filename == MISNAMED_CONFIG {
            Scanned::MisnamedConfig
        } else if is_entry_file_name(&filename) {
            // Follows symlinks. A FIFO, socket or device is never opened: reading a FIFO
            // with no writer blocks forever, so it fails closed as unreadable (ADR-016).
            // When `metadata` fails, as for a dangling symlink, the read below reports it.
            if std::fs::metadata(&path).is_ok_and(|meta| !meta.is_file()) {
                Scanned::Unparseable("not a regular file".into())
            } else {
                let content = std::fs::read_to_string(&path)?;
                match serde_yaml::from_str::<Entry>(&content) {
                    Ok(entry) => Scanned::Entry(entry),
                    Err(err) => Scanned::Unparseable(err.to_string()),
                }
            }
        } else {
            continue;
        };
        scanned.push(ScannedEntry {
            path,
            scanned: result,
        });
    }
    scanned.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(scanned)
}

/// Built-in type ids, then the keys of `type_definitions`, without duplicates.
pub fn known_types(config: &crate::config::Config) -> Vec<String> {
    let mut types: Vec<String> = ["feat", "fix", "breaking", "chore", "docs"]
        .into_iter()
        .map(String::from)
        .collect();
    for id in config.type_definitions.keys() {
        if !types.contains(id) {
            types.push(id.clone());
        }
    }
    types
}

/// True for a built-in type or one defined under `type_definitions`.
pub fn is_known_type(entry_type: &EntryType, config: &crate::config::Config) -> bool {
    known_types(config).contains(&entry_type.to_string())
}

/// Every pending entry, or `UnreadableEntries` naming every file that is not one.
///
/// Commands that act on pending entries fail closed: a file they cannot read is never
/// left out of a release. Reasons use `check`'s wording, so both describe a file alike.
pub fn load_entries(dir: &Path) -> Result<Vec<(PathBuf, Entry)>, ChangelogError> {
    let mut entries = vec![];
    let mut unreadable = vec![];
    for scanned in scan_entries(dir)? {
        let problem = match scanned.scanned {
            Scanned::Entry(entry) => {
                entries.push((scanned.path, entry));
                continue;
            }
            Scanned::Unparseable(message) => Problem::Unparseable { message },
            Scanned::MisnamedConfig => Problem::MisnamedConfig,
        };
        unreadable.push((scanned.path, problem.message()));
    }
    if unreadable.is_empty() {
        Ok(entries)
    } else {
        Err(ChangelogError::UnreadableEntries(unreadable))
    }
}

/// Where entries shipped in a prerelease wait for the final release.
pub const PRERELEASE_DIR: &str = ".changelogs/prerelease";

/// Why a `.changelogs/prerelease` that exists cannot hold carried entries, after its path.
pub const PRERELEASE_DIR_NOT_REAL: &str = "must be a real directory, not a symbolic link or a \
     file; replace it with a directory, then run this again";

/// #137 R4: true when `.changelogs/prerelease` exists and is a symlink, a file, or anything
/// else that is not a real directory. Git tracks a symlink, not the entries behind it, so a
/// release commit would miss their moves and deletes.
pub fn prerelease_dir_is_not_real() -> std::io::Result<bool> {
    match std::fs::symlink_metadata(PRERELEASE_DIR) {
        Ok(meta) => Ok(!meta.is_dir()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(err) => Err(err),
    }
}

/// Refuses a `.changelogs/prerelease` that exists but is not a real directory. An absent
/// one is fine.
pub fn ensure_prerelease_dir_is_real() -> Result<(), ChangelogError> {
    if prerelease_dir_is_not_real()? {
        return Err(ChangelogError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("{PRERELEASE_DIR} {PRERELEASE_DIR_NOT_REAL}"),
        )));
    }
    Ok(())
}

/// Every carried entry. A missing directory is empty; one that is not a real directory is
/// refused. Same fail-closed parsing as `load_entries` (ADR-016).
pub fn load_carried_entries() -> Result<Vec<(PathBuf, Entry)>, ChangelogError> {
    ensure_prerelease_dir_is_real()?;
    load_entries(Path::new(PRERELEASE_DIR))
}

pub fn save_entry(dir: &Path, entry: &Entry) -> Result<PathBuf, ChangelogError> {
    std::fs::create_dir_all(dir)?;
    let filename = generate_filename(entry);
    let path = dir.join(&filename);
    let content = crate::schema::header_line(crate::schema::ENTRY_SCHEMA_URL)
        + &serde_yaml::to_string(entry)?;
    std::fs::write(&path, content)?;
    Ok(path)
}

pub fn generate_filename(entry: &Entry) -> String {
    let timestamp = Local::now().format("%Y%m%d%H%M%S").to_string();

    let issue_part = entry
        .issue_ref
        .as_deref()
        .map(|r| r.trim_start_matches('#').replace('/', "-"));

    let slug: String = entry
        .title
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let slug = if slug.len() > 40 {
        slug[..40].trim_end_matches('-').to_string()
    } else {
        slug
    };

    match issue_part {
        Some(issue) => format!("{}-{}-{}.yml", timestamp, issue, slug),
        None => format!("{}-{}.yml", timestamp, slug),
    }
}

// --- Config-aware resolver functions ---

/// Resolve the CHANGELOG section heading for an entry type.
/// Priority: type_definitions[id].heading → built-in display_heading() → raw type string
pub fn resolve_heading<'a>(
    entry_type: &'a EntryType,
    config: &'a crate::config::Config,
) -> std::borrow::Cow<'a, str> {
    let type_str = entry_type.to_string();
    if let Some(def) = config.type_definitions.get(&type_str) {
        if let Some(ref h) = def.heading {
            return std::borrow::Cow::Borrowed(h.as_str());
        }
    }
    std::borrow::Cow::Borrowed(entry_type.display_heading())
}

/// Configured bump for a type, if one exists.
/// Priority: `type_definitions[id].bump` → `builtin_bump()` → `None`.
pub fn configured_default_bump(
    entry_type: &EntryType,
    config: &crate::config::Config,
) -> Option<BumpLevel> {
    let type_str = entry_type.to_string();
    if let Some(def) = config.type_definitions.get(&type_str) {
        if let Some(bump) = def.bump.clone() {
            return Some(bump);
        }
    }
    entry_type.builtin_bump()
}

/// Resolve the default bump level for the gen prompt pre-selection.
/// Priority: `configured_default_bump` → `Patch`.
pub fn resolve_default_bump(entry_type: &EntryType, config: &crate::config::Config) -> BumpLevel {
    configured_default_bump(entry_type, config).unwrap_or(BumpLevel::Patch)
}

/// Resolve the sort order for CHANGELOG section ordering.
/// Priority: type_definitions[id].order → built-in sort_order() → 99
pub fn resolve_order(entry_type: &EntryType, config: &crate::config::Config) -> i32 {
    let type_str = entry_type.to_string();
    if let Some(def) = config.type_definitions.get(&type_str) {
        if let Some(o) = def.order {
            return o;
        }
    }
    entry_type.sort_order() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #98: a blank author loads as no author.
    #[test]
    fn empty_author_yaml_loads_as_none() {
        let yaml = "title: Title\ntype: fix\nbump: patch\nauthor: ''\n";
        let entry: Entry = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(entry.author, None);
    }

    fn write_files(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::TempDir::new().unwrap();
        for (name, content) in files {
            std::fs::write(dir.path().join(name), content).unwrap();
        }
        dir
    }

    const VALID: &str = "title: Fix it\ntype: fix\nbump: patch\n";

    /// T1: every file that is not an entry fails the load, named in path order with its reason.
    #[test]
    fn load_entries_fails_naming_every_unreadable_file() {
        let dir = write_files(&[
            ("a-valid.yml", VALID),
            ("b-broken.yml", "title: [unclosed\n"),
            ("c-broken.yaml", "title: x\ntype: fix\n"),
            ("config.yaml", "version_files: []\n"),
        ]);
        let unreadable = match load_entries(dir.path()) {
            Err(ChangelogError::UnreadableEntries(unreadable)) => unreadable,
            other => panic!("expected UnreadableEntries, got {other:?}"),
        };
        let names: Vec<_> = unreadable
            .iter()
            .map(|(path, _)| path.file_name().unwrap().to_str().unwrap().to_string())
            .collect();
        assert_eq!(names, vec!["b-broken.yml", "c-broken.yaml", "config.yaml"]);
        for (path, reason) in &unreadable[..2] {
            assert!(
                reason.starts_with("not a valid entry: "),
                "{path:?}: {reason}"
            );
        }
        assert_eq!(
            unreadable[2].1,
            "logcraft reads .changelogs/config.yml, so this file is ignored; rename it to config.yml"
        );
    }

    /// T2: `.yml` and `.yaml` entries both load; hidden files, `config.yml`, and other
    /// extensions never do.
    #[test]
    fn load_entries_reads_yml_and_yaml_and_ignores_non_entry_files() {
        let dir = write_files(&[
            ("a.yml", VALID),
            ("b.yaml", VALID),
            (".hidden.yml", VALID),
            ("config.yml", "version_files: []\n"),
            ("notes.md", "hello"),
        ]);
        let loaded = load_entries(dir.path()).unwrap();
        let names: Vec<_> = loaded
            .iter()
            .map(|(path, _)| path.file_name().unwrap().to_str().unwrap().to_string())
            .collect();
        assert_eq!(names, vec!["a.yml", "b.yaml"]);
    }

    #[test]
    fn load_entries_of_a_missing_dir_is_empty() {
        let dir = tempfile::TempDir::new().unwrap();
        assert!(load_entries(&dir.path().join("nope")).unwrap().is_empty());
    }

    /// A file name that is not UTF-8 still loads: dropping it would release without the entry.
    #[cfg(unix)]
    #[test]
    fn load_entries_reads_an_entry_whose_file_name_is_not_utf8() {
        use std::os::unix::ffi::OsStrExt;
        let dir = write_files(&[("a.yml", VALID)]);
        let name = std::ffi::OsStr::from_bytes(b"\xff-b.yml");
        std::fs::write(
            dir.path().join(name),
            "title: Break it\ntype: breaking\nbump: major\n",
        )
        .unwrap();
        let titles: Vec<_> = load_entries(dir.path())
            .unwrap()
            .into_iter()
            .map(|(_, entry)| entry.title)
            .collect();
        assert_eq!(titles, vec!["Fix it", "Break it"]);
    }

    /// T2: `.yaml` files parse like `.yml`; only a misnamed `config.yaml` is flagged.
    #[test]
    fn scan_entries_parses_yaml_and_reports_misnamed_config() {
        let dir = write_files(&[
            ("a.yml", VALID),
            ("b.yml", "title: x\n"),
            ("c.yaml", VALID),
            ("config.yaml", "version_files: []\n"),
            (".keep", ""),
            ("config.yml", "version_files: []\n"),
        ]);
        let scanned = scan_entries(dir.path()).unwrap();
        let names: Vec<_> = scanned
            .iter()
            .map(|s| s.path.file_name().unwrap().to_str().unwrap().to_string())
            .collect();
        assert_eq!(names, vec!["a.yml", "b.yml", "c.yaml", "config.yaml"]);
        assert!(matches!(scanned[0].scanned, Scanned::Entry(_)));
        match &scanned[1].scanned {
            Scanned::Unparseable(message) => {
                assert!(message.contains("missing field"), "got: {message}")
            }
            other => panic!("expected Unparseable, got {other:?}"),
        }
        assert!(matches!(scanned[2].scanned, Scanned::Entry(_)));
        assert!(matches!(scanned[3].scanned, Scanned::MisnamedConfig));
    }

    /// ADR-016: a FIFO entry is reported as unreadable without being opened, because a read
    /// would block forever with no writer. A symlink to a regular entry still parses.
    #[cfg(unix)]
    #[test]
    fn scan_entries_refuses_a_fifo_and_follows_a_symlink_to_a_regular_entry() {
        let dir = write_files(&[("target.txt", VALID)]);
        std::os::unix::fs::symlink("target.txt", dir.path().join("b-link.yml")).unwrap();
        let fifo = dir.path().join("a-fifo.yml");
        match std::process::Command::new("mkfifo").arg(&fifo).status() {
            Ok(status) if status.success() => {}
            other => {
                eprintln!("skipped: mkfifo is unavailable ({other:?})");
                return;
            }
        }

        // A regression blocks on the FIFO, so scan on a thread and give up after 10 s.
        let scan_dir = dir.path().to_path_buf();
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send(scan_entries(&scan_dir).map_err(|err| err.to_string()));
        });
        let scanned = receiver
            .recv_timeout(std::time::Duration::from_secs(10))
            .expect("scan_entries blocked on the FIFO")
            .unwrap();

        let names: Vec<_> = scanned
            .iter()
            .map(|s| s.path.file_name().unwrap().to_str().unwrap().to_string())
            .collect();
        assert_eq!(names, vec!["a-fifo.yml", "b-link.yml"]);
        match &scanned[0].scanned {
            Scanned::Unparseable(message) => assert_eq!(message, "not a regular file"),
            other => panic!("expected Unparseable, got {other:?}"),
        }
        match &scanned[1].scanned {
            Scanned::Entry(entry) => assert_eq!(entry.title, "Fix it"),
            other => panic!("expected Entry, got {other:?}"),
        }
    }

    /// T10: the one definition of an entry file name that scanning and `check --base` share.
    #[test]
    fn is_entry_file_name_accepts_yml_and_yaml_entries_only() {
        for name in [
            "20260101-x.yml",
            "20260101-x.yaml",
            "a.b.yml",
            "config.yml.yaml",
        ] {
            assert!(is_entry_file_name(name), "{name} must be an entry file");
        }
        for name in [
            "config.yml",
            "config.yaml",
            ".hidden.yml",
            ".hidden.yaml",
            ".gitkeep",
            "notes.md",
            "x.YML",
            "x.Yaml",
            "x.yml.bak",
            "yml",
            "",
        ] {
            assert!(
                !is_entry_file_name(name),
                "{name:?} must not be an entry file"
            );
        }
    }

    #[test]
    fn known_types_lists_builtins_then_definitions_without_duplicates() {
        let mut config = crate::config::Config::default();
        assert_eq!(
            known_types(&config),
            vec!["feat", "fix", "breaking", "chore", "docs"]
        );
        for id in ["security", "feat"] {
            config
                .type_definitions
                .insert(id.into(), crate::config::TypeDef::default());
        }
        assert_eq!(
            known_types(&config),
            vec!["feat", "fix", "breaking", "chore", "docs", "security"]
        );
    }

    #[test]
    fn is_known_type_accepts_builtins_and_defined_customs_only() {
        let mut config = crate::config::Config::default();
        config
            .type_definitions
            .insert("security".into(), crate::config::TypeDef::default());
        assert!(is_known_type(&EntryType::Docs, &config));
        assert!(is_known_type(
            &EntryType::Custom("security".into()),
            &config
        ));
        assert!(!is_known_type(&EntryType::Custom("feet".into()), &config));
    }

    #[test]
    fn test_generate_filename_with_issue_ref() {
        let entry = Entry {
            title: "Add dark mode support".into(),
            entry_type: EntryType::Feat,
            bump: BumpLevel::Minor,
            author: Some("alex".into()),
            issue_ref: Some("#123".into()),
        };
        let filename = generate_filename(&entry);
        let re = regex::Regex::new(r"^\d{14}-123-add-dark-mode-support\.yml$").unwrap();
        assert!(
            re.is_match(&filename),
            "filename '{}' did not match pattern",
            filename
        );
    }

    #[test]
    fn test_entry_type_display_honours_width_for_table_alignment() {
        assert_eq!(format!("{:<10}|", EntryType::Feat), "feat      |");
        assert_eq!(
            format!("{:<10}|", EntryType::Custom("perf".into())),
            "perf      |"
        );
        // Unpadded formatting must be unchanged — resolvers key off this string.
        assert_eq!(EntryType::Breaking.to_string(), "breaking");
    }

    #[test]
    fn test_unknown_custom_type_falls_back_to_raw_name() {
        let config = crate::config::Config::default();
        let et = EntryType::Custom("refactor".into());
        let heading = resolve_heading(&et, &config);
        assert_eq!(heading, "refactor");
    }

    #[test]
    fn test_resolve_default_bump_from_type_definitions() {
        let mut config = crate::config::Config::default();
        config.type_definitions.insert(
            "perf".into(),
            crate::config::TypeDef {
                heading: None,
                bump: Some(BumpLevel::Minor),
                order: None,
            },
        );
        let et = EntryType::Custom("perf".into());
        assert_eq!(resolve_default_bump(&et, &config), BumpLevel::Minor);
    }

    #[test]
    fn test_config_without_type_definitions_is_backward_compatible() {
        let config = crate::config::Config::default();
        assert!(config.type_definitions.is_empty());
        assert_eq!(resolve_heading(&EntryType::Feat, &config), "Features");
        assert_eq!(
            resolve_default_bump(&EntryType::Feat, &config),
            BumpLevel::Minor
        );
        assert_eq!(resolve_order(&EntryType::Chore, &config), 3);
    }
}
