//! The rules `logcraft check` enforces. Pure: no I/O, no git.

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};

use crate::config::{cwd_relative, Config, CHANGELOGS_DIR};
use crate::entry::{
    configured_default_bump, is_known_type, known_types, non_blank, BumpLevel, Entry,
};
use crate::git::{ChangeStatus, RangeChanges};

/// One reason a pending entry file fails `check`. `code` is the JSON contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    Unparseable {
        message: String,
    },
    WrongExtension,
    MisnamedConfig,
    EmptyTitle,
    MissingAuthor,
    UnknownType {
        found: String,
        known: Vec<String>,
    },
    BumpBelowDefault {
        entry_type: String,
        bump: BumpLevel,
        default: BumpLevel,
    },
}

impl Problem {
    pub fn code(&self) -> &'static str {
        match self {
            Problem::Unparseable { .. } => "unparseable",
            Problem::WrongExtension => "wrong_extension",
            Problem::MisnamedConfig => "",
            Problem::EmptyTitle => "empty_title",
            Problem::MissingAuthor => "missing_author",
            Problem::UnknownType { .. } => "unknown_type",
            Problem::BumpBelowDefault { .. } => "bump_below_default",
        }
    }

    pub fn message(&self) -> String {
        match self {
            Problem::Unparseable { message } => format!("not a valid entry: {message}"),
            Problem::WrongExtension => {
                "uses the .yaml extension; logcraft only reads .yml, so rename the file".into()
            }
            Problem::MisnamedConfig => String::new(),
            Problem::EmptyTitle => "title is empty".into(),
            Problem::MissingAuthor => {
                "author is missing and require_author is true in .changelogs/config.yml".into()
            }
            Problem::UnknownType { found, known } => format!(
                "unknown type `{found}`; define it under `type_definitions` or use one of: {}",
                known.join(", ")
            ),
            Problem::BumpBelowDefault {
                entry_type,
                bump,
                default,
            } => format!(
                "bump `{bump}` is lower than the default `{default}` for type `{entry_type}`"
            ),
        }
    }
}

/// Problems with one parsed entry. Parsing and file-name problems come from the scan.
pub fn entry_problems(entry: &Entry, config: &Config) -> Vec<Problem> {
    let mut problems = vec![];
    if entry.title.trim().is_empty() {
        problems.push(Problem::EmptyTitle);
    }
    if config.require_author && entry.author.is_none() {
        problems.push(Problem::MissingAuthor);
    }
    if !is_known_type(&entry.entry_type, config) {
        problems.push(Problem::UnknownType {
            found: entry.entry_type.to_string(),
            known: known_types(config),
        });
    }
    if let Some(default) = configured_default_bump(&entry.entry_type, config) {
        if entry.bump < default {
            problems.push(Problem::BumpBelowDefault {
                entry_type: entry.entry_type.to_string(),
                bump: entry.bump.clone(),
                default,
            });
        }
    }
    problems
}

/// `entry_required.paths` compiled. `*` stays within one directory, `**` crosses them.
pub struct PathPolicy {
    set: GlobSet,
    empty: bool,
}

impl PathPolicy {
    /// Err names the offending pattern: invalid glob, absolute, or containing `..`.
    pub fn new(patterns: &[String]) -> Result<Self, String> {
        let mut builder = GlobSetBuilder::new();
        for pattern in patterns {
            let invalid = |reason: String| {
                format!(
                    "invalid entry_required.paths pattern `{}`: {reason}",
                    pattern.trim()
                )
            };
            let pattern = cwd_relative(pattern).map_err(&invalid)?;
            let glob = GlobBuilder::new(pattern)
                .literal_separator(true)
                .build()
                .map_err(|err| invalid(err.kind().to_string()))?;
            builder.add(glob);
        }
        let set = builder
            .build()
            .map_err(|err| format!("invalid entry_required.paths: {err}"))?;
        Ok(Self {
            set,
            empty: patterns.is_empty(),
        })
    }

    pub fn is_empty(&self) -> bool {
        self.empty
    }

    /// `path` is CWD-relative with forward slashes. Never true under `.changelogs/`.
    pub fn matches(&self, path: &str) -> bool {
        !is_in_changelogs_dir(path) && self.set.is_match(path)
    }
}

