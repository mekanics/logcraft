use std::collections::{HashSet, VecDeque};
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use globset::Glob;
use toml_edit::{DocumentMut, Item, Table, TableLike, Value};

use super::cargo_toml::{self, Released};
use super::toml_field::{parse, read, replace};

const NO_MANIFEST: &str = "Cargo.lock needs the Cargo.toml next to it, which was not found";

/// Crate names whose lock entries carry the version released by `dir/Cargo.toml`.
pub(super) fn owners(manifest_dir: &Path) -> Result<Vec<String>, String> {
    let dir = if manifest_dir.as_os_str().is_empty() {
        Path::new(".")
    } else {
        manifest_dir
    };
    let source = match std::fs::read_to_string(dir.join("Cargo.toml")) {
        Ok(source) => source,
        Err(err) if err.kind() == ErrorKind::NotFound => return Err(NO_MANIFEST.into()),
        Err(err) => return Err(format!("Cargo.toml: {err}")),
    };
    let root = |reason: String| format!("Cargo.toml: {reason}");
    let doc = parse(&source).map_err(root)?;
    let (released, _) = cargo_toml::released(&doc).map_err(root)?;

    let mut owners = Vec::new();
    match released {
        Released::Package => owners.push(package_name(&doc).map_err(root)?),
        Released::Workspace => {
            if inherits_version(&doc) {
                owners.push(package_name(&doc).map_err(root)?);
            }
            owners.extend(inheriting_members(dir, &doc)?);
        }
        Released::Both => {
            owners.push(package_name(&doc).map_err(root)?);
            owners.extend(inheriting_members(dir, &doc)?);
        }
    }

    let mut unique = Vec::with_capacity(owners.len());
    for owner in owners {
        if !unique.contains(&owner) {
            unique.push(owner);
        }
    }
    if unique.is_empty() {
        return Err(nothing_carries(released));
    }
    Ok(unique)
}

/// The one version the owners' entries share in the lock.
pub(super) fn extract(source: &str, owners: &[String]) -> Result<String, String> {
    shared_version(&parse(source)?, owners)
}

/// Rewrite only the owners' entries and the references to them; every other byte
/// of the lock is unchanged.
pub(super) fn splice(source: &str, owners: &[String], next: &str) -> Result<String, String> {
    let mut doc = parse(source)?;
    // Validate first: a lock whose owners disagree must not be half-written.
    let previous = shared_version(&doc, owners)?;
    bump_references(&mut doc, owners, &previous, next);
    for owner in owners {
        let index = locate(&doc, owner)?;
        let entry = doc
            .get_mut("package")
            .and_then(Item::as_array_of_tables_mut)
            .and_then(|packages| packages.get_mut(index))
            .ok_or_else(|| missing(owner))?;
        let field = version_field(owner);
        let item = entry
            .get_mut("version")
            .ok_or_else(|| format!("{field} is missing"))?;
        replace(item, &field, next)?;
    }
    Ok(doc.to_string())
}

/// Point `dependencies` elements that are exactly `"{owner} {previous}"` at `next`.
///
/// Cargo names a dependency by version always in lockfile v1, and in v2 to v4
/// only when two crates share a name. An element with a source suffix, such as
/// `"foo 1.0.0 (registry+...)"`, is a foreign crate of the same name: a path
/// crate never gets one, so it is left alone.
///
/// A bare `"{owner} {next}"` before the bump names a foreign crate already at
/// `next`. After it, that text would name the owner too, so it gains the foreign
/// crate's source, as Cargo writes it: without the `#` fragment.
fn bump_references(doc: &mut DocumentMut, owners: &[String], previous: &str, next: &str) {
    let mut renames: Vec<(String, String)> = owners
        .iter()
        .map(|owner| (format!("{owner} {previous}"), format!("{owner} {next}")))
        .collect();
    if previous != next {
        renames.extend(
            foreign_at(doc, owners, next)
                .into_iter()
                .map(|(owner, source)| {
                    let source = source.split('#').next().unwrap_or_default();
                    (
                        format!("{owner} {next}"),
                        format!("{owner} {next} ({source})"),
                    )
                }),
        );
    }
    let Some(packages) = doc
        .get_mut("package")
        .and_then(Item::as_array_of_tables_mut)
    else {
        return;
    };
    for entry in packages.iter_mut() {
        let Some(dependencies) = entry.get_mut("dependencies").and_then(Item::as_array_mut) else {
            continue;
        };
        for value in dependencies.iter_mut() {
            let Some(renamed) = value.as_str().and_then(|reference| {
                renames
                    .iter()
                    .find(|(from, _)| from == reference)
                    .map(|(_, to)| to.clone())
            }) else {
                continue;
            };
            let decor = value.decor().clone();
            *value = Value::from(renamed);
            *value.decor_mut() = decor;
        }
    }
}

