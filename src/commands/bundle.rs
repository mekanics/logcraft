use chrono::Local;
use std::path::{Path, PathBuf};

use super::OutputFormat;
use crate::config::{load_config, Config, CHANGELOGS_DIR};
use crate::entry::{
    ensure_prerelease_dir_is_real, load_carried_entries, load_entries, Entry, PRERELEASE_DIR,
};
use crate::error::ChangelogError;
use crate::format::{
    compose_changelog, group_entries, has_file_heading, render_markdown, to_json, BundleOutput,
    EntryView, FILE_HEADING,
};
use crate::git;
use crate::release::next_release;
use crate::semver::{PreTag, Version};
use crate::version_file::{Rendered, VersionFiles};

pub struct BundleArgs {
    pub version: Option<String>,
    pub pre: Option<PreTag>,
    pub dry_run: bool,
    pub keep: bool,
    pub format: OutputFormat,
}

/// Everything one bundle will do, decided before the first write (R4).
struct BundlePlan {
    version: Version,
    /// The entries the new section lists, each with whether it was carried.
    listed: Vec<(PathBuf, Entry, bool /* carried */)>,
    /// Pending entries a prerelease moves into `.changelogs/prerelease/`, or, with `--keep`,
    /// carried entries a final release moves back to `.changelogs/`. Empty for a
    /// prerelease with `--keep` and for a final release without it.
    moves: Vec<(PathBuf, PathBuf)>,
    /// Entries a final release deletes. Empty with `--keep`.
    deletes: Vec<PathBuf>,
    /// A final release removes `.changelogs/prerelease/` once the deletes or the moves back
    /// leave it empty.
    remove_prerelease_dir: bool,
    images: Rendered,
}

impl BundlePlan {
    fn is_prerelease(&self) -> bool {
        self.version.is_prerelease()
    }

    /// Every path the bundle writes, moves or deletes: the paths a release commit stages.
    fn touch_set(&self, changelog_path: &str, version_files: &[PathBuf]) -> Vec<PathBuf> {
        let mut touch = vec![PathBuf::from(changelog_path)];
        touch.extend(version_files.iter().cloned());
        for (from, to) in &self.moves {
            touch.push(from.clone());
            touch.push(to.clone());
        }
        touch.extend(self.deletes.iter().cloned());
        touch
    }
}

pub fn run(args: BundleArgs) -> Result<(), ChangelogError> {
    let config = load_config()?;
    let changelog_path = config.changelog_path()?;
    // #137 R4: before any carried entry is read or anything written. Git tracks a symlink,
    // not the entries behind it, so a release commit would miss their moves and deletes.
    ensure_prerelease_dir_is_real()?;
    // #137 R4: before anything under `.changelogs/` or a version file is read, since a
    // misplaced file there would otherwise surface as an unreadable entry or a missing file.
    ensure_writes_outside_prerelease_dir(changelog_path, &config.version_files)?;

    // No entries wins over a missing or unparseable version file. R5: a prerelease ships
    // something new, so `--pre` with nothing pending fails before `.changelogs/prerelease/`
    // is read.
    let pending = load_entries(Path::new(CHANGELOGS_DIR))?;
    if pending.is_empty() && (args.pre.is_some() || load_carried_entries()?.is_empty()) {
        return Err(ChangelogError::NoEntries);
    }

    let files = VersionFiles::open(&config.version_files)?;
    let plan = plan(&args, &config, &files)?;
    let version = plan.version.to_string();
    let date = Local::now().format("%Y-%m-%d").to_string();

    // JSON is a report. It writes nothing and prints nothing after the payload,
    // with or without --dry-run or --keep.
    if args.format == OutputFormat::Json {
        let entries = plan
            .listed
            .iter()
            .map(|(path, entry, carried)| {
                let view = EntryView::new(path, entry, &config);
                if *carried {
                    view.carried()
                } else {
                    view
                }
            })
            .collect();
        println!(
            "{}",
            to_json(&BundleOutput {
                version,
                date,
                entries,
            })?
        );
        return Ok(());
    }

    let entry_list: Vec<Entry> = plan.listed.iter().map(|(_, e, _)| e.clone()).collect();
    let groups = group_entries(&entry_list, &config);
    let refs: Vec<_> = groups
        .iter()
        .map(|(t, e)| (t.clone(), e.to_vec()))
        .collect();
    let output_text = render_markdown(&version, &date, &refs, &config);

    let will_commit = !args.dry_run && config.commit;
    let touch = plan.touch_set(changelog_path, files.paths());
    if will_commit {
        git::ensure_ready_to_commit(&touch)?;
    }

    // Dry-run: show what would happen without making changes
    if args.dry_run {
        let existing = read_existing_changelog(changelog_path)?;
        if !has_file_heading(&existing) {
            print!("{FILE_HEADING}\n\n");
        }
        println!("{}", output_text);
        for path in files.paths() {
            println!("[dry-run] Would update {} to {version}", path.display());
        }
        if !plan.moves.is_empty() {
            if plan.is_prerelease() {
                println!(
                    "\n[dry-run] Would move {} entry file(s) to {PRERELEASE_DIR}/",
                    plan.moves.len()
                );
            } else {
                println!(
                    "\n[dry-run] Would move {} carried entry file(s) back to {CHANGELOGS_DIR}/",
                    plan.moves.len()
                );
            }
            for (from, _) in &plan.moves {
                println!("  {}", from.display());
            }
        }
        if !plan.deletes.is_empty() {
            println!(
                "\n[dry-run] Would delete {} entry file(s):",
                plan.deletes.len()
            );
            for path in &plan.deletes {
                println!("  {}", path.display());
            }
        }
        if config.commit {
            println!("[dry-run] Would commit: chore: release {version}");
        }
        println!("\n[dry-run] No files were changed.");
        return Ok(());
    }

    let is_prerelease = plan.is_prerelease();
    let listed = plan.listed.len();
    let BundlePlan {
        moves,
        deletes,
        remove_prerelease_dir,
        images,
        ..
    } = plan;

    // Write to the changelog file. JSON returned above, so this path is text only.
    prepend_to_changelog(changelog_path, &output_text)?;
    println!("Updated {}", changelog_path);
    images.apply()?;
    for path in files.paths() {
        println!("Updated {}", path.display());
    }

    if args.keep {
        println!("Kept {listed} entry file(s) (--keep flag set)");
        // A final release moves carried entries back, so they stay unreleased.
        if !moves.is_empty() {
            for (from, to) in &moves {
                std::fs::rename(from, to)?;
            }
            if remove_prerelease_dir && is_empty_dir(Path::new(PRERELEASE_DIR))? {
                std::fs::remove_dir(PRERELEASE_DIR)?;
            }
            println!(
                "Moved {} carried entry file(s) back to {CHANGELOGS_DIR}/",
                moves.len()
            );
        }
    } else if is_prerelease {
        std::fs::create_dir_all(PRERELEASE_DIR)?;
        for (from, to) in &moves {
            std::fs::rename(from, to)?;
        }
        println!("Moved {} entry file(s) to {PRERELEASE_DIR}/", moves.len());
    } else {
        for path in &deletes {
            std::fs::remove_file(path)?;
        }
        if remove_prerelease_dir && is_empty_dir(Path::new(PRERELEASE_DIR))? {
            std::fs::remove_dir(PRERELEASE_DIR)?;
        }
        println!(
            "Deleted {} entry file(s) from {CHANGELOGS_DIR}/",
            deletes.len()
        );
    }

    // R1: with no version files, nothing else records the release for the next bundle.
    if config.version_files.is_empty() {
        println!("Set current_version: \"{version}\" in .changelogs/config.yml");
    }

    if will_commit {
        let message = format!("chore: release {version}");
        git::commit_paths(&touch, &message)?;
        println!("Committed {message}");
    }

    Ok(())
}

