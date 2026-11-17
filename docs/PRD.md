# Product Requirements Document

**Project**: logcraft
**Last Updated**: 2026-08-25
**Status**: Active

## Vision

`CHANGELOG.md` is a single file that every contributor edits, which makes it the
most reliably conflict-prone file in a repository: two pull requests that each
add a line under `## Unreleased` conflict by construction, and the conflict is
resolved by hand on every rebase. logcraft removes the shared file from the
contribution path. Each change ships a small YAML entry under its own filename,
so two contributors never touch the same bytes. At release time a single
command reads every pending entry, derives the semver bump from them, and
prepends one formatted section to `CHANGELOG.md`.

## Target Users

See [`personas.md`](./personas.md). Two jobs, one human today: solo crate
maintainer (`mekanics/logcraft`) and workspace maintainer
(`mekanics/n8n-nodes-harvest`). CI is a consumer, not a persona.

The workspace maintainer’s 10-star (one root command versions every
package) remains in [`personas.md`](./personas.md). CEO review held the
[monorepo non-goal](#non-goals) for this sprint: `changelog_path` is one
changelog file per repo.

## Goals

1. Make changelog contribution conflict-free by construction — no two entries
   ever occupy the same file. See
   [ADR-001](./adr/ADR-001-file-per-entry-changelog-fragments.md).
2. Derive the next semver version from the pending entries rather than from a
   human judgement call at release time.
3. Keep the entry format small enough that writing one is cheaper than editing
   `CHANGELOG.md` would have been — five fields, three of them auto-filled.
4. Let a project shape the CHANGELOG to its own conventions (section names,
   ordering) without forking the tool. See
   [ADR-003](./adr/ADR-003-type-definitions-map-for-entry-types.md).
5. Be scriptable from CI: exact-output commands, a JSON format, and a
   `--dry-run` that touches nothing.

## Non-Goals

- **Parsing git commit messages.** logcraft does not infer entries from
  conventional commits. An entry is written deliberately, because the audience
  of a changelog is not the audience of a commit log.
- **Performing releases.** Markdown `bundle` rewrites the version field in
  listed [version files](./glossary.md) so the changelog heading and the
  publish input match. Tagging, publishing, pushing, and dependency-range
  edits stay out. See
  [ADR-008](./adr/ADR-008-bidirectional-version-files.md).
- **Editing existing CHANGELOG history.** Bundling [prepends](./glossary.md)
  after the [file heading](./glossary.md). Previously released `##` sections
  are never rewritten. See
  [ADR-007](./adr/ADR-007-changelog-file-heading.md).
- **Monorepo / multi-package versioning.** One entry directory resolves to one
  version for one project.
- **Archiving bundled entries.** Entries are deleted once bundled; the
  changelog and git history are the record. See
  [ADR-002](./adr/ADR-002-flat-changelogs-directory.md).

## Features

### Entry authoring

- `logcraft gen` creates one YAML entry in `.changelogs/`.
- Interactive prompts for title, type, and bump level when flags are omitted;
  fully non-interactive when `--title` and `--type` are supplied.
- Author resolution: `--author` → `default_author` in config →
  `GIT_AUTHOR_NAME` → `git config --global user.name` → prompt.
- Issue reference auto-detected from the current git branch
  (`feat/123-…` → `#123`, `fix/GH-456-…` → `#456`, `feat/PROJ-101-…` →
  `PROJ-101`); overridable with `--issue`.
- Bump level pre-selected from the entry type's configured or built-in default.
- Filenames are `<timestamp>-<issue>-<slug>.yml`, which keeps them unique per
  change and sorts them chronologically.

### Inspection

- `logcraft list` — table of pending entries with type, bump, resolved
  heading, title, author, and issue reference.
- `logcraft status` — count of pending entries, a per-type breakdown, and the
  resulting next version.
- `logcraft version` — the next version string alone on stdout, nothing else,
  for use in CI expressions.

### Release bundling

- `logcraft bundle [VERSION]` — groups entries by type, orders and titles the
  sections from configuration, ensures the changelog file opens with
  `# Changelog`, prepends the result after that [file
  heading](./glossary.md) (`changelog_path`, default `CHANGELOG.md`), and
  writes the next version into every listed [version
  file](./glossary.md).
- Version resolution: explicit argument, otherwise the current version bumped
  by the highest bump level among pending entries. The explicit argument is
  parsed as `X.Y.Z`, or `X.Y.Z.B` when every listed file is MSBuild; a
  prerelease or a non-version is an error. A non-empty `version_files` list
  is an exact set: every path must be a known filename or MSBuild extension
  (`Cargo.toml`, `package.json`, `pyproject.toml`, `*.csproj` / `*.fsproj` /
  `*.vbproj`, `Directory.Build.props`), CWD-relative, present, and parseable.
  The version field is addressed by its position in the file, so an
  inherited, `dynamic`, `VersionSuffix`, or self-contradicting version is
  rejected rather than guessed at. See
  [ADR-009](./adr/ADR-009-table-addressed-version-fields.md),
  [ADR-011](./adr/ADR-011-versions-are-x-y-z-plus-msbuild-build.md), and
  [ADR-012](./adr/ADR-012-msbuild-version-files.md).
- `--dry-run` prints the section (prefixed with `# Changelog` when that file
  heading would be injected), the version-file writes, and the files that
  would be deleted, and writes nothing.
- `commit: true` in config makes markdown `bundle` create one git commit of
  the files it touched. Default false; no tag, no push.
- `--keep` writes the CHANGELOG but leaves the entry files in place.
- `--format json` emits the structured release payload instead of markdown.

### Project setup

- `logcraft init` creates `.changelogs/` and a default `config.yml`. Idempotent:
  an existing config is never overwritten.
- Configuration is optional in full — every field has a working default.

## Success Metrics

The project ships no telemetry, so these are observed in the repositories that
adopt it rather than reported by the tool.

- Zero `CHANGELOG.md` merge conflicts across concurrent pull requests in an
  adopting repository.
- A release requires no hand-editing of the generated section before it is
  committed.
- Entry creation is a single command with at most three prompts.
- `logcraft version` is safe to embed directly in a CI expression — exact
  output, no decoration, non-zero exit on any failure.

## Constraints

- **Single static binary, no runtime.** Distributed via `cargo install`;
  no interpreter, package manager, or service dependency at run time.
- **`git` is an optional external process.** Issue and author detection shell
  out to `git` and degrade to a prompt or a default rather than failing.
  `commit: true` is the exception: git missing, CWD not the work-tree root,
  or unrelated dirty files are a hard error for that project's markdown
  `bundle`.
- **Operates on the current working directory.** All paths (`.changelogs/`,
  `changelog_path`, `version_files`) resolve relative to
  the process CWD. `changelog_path` must be CWD-relative (no absolute paths,
  no `..`). See [ADR-006](./adr/ADR-006-cwd-relative-changelog-path.md).
- **Configuration must stay backward compatible.** A config written for an
  earlier version must keep loading — every field is `#[serde(default)]`.
- **Dogfooding.** This repository is a logcraft project. Changelog lines are
  written with `logcraft gen` and released with `logcraft bundle`; format and
  config changes must not break this repository's own `.changelogs/`. See
  [ADR-005](./adr/ADR-005-dogfood-logcraft.md).

## Open Questions

- **Documentation drift.** `README.md` still documents a `changelogs/unreleased`
  - `changelogs/released/<version>/` layout, a `types:` config key, and entries
    being _moved_ on bundle. None of that matches the code since
    [ADR-002](./adr/ADR-002-flat-changelogs-directory.md) and
    [ADR-003](./adr/ADR-003-type-definitions-map-for-entry-types.md). The README
    needs a pass.
- **CLI name mismatch.** The clap command is registered as `changelog`
  (`src/main.rs`) while the binary and the docs are `logcraft`, so `--help`
  output and some error strings say the wrong name.
- **Workspace versioning vs non-goal.** Resolved by CEO review
  (`changelog-path` / `02-ceo-review.md`): **Hold Scope.** The non-goal
  stands. `changelog_path` is the repo’s one changelog file. Workspace
  versioning remains the persona 10-star and is not this sprint.
- **Distribution.** Only `cargo install` is documented. Whether prebuilt
  binaries or a Homebrew tap are in scope is undecided.