/// `(owner, source)` for each owner with exactly one entry at `version` that has
/// a source. With two, Cargo already names both by source.
fn foreign_at(doc: &DocumentMut, owners: &[String], version: &str) -> Vec<(String, String)> {
    let Some(packages) = doc.get("package").and_then(Item::as_array_of_tables) else {
        return Vec::new();
    };
    owners
        .iter()
        .filter_map(|owner| {
            let mut sources = packages.iter().filter_map(|entry| {
                (entry.get("name").and_then(Item::as_str) == Some(owner)
                    && entry.get("version").and_then(Item::as_str) == Some(version))
                .then(|| entry.get("source").and_then(Item::as_str))
                .flatten()
            });
            let source = sources.next()?;
            sources
                .next()
                .is_none()
                .then(|| (owner.clone(), source.to_owned()))
        })
        .collect()
}

fn nothing_carries(released: Released) -> String {
    let field = match released {
        Released::Package => "package.version",
        Released::Workspace | Released::Both => "workspace.package.version",
    };
    format!("nothing in Cargo.lock carries {field}")
}

fn missing(owner: &str) -> String {
    format!("no [[package]] entry for {owner} without a source; run cargo generate-lockfile")
}

fn version_field(owner: &str) -> String {
    format!("the version of {owner} in Cargo.lock")
}

fn shared_version(doc: &DocumentMut, owners: &[String]) -> Result<String, String> {
    let mut shared: Option<(&str, String)> = None;
    for owner in owners {
        let entry = entry(doc, locate(doc, owner)?).ok_or_else(|| missing(owner))?;
        let field = version_field(owner);
        let version = read(
            entry
                .get("version")
                .ok_or_else(|| format!("{field} is missing"))?,
            &field,
        )?;
        match &shared {
            None => shared = Some((owner, version)),
            Some((first, expected)) if *expected != version => {
                return Err(format!(
                    "{first} is {expected} but {owner} is {version} in Cargo.lock"
                ));
            }
            Some(_) => {}
        }
    }
    shared
        .map(|(_, version)| version)
        .ok_or_else(|| nothing_carries(Released::Workspace))
}

fn entry(doc: &DocumentMut, index: usize) -> Option<&Table> {
    doc.get("package")?.as_array_of_tables()?.get(index)
}

/// Index of the owner's one `[[package]]` entry without a `source`. Registry and
/// git dependencies always have one, so this is the workspace's own crate.
fn locate(doc: &DocumentMut, owner: &str) -> Result<usize, String> {
    let Some(packages) = doc.get("package").and_then(Item::as_array_of_tables) else {
        return Err(missing(owner));
    };
    let mut matches = packages.iter().enumerate().filter(|(_, entry)| {
        entry.get("name").and_then(Item::as_str) == Some(owner) && !entry.contains_key("source")
    });
    let (index, _) = matches.next().ok_or_else(|| missing(owner))?;
    if matches.next().is_some() {
        return Err(format!(
            "more than one [[package]] entry for {owner} without a source"
        ));
    }
    Ok(index)
}

fn package_name(doc: &DocumentMut) -> Result<String, String> {
    doc.get("package")
        .and_then(Item::as_table_like)
        .and_then(|package| package.get("name"))
        .and_then(Item::as_str)
        .map(str::to_owned)
        .ok_or_else(|| "package.name is missing".into())
}

/// `[package] version.workspace = true`.
fn inherits_version(doc: &DocumentMut) -> bool {
    doc.get("package")
        .and_then(Item::as_table_like)
        .and_then(|package| package.get("version"))
        .is_some_and(cargo_toml::inherits_workspace)
}

/// Names of the workspace members whose manifest inherits the workspace version.
fn inheriting_members(dir: &Path, root: &DocumentMut) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    for (member, doc) in members(dir, root)? {
        if inherits_version(&doc) {
            names.push(package_name(&doc).map_err(|reason| in_member(&member, &reason))?);
        }
    }
    Ok(names)
}