/// Decide the version, the listed entries and every file change, and refuse anything that
/// would fail part-way, before the first write.
fn plan(
    args: &BundleArgs,
    config: &Config,
    files: &VersionFiles,
) -> Result<BundlePlan, ChangelogError> {
    let pending = load_entries(Path::new(CHANGELOGS_DIR))?;
    if args.pre.is_some() && pending.is_empty() {
        return Err(ChangelogError::NoEntries);
    }
    let carried = load_carried_entries()?;
    if pending.is_empty() && carried.is_empty() {
        return Err(ChangelogError::NoEntries);
    }

    let version = match &args.version {
        // Written as given: an explicit version skips `next_release`, so it is the escape
        // hatch when carried entries sit on a stable current version.
        Some(s) => files.parse_version(s)?,
        None => {
            let entries: Vec<Entry> = pending.iter().map(|(_, e)| e.clone()).collect();
            let carried: Vec<Entry> = carried.iter().map(|(_, e)| e.clone()).collect();
            // Pending or carried entries exist, so `next` is `None` only when there is no
            // current version.
            next_release(config, files, &entries, &carried, args.pre.as_ref())?
                .next
                .ok_or_else(|| {
                    ChangelogError::InvalidVersion(
                        "No current version found. Use `logcraft bundle <VERSION>` or set current_version in .changelogs/config.yml.".into(),
                    )
                })?
        }
    };

    let is_prerelease = version.is_prerelease();
    // A prerelease ships pending entries only; carried ones already shipped.
    if is_prerelease && pending.is_empty() {
        return Err(ChangelogError::NoEntries);
    }

    let changelog_path = config.changelog_path()?;
    let changelog = resolved(Path::new(changelog_path))?;
    let version_files = files
        .paths()
        .iter()
        .map(|p| Ok((p, resolved(p)?)))
        .collect::<Result<Vec<_>, std::io::Error>>()?;
    ensure_outputs_are_not_entries(&changelog, changelog_path, &version_files, &pending)?;

    let images = files.render(&version)?;

    let mut moves = Vec::new();
    let mut deletes = Vec::new();
    let mut remove_prerelease_dir = false;
    let direction = if is_prerelease {
        Direction::Carry
    } else {
        Direction::Back
    };
    let listed: Vec<(PathBuf, Entry, bool)> = if is_prerelease {
        if !args.keep {
            for (from, _) in &pending {
                moves.push(planned_move(
                    from,
                    direction,
                    &changelog,
                    changelog_path,
                    &version_files,
                )?);
            }
        }
        pending.into_iter().map(|(p, e)| (p, e, false)).collect()
    } else {
        if args.keep {
            // `--keep` keeps every listed entry unreleased, so the next bundle releases
            // them again. A carried entry left in `.changelogs/prerelease/` on a stable
            // version would block it, so each moves back to `.changelogs/`.
            for (from, _) in &carried {
                moves.push(planned_move(
                    from,
                    direction,
                    &changelog,
                    changelog_path,
                    &version_files,
                )?);
            }
            remove_prerelease_dir = !moves.is_empty();
        } else {
            // E22: an empty directory is no carried entries, and it is removed too; `run`
            // keeps a directory that still holds a non-entry file. `run` has refused
            // anything at the path that is not a real directory.
            remove_prerelease_dir = Path::new(PRERELEASE_DIR).is_dir();
            deletes.extend(carried.iter().map(|(p, _)| p.clone()));
            deletes.extend(pending.iter().map(|(p, _)| p.clone()));
        }
        carried
            .into_iter()
            .map(|(p, e)| (p, e, true))
            .chain(pending.into_iter().map(|(p, e)| (p, e, false)))
            .collect()
    };

    // #137 R4: `git add` refuses an ignored destination, but only after the changelog and
    // version files were written and the entries moved.
    let will_commit = config.commit && !args.dry_run && args.format != OutputFormat::Json;
    if will_commit && !moves.is_empty() {
        let destinations: Vec<PathBuf> = moves.iter().map(|(_, to)| to.clone()).collect();
        if let Some(ignored) = git::first_ignored(&destinations)? {
            return Err(ChangelogError::Git(format!(
                "{} is ignored by git; remove the ignore rule for {}/ or set commit: false",
                ignored.display(),
                direction.dir()
            )));
        }
    }

    // The move check already names both paths when a destination needs this directory.
    // Without moves, a changelog here would still block every future bundle.
    if changelog == resolved(Path::new(PRERELEASE_DIR))? {
        return Err(ChangelogError::InvalidChangelogPath(format!(
            "{changelog_path}: must not replace the directory where carried entries live"
        )));
    }

    Ok(BundlePlan {
        version,
        listed,
        moves,
        deletes,
        remove_prerelease_dir,
        images,
    })
}

