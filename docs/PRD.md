# Product Requirements Document

**Project**: logcraft
**Last Updated**: 2026-11-18
**Status**: Active

## Vision

**logcraft is the release contract for repositories where many authors, people
and coding agents, change code in parallel.** Every change carries its own
user-facing note, written by whoever made the change and approved by a human in
review. One command turns the approved notes into a version and a changelog,
and nothing is guessed along the way.

`CHANGELOG.md` is a single file that every contributor edits, which makes it
the most reliably conflict-prone file in a repository: two pull requests that
each add a line under `## Unreleased` conflict by construction. With five agents
opening PRs from five worktrees, that conflict is no longer occasional; it is
on every rebase. logcraft removes the shared file from the contribution path.
Each change ships a small YAML entry under its own filename, so two authors
never touch the same bytes. At release time a single command reads every
pending entry, derives the semver bump from them, prepends one formatted
section to the changelog, and stamps the version into the project's manifests.

Writing an entry is now nearly free: the agent that made the change writes it.
What is scarce is **correctness** (the entry exists, the type and bump are
right) and **reviewer attention**. logcraft's job is to make the first
checkable by a machine, so that the second goes only to wording and judgment.
See [ADR-013](./adr/ADR-013-agents-are-first-class-users.md).

## Target Users

See [`personas.md`](./personas.md). Four jobs, one human today:

- **Solo crate maintainer** (`mekanics/logcraft`).
- **Workspace maintainer** (`mekanics/n8n-nodes-harvest`). The 10-star (one
  root command versions every package) stays a [non-goal](#non-goals) for now;
  #68 decides whether to revisit it.
- **Coding agent in a worktree**: no TTY, throwaway sandbox, several running in
  parallel. Writes most entries in this repository.
- **Reviewer of agent PRs**: reads the entry as the user-facing summary of a
  PR.

CI is a consumer of the same non-interactive contract the agent uses, not a
separate persona.

## Goals

1. Make changelog contribution conflict-free by construction — no two entries
   ever occupy the same file, however many authors work in parallel. See
   [ADR-001](./adr/ADR-001-file-per-entry-changelog-fragments.md).
2. Derive the next semver version from the pending entries rather than from a
   human judgement call at release time, and write it into the manifests the
   project publishes from. See
   [ADR-008](./adr/ADR-008-bidirectional-version-files.md).
3. Make a correct entry the easy path for any author: five fields, three of
   them auto-filled, one command, no prompt that a non-interactive caller
   cannot answer.
4. Let a project shape the CHANGELOG to its own conventions (section names,
   ordering) without forking the tool. See
   [ADR-003](./adr/ADR-003-type-definitions-map-for-entry-types.md).
5. **Every command works without a TTY.** A missing input is an error that
   names the flag; it never blocks. Every read command has `--format json`,
   whose output is valid JSON or empty. A `--dry-run` touches nothing.
6. **The tool decides whether a change needs an entry.** Which paths need an
   entry is project config; `logcraft check` enforces it, along with entry
   validity, in CI and git hooks. Prose in `AGENTS.md` describes the policy; it
   is not where the policy lives.

## Non-Goals

- **Parsing git commit messages.** logcraft does not infer entries from
  conventional commits. An entry is written deliberately because the audience
  of a changelog is not the audience of a commit log, and agent-written commit
  logs make that gap wider, not narrower. "Deliberately" means written by the
  author of the change, human or agent, and approved by a human in review.
- **Writing entries for the author.** No LLM, no diff summarization, no
  network access, behind a flag or otherwise. logcraft checks what the author
  wrote. See [ADR-013](./adr/ADR-013-agents-are-first-class-users.md).
- **An MCP server or other agent-only interface.** A CLI that never prompts
  without a TTY, has JSON output, and has stable exit codes is the agent
  interface. A second surface would be a second contract to keep in sync.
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
  version for one project. Under review in #68.
- **Archiving bundled entries.** Entries are deleted once bundled; the
  changelog and git history are the record. See
  [ADR-002](./adr/ADR-002-flat-changelogs-directory.md).

## Features

Shipped features are described as they behave on `main`. Planned work is
marked with its issue.

### Entry authoring

- `logcraft gen` creates one YAML entry in `.changelogs/`.
- Prompts for title, type, and bump happen only at a terminal. `--title` and
  `--type` suffice: `--bump` defaults to the type's bump. A missing flag
  without a terminal exits 2 and names it.
- Author resolution: `--author` → `default_author` → `GIT_AUTHOR_NAME` →
  the effective `git config user.name` → prompt. A blank value from any
  source counts as unset and is never written. With `require_author` left
  false, no name and no terminal writes the entry with no author; at a
  terminal an empty answer does the same. With `require_author: true`, no
  name and no terminal exits 2 and names `--author`, and at a terminal
  `gen` asks until the answer is non-blank.
- Issue reference auto-detected from the current git branch
  (`feat/123-…` → `#123`, `fix/GH-456-…` → `#456`, `feat/PROJ-101-…` →
  `PROJ-101`); overridable with `--issue`.
- Bump level is the entry type's configured or built-in default when `--bump`
  is omitted, and that same default is pre-selected when the picker still runs.
- Filenames are `<timestamp>-<issue>-<slug>.yml`, which keeps them unique per
  change and sorts them chronologically.
- Planned (#101): published JSON Schemas for entries and `config.yml`, so an
  author writing YAML by hand gets editor validation.

### Inspection

- `logcraft list [--format json]` — table of pending entries and
  [carried entries](./glossary.md) (in `.changelogs/prerelease/`), with type,
  bump, resolved heading, title, author, and issue reference. JSON is
  `{entries}` with `carried` on each entry.
- `logcraft status [--format json]` — count of pending entries, a per-type
  breakdown, count of carried entries (`carried`), and the resulting next
  version. With nothing pending or carried, `bump` and `next_version` are
  null. An unparseable current version, or carried entries on a stable current
  version, exits non-zero and prints nothing.
- `logcraft version [--pre <ID>] [--format json]` — text prints the next
  version string alone, for use in CI expressions. `--pre <ID>` computes the
  next prerelease version. JSON prints `current_version`, `next_version`, and
  `bump`. Nothing pending (or carried for a final release), an unparseable
  current version, carried entries on a stable current version, or a computed
  prerelease not newer than the current version exits non-zero and prints
  nothing.

### Policy

- `logcraft check [--base <ref>] [--allow-missing] [--format text|json]`
  validates every pending and carried entry: it must parse, have a non-empty title, have
  an author when `require_author` is true, have a built-in or defined type,
  and have a bump no lower than its type's default. With `--base`, and an
  `entry_required.paths` config, it fails a change that touches those paths
  without adding an entry, lists the matching paths, and prints the
  `logcraft gen` command to run. Opt out with a `Changelog: skip` commit
  trailer, or `--allow-missing` (entries are still validated). Exit 0 when
  release-ready, 1 when a rule fails, 2 when it could not check; it never
  passes when it cannot compute the diff. JSON is `{ok, entries,
  entry_required, remedy}`. See
  [ADR-014](./adr/ADR-014-logcraft-check.md).
- Planned (#102): `logcraft agents` prints the `AGENTS.md` changelog section
  for this project, generated from its config.

### Release bundling

- `logcraft bundle [--pre <ID>] [VERSION]` — groups entries by type, orders and titles the
  sections from configuration, ensures the changelog file opens with
  `# Changelog`, prepends the result after that [file
  heading](./glossary.md) (`changelog_path`, default `CHANGELOG.md`), and
  writes the next version into every listed [version
  file](./glossary.md).
- Version resolution: explicit argument, otherwise the current version bumped
  by the highest bump level among pending plus carried entries. The explicit
  argument is parsed as `X.Y.Z`, `X.Y.Z.B` when every listed file is MSBuild,
  or a prerelease such as `1.0.0-rc.1`; a non-version or build metadata (`+…`)
  is an error. `--pre <ID>` computes the next prerelease `T-ID.k` (`ID` must
  match `^[A-Za-z][0-9A-Za-z-]*$`, else exit 2; combining `--pre` with an
  explicit `VERSION` also exits 2). A prerelease current version such as
  `1.0.0-rc.1` is read, and a plain bump graduates it: `1.0.0-rc.1` + any bump
  → `1.0.0`. A prerelease bundle lists pending entries only and, unless
  `--keep` is passed, moves them byte-identical into `.changelogs/prerelease/`
  as carried entries; the final `bundle` lists carried plus pending entries
  and, unless `--keep` is passed, deletes both and removes
  `.changelogs/prerelease/` if empty. Carried entries with a stable current
  version is an error for `status`, `version`, and computed `bundle` (an
  explicit `bundle X.Y.Z` is the escape hatch). With empty `version_files`, a
  prerelease bundle prints `Set current_version: "<v>" in .changelogs/config.yml`.
  Until #138, pyproject needs the `1.0.0-rc.1` form for reading, MSBuild
  `<VersionSuffix>` is refused, and writing a prerelease to `pyproject.toml`
  or an MSBuild file exits 1 (`<path>: prerelease versions are not supported in
  this format yet`). See [ADR-021](./adr/ADR-021-prerelease-versions.md). A
  non-empty `version_files` list
  is an exact set: every path must be a known filename or MSBuild extension
  (`Cargo.toml`, `Cargo.lock`, `package.json`, `pyproject.toml`,
  `*.csproj` / `*.fsproj` / `*.vbproj`, `Directory.Build.props`),
  CWD-relative, present, and parseable. `Cargo.lock` needs the `Cargo.toml`
  next to it. The version field is addressed by its position in the file, so
  an inherited member, `dynamic`, `VersionSuffix`, or self-contradicting
  version is rejected rather than guessed at. See
  [ADR-009](./adr/ADR-009-table-addressed-version-fields.md),
  [ADR-018](./adr/ADR-018-cargo-lock-and-workspace-versions.md),
  [ADR-011](./adr/ADR-011-versions-are-x-y-z-plus-msbuild-build.md), and
  [ADR-012](./adr/ADR-012-msbuild-version-files.md).
- `--dry-run` prints the section (prefixed with `# Changelog` when that file
  heading would be injected), the version-file writes, and the files that
  would be moved or deleted, and writes nothing.
- `commit: true` in config makes markdown `bundle` create one git commit of
  the files it touched (including both sides of each move when the entry was
  tracked). Default false; no tag, no push.
- `--keep` writes the changelog and version files but keeps entries unreleased.
  A prerelease leaves pending entries in place. A final release moves carried
  entries back to `.changelogs/` and removes `.changelogs/prerelease/` if those
  moves leave it empty.
- `--format json` emits the structured release payload instead of markdown
  and writes nothing: no changelog, no version files, no entry moves or
  deletions.

### Project setup

- `logcraft init` creates `.changelogs/` and a default `config.yml`. Idempotent:
  an existing config is never overwritten.
- Configuration is optional in full — every field has a working default.

## Success Metrics

The project ships no telemetry, so these are observed in the repositories that
adopt it rather than reported by the tool.

- Zero `CHANGELOG.md` merge conflicts across concurrent pull requests in an
  adopting repository, including several agent PRs open at once.
- A release requires no hand-editing of the generated section before it is
  committed.
- A fresh agent session given only `logcraft --help` and the `AGENTS.md`
  section creates a valid entry on the first try.
- No command reads stdin when stdin is not a TTY.
- Zero merged pull requests that are missing an entry their config requires.
- `logcraft version` is safe to embed directly in a CI expression — exact
  output, no decoration, non-zero exit on any failure.

## Constraints

- **Single static binary, no runtime, no network.** No interpreter, package
  manager, service, or model dependency at run time. Distribution is tracked
  in #46. crates.io with `cargo binstall` (#51) and the npm package
  `logcraft-cli` (#60) have shipped. The npm channel adds a small Node
  launcher while the `logcraft` binary itself stays runtime-free
  ([ADR-022](./adr/ADR-022-npm-distribution-with-platform-packages.md)). The
  next channels are the ones that need no Rust toolchain in a project or a
  throwaway sandbox, in this order: a GitHub Action that runs `check` (#58)
  and PyPI wheels (#61). The npm and PyPI packages are named `logcraft-cli`,
  because `logcraft` is taken on both registries; the binary stays `logcraft`.
  OS package managers such as Homebrew and apt are parked until a project or a
  user needs one.
- **`git` is an optional external process.** Issue and author detection shell
  out to `git` and degrade to a prompt at a terminal, to no author, or to a
  missing-flag error under `require_author`.
  `commit: true` is the exception: git missing, CWD not the work-tree root,
  or unrelated dirty files are a hard error for that project's markdown
  `bundle`. `logcraft check --base` is the second exception: it needs git
  2.22 or later, and without it `check` exits 2 and never passes. `check`
  without `--base` does not run git.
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
- **Product docs are committed.** This PRD, the SAD, the glossary, the
  personas, and the ADRs live in `docs/` in git, so every worktree, contributor,
  and agent reads the same version.

## Open Questions

- **Workspace versioning vs non-goal.** CEO review held the non-goal for the
  `changelog_path` sprint (Hold Scope). Spike #68 decides between documenting
  per-package configs, documenting lockstep versioning, or a new epic.