/// The workspace members other than the root, as Cargo defines them: the
/// `workspace.members` globs, then every path dependency of the root or of a
/// member that lies inside the root. `workspace.exclude` drops both kinds, except
/// under a path that `workspace.members` names literally. Each
/// comes with its parsed manifest, in discovery order, once.
fn members(dir: &Path, root: &DocumentMut) -> Result<Vec<(String, DocumentMut)>, String> {
    let workspace = root.get("workspace").and_then(Item::as_table_like);
    let patterns = paths(
        workspace.and_then(|w| w.get("members")),
        "workspace.members",
    )?;
    let exclude: Vec<String> = paths(
        workspace.and_then(|w| w.get("exclude")),
        "workspace.exclude",
    )?
    .iter()
    .map(|path| normalize(path))
    .collect();
    // As Cargo does: a path under a `members` entry taken literally is never
    // excluded, so only a glob loses to `exclude`.
    let explicit: Vec<String> = patterns.iter().map(|path| normalize(path)).collect();
    let excluded = |member: &str| {
        exclude.iter().any(|ex| under(member, ex))
            && !explicit.iter().any(|listed| under(member, listed))
    };

    // The root is never a member of its own: a pattern or path that names it adds nothing.
    let mut visited = HashSet::from([String::new()]);
    let mut found = Vec::new();
    for pattern in &patterns {
        for member in expand(dir, pattern)? {
            if !excluded(&member) && visited.insert(member.clone()) {
                let doc = manifest(dir, &member)?;
                found.push((member, doc));
            }
        }
    }

    let base =
        lexical(&std::path::absolute(dir).map_err(|err| format!("{}: {err}", dir.display()))?);
    let mut pending = VecDeque::from(path_dependencies(root, "", root));
    for (member, doc) in &found {
        pending.extend(path_dependencies(doc, member, root));
    }
    while let Some(path) = pending.pop_front() {
        let Some(member) = inside(&base, &path) else {
            continue;
        };
        if excluded(&member) || !visited.insert(member.clone()) {
            continue;
        }
        let doc = manifest(dir, &member)?;
        pending.extend(path_dependencies(&doc, &member, root));
        found.push((member, doc));
    }
    Ok(found)
}

fn in_member(member: &str, reason: &str) -> String {
    format!("workspace member {member}: {reason}")
}

/// The parsed manifest of the member at `member`, relative to `dir`.
fn manifest(dir: &Path, member: &str) -> Result<DocumentMut, String> {
    let source = match std::fs::read_to_string(dir.join(member).join("Cargo.toml")) {
        Ok(source) => source,
        Err(err) if err.kind() == ErrorKind::NotFound => {
            return Err(format!("workspace member {member} has no Cargo.toml"));
        }
        Err(err) => return Err(in_member(member, &err.to_string())),
    };
    parse(&source).map_err(|reason| in_member(member, &reason))
}

const DEPENDENCY_TABLES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

/// The `path` of every dependency in `doc`, the manifest at `member`, including
/// those under `[target.<cfg>]`, joined to the directory it is relative to: the
/// member for its own `path`, the root for one inherited with `workspace = true`.
fn path_dependencies(doc: &DocumentMut, member: &str, root: &DocumentMut) -> Vec<PathBuf> {
    let mut tables: Vec<&dyn TableLike> = DEPENDENCY_TABLES
        .iter()
        .filter_map(|key| doc.get(key).and_then(Item::as_table_like))
        .collect();
    if let Some(targets) = doc.get("target").and_then(Item::as_table_like) {
        for (_, target) in targets.iter() {
            if let Some(target) = target.as_table_like() {
                tables.extend(
                    DEPENDENCY_TABLES
                        .iter()
                        .filter_map(|key| target.get(key).and_then(Item::as_table_like)),
                );
            }
        }
    }
    let inherited = root
        .get("workspace")
        .and_then(Item::as_table_like)
        .and_then(|workspace| workspace.get("dependencies"))
        .and_then(Item::as_table_like);

    let mut found = Vec::new();
    for table in tables {
        for (name, dependency) in table.iter() {
            let Some(dependency) = dependency.as_table_like() else {
                continue;
            };
            if let Some(path) = dependency.get("path").and_then(Item::as_str) {
                found.push(Path::new(member).join(path));
            } else if dependency.get("workspace").and_then(Item::as_bool) == Some(true) {
                if let Some(path) = inherited
                    .and_then(|deps| deps.get(name))
                    .and_then(Item::as_table_like)
                    .and_then(|dep| dep.get("path"))
                    .and_then(Item::as_str)
                {
                    found.push(PathBuf::from(path));
                }
            }
        }
    }
    found
}

/// `path`, relative to the absolute workspace root `base` unless absolute itself,
/// as a member path in the form `normalize` gives; `None` when it lies outside
/// the root. Purely lexical, so a missing directory still reaches `manifest`.
fn inside(base: &Path, path: &Path) -> Option<String> {
    let full = lexical(&base.join(path));
    let relative = full.strip_prefix(base).ok()?;
    let segments: Vec<String> = relative
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect();
    Some(segments.join("/"))
}

/// `path` with `.` dropped and `..` applied to the segment before it.
fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

fn paths(item: Option<&Item>, field: &str) -> Result<Vec<String>, String> {
    let Some(item) = item else {
        return Ok(Vec::new());
    };
    let invalid = || format!("Cargo.toml: {field} is not a list of paths");
    item.as_array()
        .ok_or_else(invalid)?
        .iter()
        .map(|value| value.as_str().map(str::to_owned).ok_or_else(invalid))
        .collect()
}

/// `a/./b/` as `a/b`: the form members and excludes are compared in.
fn normalize(path: &str) -> String {
    path.split('/')
        .filter(|segment| !segment.is_empty() && *segment != ".")
        .collect::<Vec<_>>()
        .join("/")
}