/// #137 R4: everything `bundle` writes must stay out of `.changelogs/prerelease/`, compared
/// by where the paths resolve, whether or not the directory exists. A file there is read
/// back as a carried entry, so the release succeeds and the next `check` or `bundle` fails.
fn ensure_writes_outside_prerelease_dir(
    changelog_path: &str,
    version_files: &[String],
) -> Result<(), ChangelogError> {
    let prerelease_dir = resolved(Path::new(PRERELEASE_DIR))?;
    let inside = |path: &Path| -> std::io::Result<bool> {
        let location = resolved(path)?;
        Ok(location != prerelease_dir && location.starts_with(&prerelease_dir))
    };
    let reason = format!("must not be inside {PRERELEASE_DIR}/, where carried entries live");
    if inside(Path::new(changelog_path))? {
        return Err(ChangelogError::InvalidChangelogPath(format!(
            "{changelog_path}: {reason}"
        )));
    }
    for path in version_files {
        if inside(Path::new(path))? {
            return Err(ChangelogError::InvalidVersionFile(format!(
                "{path}: {reason}"
            )));
        }
    }
    Ok(())
}

/// Writing to a pending entry would alter the very file the bundle moves, deletes, or keeps.
/// An output and an entry are the same file when their paths resolve alike or, through a
/// hard link, when they share one inode.
fn ensure_outputs_are_not_entries(
    changelog: &Path,
    changelog_path: &str,
    version_files: &[(&PathBuf, PathBuf)],
    pending: &[(PathBuf, Entry)],
) -> Result<(), ChangelogError> {
    for (path, _) in pending {
        let entry = resolved(path)?;
        let reason = || format!("must not overwrite the pending entry {}", path.display());
        if same_file(&entry, changelog) {
            return Err(ChangelogError::InvalidChangelogPath(format!(
                "{changelog_path}: {}",
                reason()
            )));
        }
        if let Some((file, _)) = version_files
            .iter()
            .find(|(_, location)| same_file(location, &entry))
        {
            return Err(ChangelogError::InvalidVersionFile(format!(
                "{}: {}",
                file.display(),
                reason()
            )));
        }
    }
    Ok(())
}

/// Whether two resolved paths name one file: the same path, or, on Unix, two existing
/// paths with the same device and inode, as a hard link gives. Elsewhere only the path is
/// compared, so a hard link there is not detected.
fn same_file(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let (Ok(a), Ok(b)) = (std::fs::metadata(a), std::fs::metadata(b)) {
            return a.dev() == b.dev() && a.ino() == b.ino();
        }
    }
    false
}

/// Which way a bundle moves entries.
#[derive(Clone, Copy)]
enum Direction {
    /// A prerelease carries pending entries into `.changelogs/prerelease/`.
    Carry,
    /// A final `--keep` moves carried entries back to `.changelogs/`.
    Back,
}

impl Direction {
    /// The directory entries move into.
    fn dir(self) -> &'static str {
        match self {
            Direction::Carry => PRERELEASE_DIR,
            Direction::Back => CHANGELOGS_DIR,
        }
    }
}

/// Where `from` moves to, once every check a move needs has passed, before any write.
fn planned_move(
    from: &Path,
    direction: Direction,
    changelog: &Path,
    changelog_path: &str,
    version_files: &[(&PathBuf, PathBuf)],
) -> Result<(PathBuf, PathBuf), ChangelogError> {
    ensure_regular_file(from, direction)?;
    let name = from.file_name().unwrap_or_default();
    let to = Path::new(direction.dir()).join(name);
    // R6: never overwrite an entry already there, a carried one or a pending one.
    // `symlink_metadata` sees a dangling symlink too, which a rename would replace.
    if std::fs::symlink_metadata(&to).is_ok() {
        return Err(ChangelogError::MoveTargetExists {
            from: from.display().to_string(),
            to: to.display().to_string(),
            dir: direction.dir().to_string(),
        });
    }
    // #137 R4: nor a file this bundle writes before it moves anything, compared by where
    // the paths resolve, so a symlinked directory cannot hide a clash.
    let target = resolved(&to)?;
    if let Some(clash) = clash(&target, changelog, changelog_path, from, &to) {
        return Err(ChangelogError::InvalidChangelogPath(clash));
    }
    for (path, location) in version_files {
        let shown = path.display().to_string();
        if let Some(clash) = clash(&target, location, &shown, from, &to) {
            return Err(ChangelogError::InvalidVersionFile(clash));
        }
    }
    Ok((from.to_path_buf(), to))
}

/// #137 R6: a moved entry that is not a regular file can break where it lands: a symlink
/// by a relative target or by pointing at another moved entry, a FIFO or other special file
/// by not holding its entry at all. The bundle would succeed and the next one fail, so moved
/// entries must be regular files.
fn ensure_regular_file(from: &Path, direction: Direction) -> Result<(), ChangelogError> {
    let kind = std::fs::symlink_metadata(from)?.file_type();
    if kind.is_file() {
        return Ok(());
    }
    let (what, remedy) = if kind.is_symlink() {
        ("a symbolic link", "a copy of its target")
    } else {
        ("not a regular file", "a regular file")
    };
    let rule = match direction {
        Direction::Carry => {
            format!("pending entries must be regular files to be carried into {PRERELEASE_DIR}/")
        }
        Direction::Back => {
            format!("carried entries must be regular files to be moved back to {CHANGELOGS_DIR}/")
        }
    };
    Err(ChangelogError::Io(std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        format!(
            "{} is {what}; {rule}. Replace it with {remedy}, then run this again",
            from.display()
        ),
    )))
}