fn is_in_changelogs_dir(path: &str) -> bool {
    path.strip_prefix(CHANGELOGS_DIR)
        .is_some_and(|rest| rest.starts_with('/'))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    Trailer,
    AllowMissing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Requirement {
    /// No `--base`, so the diff was not looked at.
    NotEvaluated,
    NotRequired,
    Satisfied,
    Skipped(SkipReason),
    Missing {
        matched: Vec<String>,
    },
}

/// Whether the changes in `changes` need an entry and have one.
///
/// Precedence: nothing matched, an added entry, a `Changelog: skip` trailer,
/// `--allow-missing`, then missing.
pub fn requirement(
    policy: &PathPolicy,
    changes: &RangeChanges,
    allow_missing: bool,
) -> Requirement {
    if policy.is_empty() {
        return Requirement::NotRequired;
    }
    let matched: Vec<String> = changes
        .paths
        .iter()
        .filter(|change| policy.matches(&change.path))
        .map(|change| change.path.clone())
        .collect();
    if matched.is_empty() {
        return Requirement::NotRequired;
    }
    let entry_added = changes
        .paths
        .iter()
        .any(|change| change.status == ChangeStatus::Added && is_entry_file(&change.path));
    if entry_added {
        Requirement::Satisfied
    } else if changes.skip_trailer {
        Requirement::Skipped(SkipReason::Trailer)
    } else if allow_missing {
        Requirement::Skipped(SkipReason::AllowMissing)
    } else {
        Requirement::Missing { matched }
    }
}

/// `.changelogs/<name>.yml`, not `config.yml` and not hidden.
fn is_entry_file(path: &str) -> bool {
    path.strip_prefix(CHANGELOGS_DIR)
        .and_then(|rest| rest.strip_prefix('/'))
        .is_some_and(|name| {
            !name.contains('/')
                && !name.starts_with('.')
                && name != "config.yml"
                && name.ends_with(".yml")
        })
}

/// The `gen` command that adds an entry without a terminal, invoked as `prefix`.
///
/// Names `--author` only when `gen` would otherwise fail: `require_author` with no
/// `default_author`.
pub fn gen_command(prefix: &str, config: &Config) -> String {
    let mut command = format!(
        "{prefix} gen --title \"<what changed for users>\" --type <{}>",
        known_types(config).join("|")
    );
    let has_default_author = config
        .default_author
        .as_deref()
        .and_then(non_blank)
        .is_some();
    if config.require_author && !has_default_author {
        command.push_str(" --author \"<NAME>\"");
    }
    command
}

/// The command that adds the missing entry.
pub fn remedy(config: &Config) -> String {
    gen_command("logcraft", config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, TypeDef};
    use crate::entry::{BumpLevel, Entry, EntryType};
    use crate::git::{ChangeStatus, ChangedPath, RangeChanges};

    fn entry(entry_type: EntryType, bump: BumpLevel) -> Entry {
        Entry {
            title: "Do the thing".into(),
            entry_type,
            bump,
            author: Some("alex".into()),
            issue_ref: None,
        }
    }

    fn with_type(config: &mut Config, id: &str, bump: Option<BumpLevel>) {
        config.type_definitions.insert(
            id.into(),
            TypeDef {
                heading: None,
                bump,
                order: None,
            },
        );
    }

    fn policy(patterns: &[&str]) -> PathPolicy {
        let patterns: Vec<String> = patterns.iter().map(|p| p.to_string()).collect();
        PathPolicy::new(&patterns).unwrap()
    }

    fn changed(path: &str, status: ChangeStatus) -> ChangedPath {
        ChangedPath {
            path: path.into(),
            status,
        }
    }

    fn range(paths: Vec<ChangedPath>, skip_trailer: bool) -> RangeChanges {
        RangeChanges {
            paths,
            skip_trailer,
        }
    }

    /// T2
    #[test]
    fn blank_title_is_a_problem() {
        let mut e = entry(EntryType::Fix, BumpLevel::Patch);
        e.title = "   ".into();
        assert_eq!(
            entry_problems(&e, &Config::default()),
            vec![Problem::EmptyTitle]
        );
    }

    #[test]
    fn valid_entry_has_no_problems() {
        let e = entry(EntryType::Feat, BumpLevel::Minor);
        assert!(entry_problems(&e, &Config::default()).is_empty());
    }

    /// T3
    #[test]
    fn missing_author_is_a_problem_only_when_required() {
        let mut e = entry(EntryType::Fix, BumpLevel::Patch);
        e.author = None;

        assert!(entry_problems(&e, &Config::default()).is_empty());

        let config = Config {
            require_author: true,
            ..Config::default()
        };
        assert_eq!(entry_problems(&e, &config), vec![Problem::MissingAuthor]);
    }

    /// T4
    #[test]
    fn unknown_type_lists_builtin_and_defined_types() {
        let mut config = Config::default();
        with_type(&mut config, "security", None);
        let e = entry(EntryType::Custom("feet".into()), BumpLevel::Patch);

        let problems = entry_problems(&e, &config);

        assert_eq!(problems.len(), 1);
        assert_eq!(problems[0].code(), "unknown_type");
        let message = problems[0].message();
        assert!(message.contains("`feet`"), "got: {message}");
        assert!(message.contains("feat"), "got: {message}");
        assert!(message.contains("security"), "got: {message}");
    }

    #[test]
    fn capitalised_builtin_is_an_unknown_type() {
        let e = entry(EntryType::Custom("Feat".into()), BumpLevel::Minor);
        let problems = entry_problems(&e, &Config::default());
        assert_eq!(problems.len(), 1);
        assert_eq!(problems[0].code(), "unknown_type");
    }

    /// T5
    #[test]
    fn defined_custom_type_without_bump_accepts_any_bump() {
        let mut config = Config::default();
        with_type(&mut config, "security", None);
        for bump in [BumpLevel::Patch, BumpLevel::Minor, BumpLevel::Major] {
            let e = entry(EntryType::Custom("security".into()), bump);
            assert!(entry_problems(&e, &config).is_empty());
        }
    }

    /// T6
    #[test]
    fn bump_below_the_type_default_is_a_problem() {
        let config = Config::default();

        let low = entry(EntryType::Breaking, BumpLevel::Patch);
        assert_eq!(
            entry_problems(&low, &config),
            vec![Problem::BumpBelowDefault {
                entry_type: "breaking".into(),
                bump: BumpLevel::Patch,
                default: BumpLevel::Major,
            }]
        );

        let equal = entry(EntryType::Breaking, BumpLevel::Major);
        assert!(entry_problems(&equal, &config).is_empty());

        let higher = entry(EntryType::Fix, BumpLevel::Minor);
        assert!(entry_problems(&higher, &config).is_empty());
    }

    /// T6
    #[test]
    fn bump_floor_follows_a_redefined_default() {
        let mut config = Config::default();
        with_type(&mut config, "breaking", Some(BumpLevel::Minor));

        let minor = entry(EntryType::Breaking, BumpLevel::Minor);
        assert!(entry_problems(&minor, &config).is_empty());

        let patch = entry(EntryType::Breaking, BumpLevel::Patch);
        assert_eq!(entry_problems(&patch, &config).len(), 1);
    }

    #[test]
    fn bump_floor_applies_to_a_custom_type_with_a_configured_bump() {
        let mut config = Config::default();
        with_type(&mut config, "perf", Some(BumpLevel::Minor));
        let e = entry(EntryType::Custom("perf".into()), BumpLevel::Patch);
        assert_eq!(entry_problems(&e, &config)[0].code(), "bump_below_default");
    }

    #[test]
    fn problem_codes_are_stable() {
        let codes = [
            (
                Problem::Unparseable {
                    message: "x".into(),
                },
                "unparseable",
            ),
            (Problem::MisnamedConfig, "misnamed_config"),
            (Problem::EmptyTitle, "empty_title"),
            (Problem::MissingAuthor, "missing_author"),
        ];
        for (problem, code) in codes {
            assert_eq!(problem.code(), code);
            assert!(!problem.message().is_empty());
        }
    }

    /// T16
    #[test]
    fn glob_semantics_keep_star_in_one_directory() {
        let p = policy(&["src/*.rs", "Cargo.toml", "lib/**"]);
        assert!(p.matches("src/main.rs"));
        assert!(!p.matches("src/nested/main.rs"));
        assert!(p.matches("Cargo.toml"));
        assert!(!p.matches("crates/x/Cargo.toml"));
        assert!(p.matches("lib/a.rs"));
        assert!(p.matches("lib/a/b/c.rs"));
        assert!(!p.matches("docs/readme.md"));
    }

    #[test]
    fn double_star_crosses_directories() {
        let p = policy(&["src/**"]);
        assert!(p.matches("src/main.rs"));
        assert!(p.matches("src/a/b/c.rs"));
        assert!(!p.matches("tests/src/main.rs"));
    }

    /// T17
    #[test]
    fn paths_under_changelogs_never_match() {
        let p = policy(&["**", ".changelogs/**", "*/*.yml"]);
        assert!(!p.matches(".changelogs/config.yml"));
        assert!(!p.matches(".changelogs/20260101-x.yml"));
        assert!(p.matches("src/main.rs"));
    }

    #[test]
    fn empty_policy_matches_nothing() {
        let p = policy(&[]);
        assert!(p.is_empty());
        assert!(!p.matches("src/main.rs"));
    }

    /// T18
    #[test]
    fn invalid_absolute_and_parent_patterns_are_rejected_by_name() {
        for pattern in ["src/[", "/etc/**", "../x/**", "src/../x/**", "  "] {
            let err = PathPolicy::new(&[pattern.to_string()])
                .err()
                .unwrap_or_else(|| panic!("{pattern:?} must be rejected"));
            assert!(err.contains(pattern.trim()), "got: {err}");
            assert!(err.contains("entry_required.paths"), "got: {err}");
        }
    }

    #[test]
    fn no_requirement_when_nothing_matches_or_nothing_is_configured() {
        let changes = range(
            vec![changed(".github/ci.yml", ChangeStatus::Modified)],
            false,
        );
        assert_eq!(
            requirement(&policy(&["src/**"]), &changes, false),
            Requirement::NotRequired
        );
        let changes = range(vec![changed("src/a.rs", ChangeStatus::Modified)], false);
        assert_eq!(
            requirement(&policy(&[]), &changes, false),
            Requirement::NotRequired
        );
        assert_eq!(
            requirement(&policy(&["src/**"]), &RangeChanges::default(), false),
            Requirement::NotRequired
        );
    }

    #[test]
    fn missing_lists_every_matched_path_including_deletes() {
        let changes = range(
            vec![
                changed("src/a.rs", ChangeStatus::Deleted),
                changed("lib/a.rs", ChangeStatus::Added),
                changed("README.md", ChangeStatus::Modified),
            ],
            false,
        );
        assert_eq!(
            requirement(&policy(&["src/**", "lib/**"]), &changes, false),
            Requirement::Missing {
                matched: vec!["src/a.rs".into(), "lib/a.rs".into()]
            }
        );
    }

    #[test]
    fn only_an_added_entry_file_satisfies_the_requirement() {
        let p = policy(&["src/**"]);
        let src = changed("src/a.rs", ChangeStatus::Modified);

        let added = range(
            vec![
                src.clone(),
                changed(".changelogs/20260101-x.yml", ChangeStatus::Added),
            ],
            false,
        );
        assert_eq!(requirement(&p, &added, false), Requirement::Satisfied);

        for not_an_entry in [
            changed(".changelogs/20260101-x.yml", ChangeStatus::Modified),
            changed(".changelogs/20260101-x.yml", ChangeStatus::Deleted),
            changed(".changelogs/config.yml", ChangeStatus::Added),
            changed(".changelogs/.gitkeep", ChangeStatus::Added),
            changed(".changelogs/config.yaml", ChangeStatus::Added),
            changed(".changelogs/sub/x.yml", ChangeStatus::Added),
            changed("docs/x.yml", ChangeStatus::Added),
        ] {
            let changes = range(vec![src.clone(), not_an_entry.clone()], false);
            assert!(
                matches!(
                    requirement(&p, &changes, false),
                    Requirement::Missing { .. }
                ),
                "{not_an_entry:?} must not satisfy the rule"
            );
        }
    }

    /// T10: a `.yaml` entry counts the same as a `.yml` one.
    #[test]
    fn an_added_yaml_entry_satisfies_the_requirement() {
        let changes = range(
            vec![
                changed("src/a.rs", ChangeStatus::Modified),
                changed(".changelogs/20260101-x.yaml", ChangeStatus::Added),
            ],
            false,
        );
        assert_eq!(
            requirement(&policy(&["src/**"]), &changes, false),
            Requirement::Satisfied
        );
    }

    #[test]
    fn requirement_precedence_is_entry_then_trailer_then_flag() {
        let p = policy(&["src/**"]);
        let src = changed("src/a.rs", ChangeStatus::Modified);
        let entry = changed(".changelogs/x.yml", ChangeStatus::Added);

        let both = range(vec![src.clone(), entry], true);
        assert_eq!(requirement(&p, &both, true), Requirement::Satisfied);

        let trailer = range(vec![src.clone()], true);
        assert_eq!(
            requirement(&p, &trailer, true),
            Requirement::Skipped(SkipReason::Trailer)
        );

        let plain = range(vec![src], false);
        assert_eq!(
            requirement(&p, &plain, true),
            Requirement::Skipped(SkipReason::AllowMissing)
        );
    }

    #[test]
    fn remedy_names_gen_and_every_known_type() {
        let mut config = Config::default();
        assert_eq!(
            remedy(&config),
            "logcraft gen --title \"<what changed for users>\" --type <feat|fix|breaking|chore|docs>"
        );
        with_type(&mut config, "security", None);
        assert!(remedy(&config).ends_with("|docs|security>"));
    }
}