/// Whether the member path `path` is `dir` or lies below it; both in `normalize`
/// form, where `""` is the root and so contains every path.
fn under(path: &str, dir: &str) -> bool {
    dir.is_empty() || path == dir || path.starts_with(&format!("{dir}/"))
}

fn is_glob(segment: &str) -> bool {
    segment.contains(['*', '?', '[', '{'])
}

/// Member directories, relative to `dir`, that `pattern` names. One segment at a
/// time: a literal segment is taken as is, a glob matches subdirectory names,
/// and `**` matches any depth, including none.
fn expand(dir: &Path, pattern: &str) -> Result<Vec<String>, String> {
    let cannot = |reason: String| {
        format!("workspace.members pattern {pattern} cannot be expanded: {reason}")
    };
    let mut found = vec![String::new()];
    for segment in normalize(pattern).split('/').filter(|s| !s.is_empty()) {
        if !is_glob(segment) {
            found = found.iter().map(|base| join(base, segment)).collect();
            continue;
        }
        let mut next = Vec::new();
        if segment == "**" {
            for base in &found {
                descend(dir, base, &mut next).map_err(cannot)?;
            }
        } else {
            let matcher = Glob::new(segment)
                .map_err(|err| cannot(err.to_string()))?
                .compile_matcher();
            for base in &found {
                for name in subdirectories(dir, base).map_err(cannot)? {
                    if matcher.is_match(&name) {
                        next.push(join(base, &name));
                    }
                }
            }
        }
        found = next;
    }
    Ok(found)
}

fn join(base: &str, name: &str) -> String {
    if base.is_empty() {
        name.to_owned()
    } else {
        format!("{base}/{name}")
    }
}

/// `base` and every directory below it, parents first.
fn descend(dir: &Path, base: &str, out: &mut Vec<String>) -> Result<(), String> {
    if !dir.join(base).is_dir() {
        return Ok(());
    }
    out.push(base.to_owned());
    for name in subdirectories(dir, base)? {
        descend(dir, &join(base, &name), out)?;
    }
    Ok(())
}