/// Symlinks `resolved` follows before it gives up, as Linux's `MAXSYMLINKS` does.
const MAX_SYMLINK_HOPS: usize = 40;

/// #137 R4: where `path` lands once symlinks, `.` and `..` resolve. Every symlink on the
/// way is followed, the leaf included, whether or not its target exists, since a write
/// follows it too. The deepest existing ancestor is then canonicalized and the components
/// that do not exist yet are appended, so a path the bundle has yet to create still
/// compares with one that exists.
fn resolved(path: &Path) -> std::io::Result<PathBuf> {
    use std::collections::VecDeque;
    use std::path::Component;

    let mut remaining: VecDeque<PathBuf> = std::env::current_dir()?
        .join(path)
        .components()
        .map(|component| PathBuf::from(component.as_os_str()))
        .collect();
    let mut walked = PathBuf::new();
    let mut hops = 0;
    while let Some(next) = remaining.pop_front() {
        match next.components().next() {
            Some(Component::Normal(name)) => {
                let candidate = walked.join(name);
                if !std::fs::symlink_metadata(&candidate).is_ok_and(|meta| meta.is_symlink()) {
                    walked = candidate;
                    continue;
                }
                hops += 1;
                if hops > MAX_SYMLINK_HOPS {
                    return Err(std::io::Error::other(format!(
                        "{}: more than {MAX_SYMLINK_HOPS} symbolic links to follow; fix the link, then run this again",
                        path.display()
                    )));
                }
                // A relative target is taken from the link's parent, which `walked` is;
                // an absolute one starts again from its root.
                let target = std::fs::read_link(&candidate)?;
                for component in target.components().rev() {
                    remaining.push_front(PathBuf::from(component.as_os_str()));
                }
            }
            // `walked` holds no symlink, so `..` is its lexical parent.
            Some(Component::ParentDir) => {
                walked.pop();
            }
            Some(Component::RootDir | Component::Prefix(_)) => walked.push(&next),
            Some(Component::CurDir) | None => {}
        }
    }

    let components: Vec<Component> = walked.components().collect();
    for existing in (1..=components.len()).rev() {
        let Ok(mut location) =
            std::fs::canonicalize(components[..existing].iter().collect::<PathBuf>())
        else {
            continue;
        };
        for component in &components[existing..] {
            match component {
                Component::ParentDir => {
                    location.pop();
                }
                Component::Normal(name) => location.push(name),
                Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
            }
        }
        return Ok(location);
    }
    Ok(walked)
}

/// #137 R4: why moving `from` to `to` (resolved as `target`) clashes with `written`, a file
/// the bundle writes before it moves anything (resolved as `location`), if it does.
fn clash(target: &Path, location: &Path, written: &str, from: &Path, to: &Path) -> Option<String> {
    let spelled_as_target = Path::new(written) == to;
    let (from, to) = (from.display(), to.display());
    if target == location && spelled_as_target {
        Some(format!("{to}: bundle would move {from} onto it"))
    } else if target == location {
        Some(format!(
            "{written}: bundle would move {from} to {to}, which is the same file"
        ))
    } else if location.starts_with(target) {
        Some(format!(
            "{written}: bundle would move {from} to {to}, which contains it"
        ))
    } else if target.starts_with(location) {
        Some(format!(
            "{written}: bundle would move {from} to {to}, inside it, but writes it as a file"
        ))
    } else {
        None
    }
}

fn is_empty_dir(path: &Path) -> Result<bool, ChangelogError> {
    Ok(std::fs::read_dir(path)?.next().is_none())
}

fn read_existing_changelog(path: impl AsRef<Path>) -> Result<String, ChangelogError> {
    match std::fs::read_to_string(path) {
        Ok(contents) => Ok(contents),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(err) => Err(err.into()),
    }
}

