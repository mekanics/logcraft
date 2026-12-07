# ADR-018: `Cargo.lock` is a version file, and a root `Cargo.toml` releases one version

**Date**: 2026-12-07
**Status**: Accepted
**Deciders**: Project maintainer
**Amends**: [ADR-009](./ADR-009-table-addressed-version-fields.md), [ADR-017](./ADR-017-release-pipeline-with-dist.md)

## Context

`bundle` writes the next version into every file in `version_files`. A Rust project also records its own version in `Cargo.lock`. After `bundle`, the lock is stale, and a build with `--locked` fails. This repository worked around it with `cargo update -p logcraft --offline` after every `bundle`, and [ADR-017](./ADR-017-release-pipeline-with-dist.md) accepted that step as a risk (#70).

Cargo workspaces raise a second problem. [ADR-009](./ADR-009-table-addressed-version-fields.md) says a manifest carrying both `package.version` and `workspace.package.version` reads `package.version`, and that `version.workspace = true` is a hard error. So a literal `package.version` silently won, and members that inherit the workspace version were left behind. A root `[package]` that inherits was rejected.

Two decisions follow. D1: how the lock is kept in step. D2: which version a root `Cargo.toml` releases.

## Options Considered

### D1: keeping `Cargo.lock` in step

1. **Update the sibling lock automatically.** Rejected. logcraft would write a file the config never named, and `version_files` would stop being an exact set ([ADR-008](./ADR-008-bidirectional-version-files.md)).
2. **Shell out to `cargo update -p … --offline`.** Rejected. It needs cargo in every release environment, and it can fail offline for git dependencies.
3. **List `Cargo.lock` in `version_files` and edit it as a version file.** Chosen.

### D2: the version a root `Cargo.toml` releases

1. **Keep "package wins".** Rejected. It silently leaves inheriting members behind.
2. **Bump both fields when they differ.** Rejected. It is a guess about which one is current.
3. **Release one version, and fail when two literals disagree.** Chosen. This is the rule already used for `pyproject.toml` and MSBuild: nothing is guessed.

## Decision

### D1: `Cargo.lock` is a version file

List it next to `Cargo.toml`:

```yaml
version_files:
  - Cargo.toml
  - Cargo.lock
```

logcraft reads the `Cargo.toml` next to the lock and never writes `Cargo.toml` through the lock. That manifest decides which crates carry the released version, the _owners_:

- If it releases `package.version`, the owner is its `[package] name`.
- If it releases the workspace version, the owners are every workspace member whose manifest has `version.workspace = true`, plus the root crate if it inherits too. Members are as Cargo defines them: `workspace.members` (globs expanded, `exclude` honoured) plus path dependencies inside the workspace root.
- If it releases both, the owners are the root crate and every inheriting member.

Two rules choose the lock lines to change:

- **No `source`.** Only a `[[package]]` entry with an owner's name and no `source` is changed. Path and workspace crates have no `source`. A registry or git crate with the same name and version is never touched.
- **`"name old-version"` references.** A dependency reference in another entry that reads exactly `"name old-version"` is updated too. Version 1 always writes them. Versions 2 to 4 write them only when two packages share a name. A reference with a source suffix, such as `"name 1.0.0 (registry+…)"`, is left alone: it names a foreign crate. When the new version equals that of the one foreign crate with the name, its bare `"name new-version"` references would become ambiguous, so they gain its source without the `#` fragment, which is the form Cargo writes.

Every other line of the lock stays byte-identical. Lockfile versions 1 to 4 work.

Reading or writing the lock fails closed: exit 1 and nothing written, with `Invalid version file: Cargo.lock: …`. The errors fire when the file is opened, so `version`, `status` and `bundle --dry-run` report them too. Among the causes:

- `Cargo.lock needs the Cargo.toml next to it, which was not found`
- `no [[package]] entry for <name> without a source; run cargo generate-lockfile`
- `more than one [[package]] entry for <name> without a source`
- `workspace member <path> has no Cargo.toml`
- `{a} is {v1} but {b} is {v2} in Cargo.lock`, when the owners' entries carry different versions
- `nothing in Cargo.lock carries workspace.package.version`
- an error in the root manifest, which passes through with a `Cargo.toml: ` prefix, for example `Cargo.toml: package.version is inherited from the workspace (version.workspace = true); list the workspace root's Cargo.toml instead`

### D2: a root `Cargo.toml` releases exactly one version

This supersedes the two ADR-009 statements above.

- A literal `[package] version` and a literal `[workspace.package] version` must agree. If they do, `bundle` writes both. If they differ, it fails and names both values: `package.version is 1.0.0 but workspace.package.version is 2.0.0; set [package] version.workspace = true to release the workspace version, or remove [workspace.package] version if no member inherits it`.
- A root `[package]` with `version.workspace = true` releases `workspace.package.version`.
- A listed member `Cargo.toml` that inherits its version is rejected: `package.version is inherited from the workspace (version.workspace = true); list the workspace root's Cargo.toml instead`.

### Scope

Members are kept in step only when they inherit the version. Versioning workspace packages independently stays a non-goal (#68).

## Consequences

### Positive

- A release is `bundle` and a commit. The `cargo update -p logcraft --offline` step is gone, and the accepted risk in ADR-017 is closed.
- A workspace release moves the root, the inheriting members, and the lock together.
- Two disagreeing version fields in a root manifest are an error, not a silent choice.

### Negative / Trade-offs

- **Behaviour change.** A root `Cargo.toml` with two different literal versions used to release `package.version`. It now fails. Members that inherit used to be left behind. The change ships as a Bug Fixes entry, because the old result was a wrong release.
- A project that lists `Cargo.lock` must keep `Cargo.toml` beside it. Listing the lock alone is an error.
- A lock with no entry for an owner fails. The fix is `cargo generate-lockfile`.
- logcraft does not run cargo, so it cannot notice a dependency change that cargo would write into the lock. That stays cargo's job.

## Implementation Notes

- `src/version_file/cargo_toml.rs` decides which field or fields a manifest releases. `src/version_file/cargo_lock.rs` finds the owners and rewrites the lock. `Cargo.lock` is dispatched by filename.
- Path members are found by a breadth-first walk from the root and the listed members through the `path` of every entry in `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]`, and the same tables under `[target.<cfg>]`; a `workspace = true` entry takes its path from `[workspace.dependencies]`. Paths are normalized lexically, not canonicalized, so a missing one fails as `workspace member <path> has no Cargo.toml`; a path outside the root, or under `exclude` and not under a member that `workspace.members` names literally (as Cargo does), is skipped, and a visited set stops cycles.
- The lock is edited as TOML with the same decor-preserving replace as the manifests. References are rewritten in place inside each `dependencies` array.
- This repository adopts it in the same change: `.changelogs/config.yml` lists `Cargo.lock`, and step 3 of [docs/releasing.md](../releasing.md) is removed.
- Out of scope: independent versions per workspace package (#68), and rewriting a lock that cargo has not yet generated.