/// Sorted names of the directories directly inside `dir/base`; none if it does not exist.
fn subdirectories(dir: &Path, base: &str) -> Result<Vec<String>, String> {
    let path = dir.join(base);
    let entries = match std::fs::read_dir(&path) {
        Ok(entries) => entries,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(format!("{}: {err}", path.display())),
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|err| format!("{}: {err}", path.display()))?;
        if entry.path().is_dir() {
            if let Some(name) = entry.file_name().to_str() {
                names.push(name.to_owned());
            }
        }
    }
    names.sort();
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| (*name).to_string()).collect()
    }

    /// A directory holding `files`, each a path relative to it and its contents.
    fn tree(files: &[(&str, &str)]) -> TempDir {
        let dir = TempDir::new().unwrap();
        for (relative, contents) in files {
            let path = dir.path().join(relative);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, contents).unwrap();
        }
        dir
    }

    fn member(name: &str) -> String {
        format!("[package]\nname = \"{name}\"\nversion.workspace = true\n")
    }

    fn literal(name: &str, version: &str) -> String {
        format!("[package]\nname = \"{name}\"\nversion = \"{version}\"\n")
    }

    fn lock(version_line: &str, packages: &[(&str, &str, Option<&str>)]) -> String {
        let mut out = String::from(
            "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\n",
        );
        out.push_str(version_line);
        for (name, version, source) in packages {
            out.push_str(&format!(
                "\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\n"
            ));
            if let Some(source) = source {
                out.push_str(&format!(
                    "source = \"{source}\"\nchecksum = \"0123456789abcdef\"\n"
                ));
            }
        }
        out
    }

    /// L1: this repo's real lock comes back byte for byte, except logcraft's version.
    #[test]
    fn splice_changes_only_the_owners_version_line_in_a_real_lock() {
        let source =
            std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.lock"))
                .unwrap();
        let owners = names(&["logcraft"]);
        let current = extract(&source, &owners).unwrap();
        assert_eq!(current, env!("CARGO_PKG_VERSION"));

        let after = splice(&source, &owners, "9.9.9").unwrap();

        let before: Vec<&str> = source.split('\n').collect();
        let lines: Vec<&str> = after.split('\n').collect();
        assert_eq!(lines.len(), before.len(), "line count changed");
        let owner_line = before
            .iter()
            .position(|line| *line == "name = \"logcraft\"")
            .unwrap()
            + 1;
        for (index, (old, new)) in before.iter().zip(&lines).enumerate() {
            if index == owner_line {
                assert_eq!(*old, format!("version = \"{current}\""));
                assert_eq!(*new, "version = \"9.9.9\"");
            } else {
                assert_eq!(old, new, "line {} changed", index + 1);
            }
        }
    }

    /// L2: a registry crate with the owner's name and version is never the owner.
    #[test]
    fn splice_leaves_a_registry_entry_with_the_same_name_and_version_alone() {
        let source = lock(
            "version = 4\n",
            &[("foo", "1.0.0", Some(REGISTRY)), ("foo", "1.0.0", None)],
        );
        let owners = names(&["foo"]);
        assert_eq!(extract(&source, &owners).unwrap(), "1.0.0");

        let after = splice(&source, &owners, "1.1.0").unwrap();

        let expected = lock(
            "version = 4\n",
            &[("foo", "1.0.0", Some(REGISTRY)), ("foo", "1.1.0", None)],
        );
        assert_eq!(after, expected);
    }

    /// L3: the owners' shared version is the lock's version.
    #[test]
    fn extract_returns_the_version_every_owner_shares() {
        let source = lock(
            "version = 4\n",
            &[
                ("a", "0.3.0", None),
                ("serde", "1.0.0", Some(REGISTRY)),
                ("b", "0.3.0", None),
            ],
        );
        assert_eq!(extract(&source, &names(&["a", "b"])).unwrap(), "0.3.0");
    }

    /// L3: an owner with only a registry entry is missing, not matched by name.
    #[test]
    fn extract_names_an_owner_without_a_sourceless_entry() {
        let source = lock(
            "version = 4\n",
            &[("foo", "1.0.0", Some(REGISTRY)), ("bar", "1.0.0", None)],
        );
        assert_eq!(extract(&source, &names(&["bar"])).unwrap(), "1.0.0");
        assert_eq!(
            extract(&source, &names(&["foo"])).unwrap_err(),
            "no [[package]] entry for foo without a source; run cargo generate-lockfile"
        );
    }

    /// L3: two sourceless entries for one owner are ambiguous.
    #[test]
    fn extract_rejects_two_sourceless_entries_for_one_owner() {
        let unique = lock("version = 4\n", &[("foo", "1.0.0", None)]);
        assert_eq!(extract(&unique, &names(&["foo"])).unwrap(), "1.0.0");
        let source = lock(
            "version = 4\n",
            &[("foo", "1.0.0", None), ("foo", "2.0.0", None)],
        );
        assert_eq!(
            extract(&source, &names(&["foo"])).unwrap_err(),
            "more than one [[package]] entry for foo without a source"
        );
    }

    /// L3: owners that disagree have no one version to release from, and none is written.
    #[test]
    fn extract_and_splice_reject_owners_that_disagree() {
        let agree = lock(
            "version = 4\n",
            &[("a", "1.0.0", None), ("b", "1.0.0", None)],
        );
        assert_eq!(extract(&agree, &names(&["a", "b"])).unwrap(), "1.0.0");
        let source = lock(
            "version = 4\n",
            &[("a", "1.0.0", None), ("b", "1.2.0", None)],
        );
        let expected = "a is 1.0.0 but b is 1.2.0 in Cargo.lock";
        assert_eq!(extract(&source, &names(&["a", "b"])).unwrap_err(), expected);
        assert_eq!(
            splice(&source, &names(&["a", "b"]), "1.3.0").unwrap_err(),
            expected
        );
    }

    /// L4: lockfile v1 has no top-level version, keeps checksums in `[metadata]`,
    /// and names every dependency as `"name version"`.
    #[test]
    fn splice_handles_a_v1_lock_and_leaves_metadata_alone() {
        let metadata =
            format!("[metadata]\n\"checksum bar 1.0.0 ({REGISTRY})\" = \"0123456789abcdef\"\n");
        let v1 = |foo: &str| {
            format!(
                "[[package]]\nname = \"app\"\nversion = \"0.5.0\"\ndependencies = [\n \"bar 1.0.0 ({REGISTRY})\",\n \"foo {foo}\",\n]\n\n\
                 [[package]]\nname = \"bar\"\nversion = \"1.0.0\"\nsource = \"{REGISTRY}\"\n\n\
                 [[package]]\nname = \"foo\"\nversion = \"{foo}\"\ndependencies = [\n \"bar 1.0.0 ({REGISTRY})\",\n]\n\n\
                 {metadata}"
            )
        };
        let source = v1("1.0.0");
        let owners = names(&["foo"]);
        assert_eq!(extract(&source, &owners).unwrap(), "1.0.0");

        let after = splice(&source, &owners, "1.1.0").unwrap();

        assert_eq!(after, v1("1.1.0"));
        assert!(after.ends_with(&metadata), "got: {after}");
        assert_eq!(extract(&after, &owners).unwrap(), "1.1.0");
    }

    /// A bare `"name version"` reference is the owner; one with a source suffix is a
    /// foreign crate of the same name and must keep pointing at it.
    #[test]
    fn splice_bumps_bare_references_to_the_owner_but_not_ones_with_a_source() {
        let v4 = |foo: &str| {
            format!(
                "version = 4\n\n\
                 [[package]]\nname = \"app\"\nversion = \"0.1.0\"\ndependencies = [\n \"foo {foo}\",\n \"foo 1.0.0 ({REGISTRY})\",\n]\n\n\
                 [[package]]\nname = \"foo\"\nversion = \"{foo}\"\n\n\
                 [[package]]\nname = \"foo\"\nversion = \"1.0.0\"\nsource = \"{REGISTRY}\"\nchecksum = \"0123456789abcdef\"\n"
            )
        };
        let source = v4("1.0.0");
        let owners = names(&["foo"]);

        let after = splice(&source, &owners, "1.1.0").unwrap();

        assert_eq!(after, v4("1.1.0"));
    }

    /// L4: lockfile v3 and v4 differ only in the top-level version.
    #[test]
    fn splice_handles_v3_and_v4_locks() {
        for version_line in ["version = 3\n", "version = 4\n"] {
            let source = lock(
                version_line,
                &[("bar", "1.0.0", Some(REGISTRY)), ("foo", "0.1.0", None)],
            );
            let owners = names(&["foo"]);
            assert_eq!(
                extract(&source, &owners).unwrap(),
                "0.1.0",
                "{version_line}"
            );

            let after = splice(&source, &owners, "0.2.0").unwrap();

            let expected = lock(
                version_line,
                &[("bar", "1.0.0", Some(REGISTRY)), ("foo", "0.2.0", None)],
            );
            assert_eq!(after, expected, "{version_line}");
        }
    }

    /// L5: a single crate owns its own entry.
    #[test]
    fn owners_of_a_single_crate_is_its_name() {
        let dir = tree(&[("Cargo.toml", &literal("foo", "1.0.0"))]);
        assert_eq!(owners(dir.path()).unwrap(), names(&["foo"]));
    }

    /// L6: only members that inherit the workspace version own it, globs expanded,
    /// literal paths taken as is, and excluded paths dropped.
    #[test]
    fn owners_of_a_virtual_workspace_are_the_inheriting_members() {
        let root = "[workspace]\nmembers = [\"crates/*\", \"tools/pinned\"]\nexclude = [\"crates/skipped\"]\n\n[workspace.package]\nversion = \"0.4.0\"\n";
        let dir = tree(&[
            ("Cargo.toml", root),
            ("crates/a/Cargo.toml", &member("a")),
            ("crates/b/Cargo.toml", &member("b")),
            ("crates/skipped/Cargo.toml", &member("skipped")),
            ("crates/README.md", "not a member\n"),
            ("tools/pinned/Cargo.toml", &literal("pinned", "9.0.0")),
        ]);
        assert_eq!(owners(dir.path()).unwrap(), names(&["a", "b"]));
    }

    /// L7: a root crate that inherits the workspace version owns it too.
    #[test]
    fn owners_include_a_root_crate_that_inherits_the_workspace_version() {
        let root = "[workspace]\nmembers = [\"crates/*\"]\n\n[workspace.package]\nversion = \"0.4.0\"\n\n[package]\nname = \"root\"\nversion.workspace = true\n";
        let dir = tree(&[("Cargo.toml", root), ("crates/a/Cargo.toml", &member("a"))]);
        assert_eq!(owners(dir.path()).unwrap(), names(&["root", "a"]));
    }

    /// When the root releases both fields, the root crate and the inheritors own them.
    #[test]
    fn owners_of_a_root_releasing_both_fields_are_the_root_and_the_inheritors() {
        let root = "[workspace]\nmembers = [\"crates/*\"]\n\n[workspace.package]\nversion = \"0.4.0\"\n\n[package]\nname = \"root\"\nversion = \"0.4.0\"\n";
        let dir = tree(&[
            ("Cargo.toml", root),
            ("crates/a/Cargo.toml", &member("a")),
            ("crates/pinned/Cargo.toml", &literal("pinned", "9.0.0")),
        ]);
        assert_eq!(owners(dir.path()).unwrap(), names(&["root", "a"]));
    }

    /// A root that releases only `package.version` owns only its own entry.
    #[test]
    fn owners_of_a_root_releasing_package_version_ignore_members() {
        let root = "[workspace]\nmembers = [\"crates/*\"]\n\n[package]\nname = \"root\"\nversion = \"0.4.0\"\n";
        let dir = tree(&[("Cargo.toml", root), ("crates/a/Cargo.toml", &member("a"))]);
        assert_eq!(owners(dir.path()).unwrap(), names(&["root"]));
    }

    /// `**` matches any depth, including none.
    #[test]
    fn owners_expand_a_recursive_glob() {
        let root =
            "[workspace]\nmembers = [\"crates/**\"]\n\n[workspace.package]\nversion = \"0.4.0\"\n";
        let dir = tree(&[
            ("Cargo.toml", root),
            ("crates/a/Cargo.toml", &member("a")),
            ("crates/nested/b/Cargo.toml", &member("b")),
            ("crates/nested/Cargo.toml", &literal("nested", "9.0.0")),
            ("crates/Cargo.toml", &literal("group", "9.0.0")),
        ]);
        assert_eq!(owners(dir.path()).unwrap(), names(&["a", "b"]));
    }

    #[test]
    fn owners_require_the_manifest_next_to_the_lock() {
        let dir = tree(&[("Cargo.lock", "version = 4\n")]);
        assert_eq!(
            owners(dir.path()).unwrap_err(),
            "Cargo.lock needs the Cargo.toml next to it, which was not found"
        );
    }

    #[test]
    fn owners_name_a_member_without_a_manifest() {
        let root = "[workspace]\nmembers = [\"crates/*\", \"tools/gone\"]\n\n[workspace.package]\nversion = \"0.4.0\"\n";
        let dir = tree(&[
            ("Cargo.toml", root),
            ("crates/a/Cargo.toml", &member("a")),
            ("crates/empty/.keep", ""),
        ]);
        assert_eq!(
            owners(dir.path()).unwrap_err(),
            "workspace member crates/empty has no Cargo.toml"
        );
    }

    #[test]
    fn owners_reject_a_workspace_version_nothing_inherits() {
        let root =
            "[workspace]\nmembers = [\"crates/*\"]\n\n[workspace.package]\nversion = \"0.4.0\"\n";
        let dir = tree(&[
            ("Cargo.toml", root),
            ("crates/pinned/Cargo.toml", &literal("pinned", "9.0.0")),
        ]);
        assert_eq!(
            owners(dir.path()).unwrap_err(),
            "nothing in Cargo.lock carries workspace.package.version"
        );
    }

    #[test]
    fn owners_pass_the_manifests_own_errors_through() {
        let dir = tree(&[("Cargo.toml", "[package]\nname = \"foo\"\n")]);
        assert_eq!(
            owners(dir.path()).unwrap_err(),
            "Cargo.toml: no package.version or workspace.package.version"
        );
        let dir = tree(&[("Cargo.toml", &literal("foo", "1.0.0"))]);
        assert_eq!(owners(dir.path()).unwrap(), names(&["foo"]));
    }

    /// A root package that inherits the workspace version, with `deps` appended.
    fn root_with(deps: &str) -> String {
        format!("[package]\nname = \"root\"\nversion.workspace = true\n\n[workspace]\n\n[workspace.package]\nversion = \"0.4.0\"\n{deps}")
    }

    /// L15: Cargo makes a path dependency inside the root a member, in every
    /// dependency table, under `[target]` too, and in full-table form.
    #[test]
    fn owners_include_path_dependencies_inside_the_root_in_full_table_form() {
        let root = root_with(
            "\n[dev-dependencies.tester]\npath = \"tools/tester\"\n\n[target.'cfg(unix)'.dependencies.unixy]\npath = \"platform/unixy\"\n",
        );
        let dir = tree(&[
            ("Cargo.toml", &root),
            ("tools/tester/Cargo.toml", &member("tester")),
            ("platform/unixy/Cargo.toml", &member("unixy")),
        ]);
        assert_eq!(
            owners(dir.path()).unwrap(),
            names(&["root", "tester", "unixy"])
        );
    }

    /// Path dependencies are members wherever they appear: inline, in
    /// `[build-dependencies]`, and in a member's own manifest.
    #[test]
    fn owners_follow_path_dependencies_of_members_recursively() {
        let root = root_with("\n[build-dependencies]\na = { path = \"crates/a\" }\n");
        let a = format!(
            "{}\n[dependencies]\nb = {{ path = \"../b\" }}\nserde = \"1\"\n",
            member("a")
        );
        let dir = tree(&[
            ("Cargo.toml", &root),
            ("crates/a/Cargo.toml", &a),
            ("crates/b/Cargo.toml", &member("b")),
        ]);
        assert_eq!(owners(dir.path()).unwrap(), names(&["root", "a", "b"]));
    }

    /// Cargo ignores a path dependency outside the workspace root; one given as an
    /// absolute path inside it is still a member.
    #[test]
    fn owners_ignore_path_dependencies_outside_the_root() {
        let base = TempDir::new().unwrap();
        let inside = base.path().join("ws/inside");
        let root = root_with(&format!(
            "\n[dependencies]\ninside = {{ path = \"{}\" }}\nouter = {{ path = \"../outer\" }}\n",
            inside.display()
        ));
        for (relative, contents) in [
            ("ws/Cargo.toml", root.as_str()),
            ("ws/inside/Cargo.toml", &member("inside")),
            ("outer/Cargo.toml", &member("outer")),
        ] {
            let path = base.path().join(relative);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, contents).unwrap();
        }
        assert_eq!(
            owners(&base.path().join("ws")).unwrap(),
            names(&["root", "inside"])
        );
    }

    /// `workspace.exclude` removes path dependencies under it, as it does globbed members.
    #[test]
    fn owners_ignore_path_dependencies_under_an_excluded_path() {
        let root = "[package]\nname = \"root\"\nversion.workspace = true\n\n[workspace]\nexclude = [\"vendor\"]\n\n[workspace.package]\nversion = \"0.4.0\"\n\n[dependencies]\ninner = { path = \"inner\" }\nvendored = { path = \"vendor/vendored\" }\n";
        let dir = tree(&[
            ("Cargo.toml", root),
            ("inner/Cargo.toml", &member("inner")),
            ("vendor/vendored/Cargo.toml", &member("vendored")),
        ]);
        assert_eq!(owners(dir.path()).unwrap(), names(&["root", "inner"]));
    }

    /// Cargo keeps a member listed by its literal path, and the path dependencies
    /// under it, even inside an excluded directory; a glob does not override exclude.
    #[test]
    fn owners_keep_a_literal_member_inside_an_excluded_path() {
        let root = "[workspace]\nmembers = [\"crates/keep\", \"crates/*\"]\nexclude = [\"crates\"]\n\n[workspace.package]\nversion = \"0.4.0\"\n";
        let kept = format!(
            "{}\n[dependencies]\nnested = {{ path = \"nested\" }}\n",
            member("keep")
        );
        let dir = tree(&[
            ("Cargo.toml", root),
            ("crates/keep/Cargo.toml", &kept),
            ("crates/keep/nested/Cargo.toml", &member("nested")),
            ("crates/other/Cargo.toml", &member("other")),
        ]);
        assert_eq!(owners(dir.path()).unwrap(), names(&["keep", "nested"]));
    }

    /// Two crates that depend on each other by path are visited once each.
    #[test]
    fn owners_stop_at_a_path_dependency_cycle() {
        let root = root_with("\n[dependencies]\na = { path = \"a\" }\n");
        let a = format!(
            "{}\n[dependencies]\nb = {{ path = \"../b\" }}\n",
            member("a")
        );
        let b = format!(
            "{}\n[dependencies]\na = {{ path = \"../a\" }}\nroot = {{ path = \"..\" }}\n",
            member("b")
        );
        let dir = tree(&[
            ("Cargo.toml", &root),
            ("a/Cargo.toml", &a),
            ("b/Cargo.toml", &b),
        ]);
        assert_eq!(owners(dir.path()).unwrap(), names(&["root", "a", "b"]));
    }

    /// A listed member that is also a path dependency is one member, not two.
    #[test]
    fn owners_list_an_explicit_member_that_is_also_a_path_dependency_once() {
        let root = "[package]\nname = \"root\"\nversion.workspace = true\n\n[workspace]\nmembers = [\"crates/*\"]\n\n[workspace.package]\nversion = \"0.4.0\"\n\n[dependencies]\na = { path = \"crates/a\" }\n";
        let a = format!(
            "{}\n[dependencies]\nb = {{ path = \"../b\" }}\nc = {{ path = \"../../c\" }}\n",
            member("a")
        );
        let dir = tree(&[
            ("Cargo.toml", root),
            ("crates/a/Cargo.toml", &a),
            ("crates/b/Cargo.toml", &member("b")),
            ("c/Cargo.toml", &member("c")),
        ]);
        assert_eq!(owners(dir.path()).unwrap(), names(&["root", "a", "b", "c"]));
    }

    /// `dep = { workspace = true }` takes its path from `[workspace.dependencies]`,
    /// resolved against the root.
    #[test]
    fn owners_follow_a_path_inherited_from_workspace_dependencies() {
        let root = "[workspace]\nmembers = [\"crates/a\"]\n\n[workspace.package]\nversion = \"0.4.0\"\n\n[workspace.dependencies]\nshared = { path = \"libs/shared\" }\nunused = { path = \"libs/unused\" }\n";
        let a = format!("{}\n[dependencies]\nshared.workspace = true\n", member("a"));
        let dir = tree(&[
            ("Cargo.toml", root),
            ("crates/a/Cargo.toml", &a),
            ("libs/shared/Cargo.toml", &member("shared")),
            ("libs/unused/Cargo.toml", &member("unused")),
        ]);
        assert_eq!(owners(dir.path()).unwrap(), names(&["a", "shared"]));
    }

    #[test]
    fn owners_name_a_path_dependency_without_a_manifest() {
        let root = root_with("\n[dependencies]\nsub = { path = \"./sub/\" }\n");
        let dir = tree(&[("Cargo.toml", &root), ("sub/src/lib.rs", "")]);
        assert_eq!(
            owners(dir.path()).unwrap_err(),
            "workspace member sub has no Cargo.toml"
        );
    }

    #[test]
    fn owners_name_a_members_pattern_that_cannot_be_expanded() {
        let root =
            "[workspace]\nmembers = [\"crates/[a\"]\n\n[workspace.package]\nversion = \"0.4.0\"\n";
        let dir = tree(&[("Cargo.toml", root), ("crates/a/Cargo.toml", &member("a"))]);
        let err = owners(dir.path()).unwrap_err();
        assert!(err.contains("crates/[a"), "got: {err}");
    }
}