fn prepend_to_changelog(path: impl AsRef<Path>, content: &str) -> Result<(), ChangelogError> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let existing = read_existing_changelog(path)?;
    std::fs::write(path, compose_changelog(&existing, content))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use serial_test::serial;
    use tempfile::TempDir;

    fn make_entry_yaml(title: &str) -> String {
        format!(
            r#"title: "{title}"
type: feat
bump: minor
author: test
"#,
            title = title
        )
    }

    fn setup_bundle_dir() -> (TempDir, std::path::PathBuf) {
        let dir = TempDir::new().unwrap();
        let changelogs = dir.path().join(".changelogs");
        std::fs::create_dir_all(&changelogs).unwrap();

        // Write a config
        let config = Config {
            current_version: Some("1.0.0".into()),
            ..Config::default()
        };
        let config_yaml = serde_yaml::to_string(&config).unwrap();
        std::fs::write(changelogs.join("config.yml"), config_yaml).unwrap();

        // Write two entry files
        std::fs::write(
            changelogs.join("entry-a.yml"),
            make_entry_yaml("Add feature A"),
        )
        .unwrap();
        std::fs::write(
            changelogs.join("entry-b.yml"),
            make_entry_yaml("Add feature B"),
        )
        .unwrap();

        (dir, changelogs)
    }

    /// Entries present, but no version discoverable from either source.
    fn setup_bundle_dir_without_version() -> TempDir {
        let dir = TempDir::new().unwrap();
        let changelogs = dir.path().join(".changelogs");
        std::fs::create_dir_all(&changelogs).unwrap();

        let config = Config {
            current_version: None,
            version_files: vec![],
            ..Config::default()
        };
        let config_yaml = serde_yaml::to_string(&config).unwrap();
        std::fs::write(changelogs.join("config.yml"), config_yaml).unwrap();
        std::fs::write(
            changelogs.join("entry-a.yml"),
            make_entry_yaml("Add feature A"),
        )
        .unwrap();

        dir
    }

    fn run_bundle_in(dir: &std::path::Path, args: BundleArgs) -> Result<(), ChangelogError> {
        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(dir).unwrap();
        let result = run(args);
        std::env::set_current_dir(prev).unwrap();
        result
    }

    #[test]
    #[serial]
    fn test_bundle_deletes_entry_files() {
        let (dir, changelogs) = setup_bundle_dir();
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                pre: None,
                dry_run: false,
                keep: false,
                format: OutputFormat::Text,
            },
        )
        .unwrap();

        assert!(
            !changelogs.join("entry-a.yml").exists(),
            "entry-a.yml should be deleted"
        );
        assert!(
            !changelogs.join("entry-b.yml").exists(),
            "entry-b.yml should be deleted"
        );
        assert!(
            dir.path().join("CHANGELOG.md").exists(),
            "CHANGELOG.md should be created"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_keep_flag_preserves_entry_files() {
        let (dir, changelogs) = setup_bundle_dir();
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .unwrap();

        assert!(
            changelogs.join("entry-a.yml").exists(),
            "entry-a.yml should still exist"
        );
        assert!(
            changelogs.join("entry-b.yml").exists(),
            "entry-b.yml should still exist"
        );
        assert!(
            dir.path().join("CHANGELOG.md").exists(),
            "CHANGELOG.md should be created"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_dry_run_lists_deletions() {
        let (dir, changelogs) = setup_bundle_dir();
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                pre: None,
                dry_run: true,
                keep: false,
                format: OutputFormat::Text,
            },
        )
        .unwrap();

        // Files must NOT be deleted in dry-run
        assert!(
            changelogs.join("entry-a.yml").exists(),
            "entry-a.yml should not be deleted in dry-run"
        );
        assert!(
            changelogs.join("entry-b.yml").exists(),
            "entry-b.yml should not be deleted in dry-run"
        );
        // CHANGELOG.md must NOT be written in dry-run
        assert!(
            !dir.path().join("CHANGELOG.md").exists(),
            "CHANGELOG.md should not be created in dry-run"
        );
    }

    #[test]
    fn read_existing_changelog_missing_file_is_empty() {
        let dir = TempDir::new().unwrap();
        assert_eq!(
            read_existing_changelog(dir.path().join("CHANGELOG.md")).unwrap(),
            "",
            "a missing changelog must compose as empty, not an error"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_dry_run_errors_when_changelog_path_is_unreadable() {
        let (dir, _) = setup_bundle_dir();
        std::fs::create_dir(dir.path().join("CHANGELOG.md")).unwrap();
        let err = run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                pre: None,
                dry_run: true,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .expect_err("dry-run must not treat a read failure as a missing file");
        assert!(
            matches!(err, ChangelogError::Io(_)),
            "unreadable changelog must surface as IO, got: {err}"
        );
    }

    #[test]
    #[serial]
    fn test_missing_version_error_suggests_the_real_command() {
        let dir = setup_bundle_dir_without_version();
        let err = run_bundle_in(
            dir.path(),
            BundleArgs {
                version: None,
                pre: None,
                dry_run: true,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .expect_err("bundling without any version source must fail");

        let message = err.to_string();
        assert!(
            message.contains("logcraft bundle"),
            "error should suggest a command the user can actually run, got: {}",
            message
        );
    }

    /// #136 G2: an automatic bundle with no version source fails with bundle's own hint and writes nothing.
    #[test]
    #[serial]
    fn test_bundle_without_version_source_names_bundle_hint_and_writes_nothing() {
        let dir = setup_bundle_dir_without_version();
        let err = run_bundle_in(
            dir.path(),
            BundleArgs {
                version: None,
                pre: None,
                dry_run: false,
                keep: false,
                format: OutputFormat::Text,
            },
        )
        .expect_err("bundling without any version source must fail");

        assert_eq!(
            err.to_string(),
            "Invalid version string: No current version found. Use `logcraft bundle <VERSION>` or set current_version in .changelogs/config.yml."
        );
        assert!(
            !dir.path().join("CHANGELOG.md").exists(),
            "CHANGELOG.md must not be written"
        );
        assert!(
            dir.path().join(".changelogs").join("entry-a.yml").exists(),
            "entry-a.yml must be kept"
        );
    }

    fn setup_bundle_dir_with_changelog_path(path: &str) -> TempDir {
        let (dir, _) = setup_bundle_dir();
        let config = Config {
            current_version: Some("1.0.0".into()),
            changelog_path: Some(path.into()),
            ..Config::default()
        };
        let config_yaml = serde_yaml::to_string(&config).unwrap();
        std::fs::write(dir.path().join(".changelogs/config.yml"), config_yaml).unwrap();
        dir
    }

    #[test]
    #[serial]
    fn test_bundle_writes_configured_changelog_path() {
        let dir = setup_bundle_dir_with_changelog_path("docs/history.md");
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .unwrap();

        let changelog = dir.path().join("docs/history.md");
        assert!(
            changelog.exists(),
            "configured changelog file should be created"
        );
        let body = std::fs::read_to_string(&changelog).unwrap();
        assert!(
            body.starts_with("# Changelog\n"),
            "configured path must get the file heading, got: {body}"
        );
        assert!(
            body.contains("Add feature A"),
            "new section should be written to the configured path, got: {body}"
        );
        assert!(
            !dir.path().join("CHANGELOG.md").exists(),
            "default CHANGELOG.md should not be created"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_creates_missing_parent_dirs() {
        let dir = setup_bundle_dir_with_changelog_path("docs/history.md");
        assert!(
            !dir.path().join("docs").exists(),
            "parent dir must be absent before bundle"
        );
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .unwrap();
        assert!(
            dir.path().join("docs").is_dir(),
            "parent dir should be created"
        );
        assert!(dir.path().join("docs/history.md").exists());
    }

    #[test]
    #[serial]
    fn test_bundle_prepends_existing_configured_file() {
        let dir = setup_bundle_dir_with_changelog_path("docs/history.md");
        std::fs::create_dir_all(dir.path().join("docs")).unwrap();
        std::fs::write(dir.path().join("docs/history.md"), "## old\n").unwrap();
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .unwrap();
        let body = std::fs::read_to_string(dir.path().join("docs/history.md")).unwrap();
        assert!(
            body.starts_with("# Changelog\n"),
            "headingless existing file must gain the file heading, got: {body}"
        );
        let new_at = body.find("Add feature A").expect("new section missing");
        let old_at = body.find("## old").expect("prior body missing");
        assert!(new_at < old_at, "new section must prepend prior body");
    }

    #[test]
    #[serial]
    fn test_bundle_missing_file_starts_with_file_heading() {
        let (dir, _) = setup_bundle_dir();
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .unwrap();
        let body = std::fs::read_to_string(dir.path().join("CHANGELOG.md")).unwrap();
        assert!(
            body.starts_with("# Changelog\n"),
            "new changelog must open with the file heading, got: {body}"
        );
        assert!(
            body.contains("Add feature A"),
            "release must follow the file heading, got: {body}"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_injects_file_heading_once_on_headingless_existing() {
        let (dir, _) = setup_bundle_dir();
        std::fs::write(dir.path().join("CHANGELOG.md"), "## old\n").unwrap();
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .unwrap();
        let body = std::fs::read_to_string(dir.path().join("CHANGELOG.md")).unwrap();
        assert!(body.starts_with("# Changelog\n"));
        assert_eq!(
            body.lines().filter(|line| *line == "# Changelog").count(),
            1,
            "file heading must be injected once, got: {body}"
        );
        let heading_at = body.find("# Changelog").unwrap();
        let new_at = body.find("Add feature A").unwrap();
        let old_at = body.find("## old").unwrap();
        assert!(
            heading_at < new_at && new_at < old_at,
            "heading, then new release, then old body, got: {body}"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_does_not_duplicate_existing_file_heading() {
        let (dir, _) = setup_bundle_dir();
        std::fs::write(dir.path().join("CHANGELOG.md"), "# Changelog\n\n## old\n").unwrap();
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .unwrap();
        let body = std::fs::read_to_string(dir.path().join("CHANGELOG.md")).unwrap();
        assert_eq!(
            body.lines().filter(|line| *line == "# Changelog").count(),
            1,
            "must not duplicate the file heading, got: {body}"
        );
        let heading_at = body.find("# Changelog").unwrap();
        let new_at = body.find("Add feature A").unwrap();
        let old_at = body.find("## old").unwrap();
        assert!(
            heading_at < new_at && new_at < old_at,
            "new release must sit between file heading and old body, got: {body}"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_dry_run_does_not_write_configured_path() {
        let dir = setup_bundle_dir_with_changelog_path("docs/history.md");
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                pre: None,
                dry_run: true,
                keep: false,
                format: OutputFormat::Text,
            },
        )
        .unwrap();
        assert!(
            !dir.path().join("docs/history.md").exists(),
            "dry-run must not create the configured changelog file"
        );
        assert!(
            !dir.path().join("docs").exists(),
            "dry-run must not create parents"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_json_does_not_write_configured_path() {
        let dir = setup_bundle_dir_with_changelog_path("docs/history.md");
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Json,
            },
        )
        .unwrap();
        assert!(
            !dir.path().join("docs/history.md").exists(),
            "json format must not write the changelog file"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_dry_run_rejects_invalid_changelog_path() {
        let dir = setup_bundle_dir_with_changelog_path("/tmp/history.md");
        let err = run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                pre: None,
                dry_run: true,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .expect_err("invalid changelog_path must fail even on dry-run");
        assert!(
            err.to_string().contains("changelog_path"),
            "error should name the field, got: {err}"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_no_entries_names_changelogs_dir() {
        let dir = TempDir::new().unwrap();
        let err = run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                pre: None,
                dry_run: true,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .expect_err("bundling with no pending entries must fail");
        let message = err.to_string();
        assert!(
            message.contains(".changelogs"),
            "error should name the entry directory, got: {message}"
        );
    }

    fn setup_bundle_dir_with_cargo(version: &str) -> TempDir {
        let (dir, _) = setup_bundle_dir();
        std::fs::write(
            dir.path().join("Cargo.toml"),
            format!("[package]\nname = \"foo\"\nversion = \"{version}\"\n"),
        )
        .unwrap();
        let config = Config {
            current_version: None,
            version_files: vec!["Cargo.toml".into()],
            ..Config::default()
        };
        std::fs::write(
            dir.path().join(".changelogs/config.yml"),
            serde_yaml::to_string(&config).unwrap(),
        )
        .unwrap();
        dir
    }

    #[test]
    #[serial]
    fn test_bundle_writes_cargo_toml_to_next_version() {
        let dir = setup_bundle_dir_with_cargo("1.0.0");
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: None,
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
        assert!(
            cargo.contains("version = \"1.1.0\""),
            "bundle must write the next version, got: {cargo}"
        );
        let changelog = std::fs::read_to_string(dir.path().join("CHANGELOG.md")).unwrap();
        assert!(
            changelog.contains("## [1.1.0]"),
            "changelog heading must match the manifest, got: {changelog}"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_writes_every_listed_version_file() {
        let dir = setup_bundle_dir_with_cargo("1.0.0");
        std::fs::write(
            dir.path().join("package.json"),
            "{\n\t\"name\": \"foo\",\n\t\"version\": \"0.9.0\"\n}\n",
        )
        .unwrap();
        let config = Config {
            version_files: vec!["Cargo.toml".into(), "package.json".into()],
            ..Config::default()
        };
        std::fs::write(
            dir.path().join(".changelogs/config.yml"),
            serde_yaml::to_string(&config).unwrap(),
        )
        .unwrap();
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.2.0".into()),
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .unwrap();
        assert!(std::fs::read_to_string(dir.path().join("Cargo.toml"))
            .unwrap()
            .contains("1.2.0"));
        let pkg = std::fs::read_to_string(dir.path().join("package.json")).unwrap();
        assert!(pkg.contains("1.2.0"));
        assert!(pkg.contains('\t'), "package.json tabs must survive");
    }

    #[test]
    #[serial]
    fn test_bundle_missing_version_file_does_not_write_changelog() {
        let (dir, _) = setup_bundle_dir();
        let config = Config {
            current_version: Some("1.0.0".into()),
            version_files: vec!["Cargo.toml".into()],
            ..Config::default()
        };
        std::fs::write(
            dir.path().join(".changelogs/config.yml"),
            serde_yaml::to_string(&config).unwrap(),
        )
        .unwrap();
        let err = run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .expect_err("missing listed version file must fail");
        assert!(err.to_string().contains("version file"), "got: {err}");
        assert!(
            !dir.path().join("CHANGELOG.md").exists(),
            "changelog must not be written when the exact set fails"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_dry_run_does_not_write_version_files() {
        let dir = setup_bundle_dir_with_cargo("1.0.0");
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: None,
                pre: None,
                dry_run: true,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
        assert!(
            cargo.contains("version = \"1.0.0\""),
            "dry-run must not bump Cargo.toml, got: {cargo}"
        );
        assert!(!dir.path().join("CHANGELOG.md").exists());
    }

    #[test]
    #[serial]
    fn test_bundle_json_does_not_write_version_files() {
        let dir = setup_bundle_dir_with_cargo("1.0.0");
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: None,
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Json,
            },
        )
        .unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
        assert!(
            cargo.contains("version = \"1.0.0\""),
            "json format must not bump Cargo.toml, got: {cargo}"
        );
        assert!(!dir.path().join("CHANGELOG.md").exists());
    }

    #[test]
    #[serial]
    fn test_bundle_empty_version_files_does_not_create_manifest() {
        let (dir, _) = setup_bundle_dir();
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.1.0".into()),
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .unwrap();
        assert!(dir.path().join("CHANGELOG.md").exists());
        assert!(
            !dir.path().join("Cargo.toml").exists(),
            "empty version_files must not create a manifest"
        );
    }

    fn write_csproj(dir: &std::path::Path, version: &str) {
        std::fs::write(
            dir.join("App.csproj"),
            format!(
                "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <Version>{version}</Version>\n  </PropertyGroup>\n</Project>\n"
            ),
        )
        .unwrap();
    }

    fn setup_bundle_dir_with_csproj(version: &str) -> TempDir {
        let (dir, _) = setup_bundle_dir();
        write_csproj(dir.path(), version);
        let config = Config {
            current_version: None,
            version_files: vec!["App.csproj".into()],
            ..Config::default()
        };
        std::fs::write(
            dir.path().join(".changelogs/config.yml"),
            serde_yaml::to_string(&config).unwrap(),
        )
        .unwrap();
        dir
    }

    #[test]
    #[serial]
    fn test_bundle_rejects_a_non_version_and_writes_nothing() {
        let (dir, _) = setup_bundle_dir();
        let err = run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("banana".into()),
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .expect_err("an invalid explicit version must fail");
        assert!(err.to_string().contains("banana"), "got: {err}");
        assert!(
            !dir.path().join("CHANGELOG.md").exists(),
            "changelog must not be written"
        );
    }

    /// #137 T137-17: an explicit prerelease is bundled as given, and its entries move,
    /// byte-identical, into `.changelogs/prerelease/`.
    #[test]
    #[serial]
    fn test_bundle_accepts_an_explicit_prerelease_and_moves_entries() {
        let (dir, changelogs) = setup_bundle_dir();
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.2.0-beta.1".into()),
                pre: None,
                dry_run: false,
                keep: false,
                format: OutputFormat::Text,
            },
        )
        .expect("an explicit prerelease must be bundled");
        let changelog = std::fs::read_to_string(dir.path().join("CHANGELOG.md")).unwrap();
        assert!(changelog.contains("## [1.2.0-beta.1]"), "got: {changelog}");
        assert!(changelog.contains("Add feature A"), "got: {changelog}");
        for (name, title) in [
            ("entry-a.yml", "Add feature A"),
            ("entry-b.yml", "Add feature B"),
        ] {
            assert!(
                !changelogs.join(name).exists(),
                "{name} must leave .changelogs/"
            );
            assert_eq!(
                std::fs::read_to_string(changelogs.join("prerelease").join(name)).unwrap(),
                make_entry_yaml(title),
                "{name} must be carried byte-identical"
            );
        }
    }

    #[test]
    #[serial]
    fn test_bundle_four_part_is_rejected_for_cargo_toml() {
        let dir = setup_bundle_dir_with_cargo("1.0.0");
        let err = run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.2.3.4".into()),
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .expect_err("four-part is MSBuild-only");
        let message = err.to_string();
        assert!(message.contains("1.2.3.4"), "got: {message}");
        assert!(message.contains("MSBuild"), "got: {message}");
        assert!(
            !dir.path().join("CHANGELOG.md").exists(),
            "changelog must not be written"
        );
        let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
        assert!(
            cargo.contains("version = \"1.0.0\""),
            "Cargo.toml must be untouched, got: {cargo}"
        );
    }

    #[test]
    #[serial]
    fn test_bundle_dry_run_rejects_an_invalid_explicit_version() {
        let (dir, _) = setup_bundle_dir();
        let err = run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("banana".into()),
                pre: None,
                dry_run: true,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .expect_err("dry-run must validate the explicit version");
        assert!(err.to_string().contains("banana"), "got: {err}");
        assert!(!dir.path().join("CHANGELOG.md").exists());
    }

    #[test]
    #[serial]
    fn test_bundle_explicit_four_part_writes_csproj_and_changelog() {
        let dir = setup_bundle_dir_with_csproj("1.0.0.0");
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: Some("1.2.3.4".into()),
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .unwrap();
        let csproj = std::fs::read_to_string(dir.path().join("App.csproj")).unwrap();
        assert!(
            csproj.contains("<Version>1.2.3.4</Version>"),
            "got: {csproj}"
        );
        let changelog = std::fs::read_to_string(dir.path().join("CHANGELOG.md")).unwrap();
        assert!(changelog.contains("## [1.2.3.4]"), "got: {changelog}");
    }

    #[test]
    #[serial]
    fn test_bundle_auto_bumps_a_four_part_csproj() {
        let dir = setup_bundle_dir_with_csproj("1.0.0.0");
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: None,
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .unwrap();
        let csproj = std::fs::read_to_string(dir.path().join("App.csproj")).unwrap();
        assert!(
            csproj.contains("<Version>1.1.0.0</Version>"),
            "feat bump must reset build, got: {csproj}"
        );
        let changelog = std::fs::read_to_string(dir.path().join("CHANGELOG.md")).unwrap();
        assert!(changelog.contains("## [1.1.0.0]"), "got: {changelog}");
    }

    fn git_in(dir: &std::path::Path, args: &[&str]) {
        let output = std::process::Command::new("git")
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn setup_git_bundle(commit: bool) -> TempDir {
        let dir = setup_bundle_dir_with_cargo("1.0.0");
        if commit {
            let mut config: Config = serde_yaml::from_str(
                &std::fs::read_to_string(dir.path().join(".changelogs/config.yml")).unwrap(),
            )
            .unwrap();
            config.commit = true;
            std::fs::write(
                dir.path().join(".changelogs/config.yml"),
                serde_yaml::to_string(&config).unwrap(),
            )
            .unwrap();
        }
        git_in(dir.path(), &["init"]);
        git_in(dir.path(), &["config", "user.email", "test@example.com"]);
        git_in(dir.path(), &["config", "user.name", "Test"]);
        git_in(dir.path(), &["config", "commit.gpgsign", "false"]);
        git_in(dir.path(), &["config", "core.hooksPath", "/dev/null"]);
        git_in(dir.path(), &["add", "-A"]);
        git_in(dir.path(), &["commit", "-m", "init"]);
        dir
    }

    fn git_log_subject(dir: &std::path::Path) -> String {
        let output = std::process::Command::new("git")
            .args(["log", "-1", "--format=%s"])
            .current_dir(dir)
            .output()
            .unwrap();
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    }

    #[test]
    #[serial]
    fn test_bundle_commit_creates_release_commit() {
        let dir = setup_git_bundle(true);
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: None,
                pre: None,
                dry_run: false,
                keep: false,
                format: OutputFormat::Text,
            },
        )
        .unwrap();
        assert_eq!(git_log_subject(dir.path()), "chore: release 1.1.0");
        let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
        assert!(cargo.contains("1.1.0"));
    }

    #[test]
    #[serial]
    fn test_bundle_commit_dirty_unrelated_writes_nothing() {
        let dir = setup_git_bundle(true);
        std::fs::write(dir.path().join("notes.txt"), "wip\n").unwrap();
        let err = run_bundle_in(
            dir.path(),
            BundleArgs {
                version: None,
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .expect_err("unrelated dirty files must fail commit");
        assert!(err.to_string().contains("dirty"), "got: {err}");
        let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
        assert!(cargo.contains("1.0.0"));
        assert!(!dir.path().join("CHANGELOG.md").exists());
        assert_eq!(git_log_subject(dir.path()), "init");
    }

    #[test]
    #[serial]
    fn test_bundle_commit_dry_run_does_not_commit() {
        let dir = setup_git_bundle(true);
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: None,
                pre: None,
                dry_run: true,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .unwrap();
        assert_eq!(git_log_subject(dir.path()), "init");
        let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
        assert!(cargo.contains("1.0.0"));
    }

    #[test]
    #[serial]
    fn test_bundle_commit_false_does_not_commit() {
        let dir = setup_git_bundle(false);
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: None,
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Text,
            },
        )
        .unwrap();
        assert_eq!(git_log_subject(dir.path()), "init");
        assert!(dir.path().join("CHANGELOG.md").exists());
    }

    #[test]
    #[serial]
    fn test_bundle_json_does_not_commit() {
        let dir = setup_git_bundle(true);
        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: None,
                pre: None,
                dry_run: false,
                keep: true,
                format: OutputFormat::Json,
            },
        )
        .unwrap();
        assert_eq!(git_log_subject(dir.path()), "init");
        let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
        assert!(
            cargo.contains("1.0.0"),
            "json format must not bump Cargo.toml, got: {cargo}"
        );
    }

    /// #136 T136-10: plain `bundle` graduates a prerelease current version read from `package.json`.
    #[test]
    #[serial]
    fn test_bundle_graduates_a_prerelease_package_json() {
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
            changelogs.join("entry-a.yml"),
            make_entry_yaml("Add feature A"),
        )
        .unwrap();
        std::fs::write(
            dir.path().join("package.json"),
            "{\n  \"name\": \"x\",\n  \"version\": \"1.0.0-rc.1\"\n}\n",
        )
        .unwrap();

        run_bundle_in(
            dir.path(),
            BundleArgs {
                version: None,
                pre: None,
                dry_run: false,
                keep: false,
                format: OutputFormat::Text,
            },
        )
        .expect("bundling from a prerelease current version must succeed");

        let changelog = std::fs::read_to_string(dir.path().join("CHANGELOG.md")).unwrap();
        assert!(changelog.contains("## [1.0.0]"), "got: {changelog}");
        let package = std::fs::read_to_string(dir.path().join("package.json")).unwrap();
        assert!(package.contains("\"version\": \"1.0.0\""), "got: {package}");
        assert!(
            !changelogs.join("entry-a.yml").exists(),
            "entry must be deleted"
        );
    }
}
