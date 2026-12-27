# Software Architecture Document

**Project**: logcraft
**Last Updated**: 2026-11-18
**Version**: 1.0

## Overview

logcraft is a single-binary Rust CLI that turns a directory of small YAML
changelog entries into a formatted `CHANGELOG.md` section and a semver version
string. It has no server, no database, and no network access: the filesystem
under the current working directory is the entire persistence layer, and the
only external process it invokes is `git`.

This repository is itself a logcraft project ([ADR-005](./adr/ADR-005-dogfood-logcraft.md)):
its `.changelogs/` directory is both the project's pending changelog and the
in-tree compatibility test for entry and config format changes.

## Architecture Style

Layered monolith inside one binary. Three layers, with dependencies pointing
strictly downward:

1. **CLI layer** (`main.rs`) — argument parsing and process exit codes.
2. **Command layer** (`commands/`) — one module per subcommand, orchestration
   only: load inputs, decide, render, write, print.
3. **Domain layer** (`config`, `entry`, `check`, `schema`, `semver`, `version_file`, `format`, `git`, `error`) —
   the data model, the rules, and the IO adapters. Domain modules never call
   into the command layer and never print to stdout.

The command layer is deliberately thin so that the logic worth testing —
bump resolution, grouping, heading resolution, filename generation, version
file extract/splice — lives in the domain layer with unit tests alongside
them.

## System Components

```
                              argv
                                │
                                ▼
┌───────────────────────────────────────────────────────────────┐
│ main.rs                                                       │
│ clap Cli/Commands · flag parsing · Err → stderr + exit 2 or 1 │
└───────────────────────────────┬───────────────────────────────┘
                                │ one call per subcommand
┌───────────────────────────────▼───────────────────────────────┐
│ commands/                                                     │
│   init · gen · list · status · version                        │
│   check · agents · bundle                                     │
│   orchestration + all stdout; no domain rules                 │
└───┬────────────┬─────────────┬──────────────┬─────────────────┘
    │            │             │              │
    ▼            ▼             ▼              ▼
┌─────────┐ ┌──────────┐ ┌───────────┐ ┌───────────┐ ┌──────────┐ ┌────────┐
│config.rs│ │entry.rs  │ │semver.rs  │ │release.rs │ │format.rs │ │git.rs  │
│         │ │          │ │           │ │           │ │          │ │        │
│Config,  │ │Entry,    │ │Version,   │ │NextRelease│ │EntryView,│ │branch +│
│TypeDef, │ │EntryType,│ │resolve_   │ │next_      │ │*Output,  │ │issue   │
│load/save│ │BumpLevel,│ │bump       │ │release    │ │to_json,  │ │+ author│
│commit   │ │load/save,│ │           │ │           │ │render_md │ │+ commit│
│         │ │resolvers │ │           │ │           │ │          │ │        │
└────┬────┘ └────┬─────┘ └─────┬─────┘ └─────┬─────┘ └────┬─────┘ └───┬────┘
     │           │             │             │            │           │
     │           │             ▼             │            │           ▼
     │           │  ┌────────────────────┐   │            │   `git` subprocess
     │           │  │ version_file/      │   │            │
     │           │  │   mod.rs           │   │            │
     │           │  │     VersionFiles   │   │            │
     │           │  │     Format (enum)  │   │            │
     │           │  ├────────────────────┤   │            │
     │           │  │   cargo_toml.rs    │   │            │
     │           │  │   cargo_lock.rs    │   │            │
     │           │  │   package_json.rs  │   │            │
     │           │  │   pyproject.rs     │   │            │
     │           │  │   msbuild.rs       │   │            │
     │           │  │   toml_field.rs    │   │            │
     │           │  └─────────┬──────────┘   │            │
     │           │            │              │            │
     └───────────┴────────────┴──────────────┴────────────┘
                              │
                              ▼
                       ┌───────────┐
                       │ error.rs  │
                       │Changelog- │
                       │Error      │
                       └───────────┘

  Filesystem (CWD-relative):
    .changelogs/config.yml   — configuration
    .changelogs/*.yml|*.yaml — pending entries
    .changelogs/prerelease/*.yml|*.yaml — carried entries (from prior prereleases)
    changelog file           — output, prepend after file heading (default CHANGELOG.md)
    Cargo.toml · Cargo.lock · package.json · pyproject.toml · *.csproj · Directory.Build.props
                             — exact-set version files (read on open, write on markdown bundle)
```

## Technology Stack

| Concern               | Technology                | Rationale                                                                                                                                                                  |
| --------------------- | ------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Language / runtime    | Rust 2021, single binary  | No runtime to install for users. Distribution channels are tracked in #46 (PRD Constraints).                                                                               |
| CLI parsing           | `clap` 4 (derive)         | Derive keeps the command surface declarative and generates `--help` and `--version` for free.                                                                              |
| Config / entry format | `serde` + `serde_yaml`    | YAML is hand-editable and diff-friendly, which matters because entries are reviewed in PRs.                                                                                |
| Ordered type map      | `indexmap` 2              | Insertion order of `type_definitions` is meaningful — it drives the `gen` prompt order.                                                                                    |
| JSON output           | `serde_json`              | Machine-readable `list`, `status`, `version`, and `bundle` payloads.                                                                                                       |
| Dates                 | `chrono`                  | Local-time release dates and entry filename timestamps.                                                                                                                    |
| Prompts               | `dialoguer` 0.12          | Interactive fallback when `gen` flags are omitted at a terminal.                                                                                                           |
| Errors                | `thiserror` 2             | One error enum with `#[from]` conversions; every command returns `Result<(), ChangelogError>`.                                                                             |
| Pattern matching      | `regex` 1                 | Branch-name issue detection.                                                                                                                                               |
| Path globs            | `globset` 0.4             | `entry_required.paths` with `literal_separator(true)`: `*` stays in one directory, `**` crosses them. Compiled once into a `GlobSet`; no other crate gives these semantics.                                                                                                                                                 |
| TOML editing          | `toml_edit` 0.25          | Format-preserving reads and writes of `Cargo.toml` / `Cargo.lock` / `pyproject.toml` version fields, addressed by table path rather than pattern.                                      |
| XML editing           | `roxmltree` 0.21          | Read-only parse of MSBuild project/props files; `node.range()` drives a byte splice of the version text, same technique as `package.json`. One tiny transitive (`memchr`). |
| Tests                 | `tempfile`, `serial_test` | Command tests need a real directory and mutate the process CWD, so they must not run concurrently. No-TTY tests run the built binary.                                      |
| CI                    | GitHub Actions            | `Check` runs `make check` (fmt, clippy `-D warnings`), `make typecheck`, `make test`. `MSRV` runs `cargo check --locked --bins` on `rust-version`; `Package` runs `cargo publish --dry-run --locked`. `npm` runs unit tests and end-to-end tests against a local Verdaccio registry (all unit tests and npm, pnpm, Yarn, and Bun on Linux; all unit tests and npm and pnpm on macOS; publish and launcher unit tests and npm and pnpm on Windows). A Changelog workflow runs `logcraft check --base origin/<base>`. A dist-generated Release workflow runs on a `vX.Y.Z` tag; on a PR only its `plan` job runs. |
| Dependency updates    | Renovate                  | Dependency currency without manual bumps.                                                                                                                                  |

## Key Components

### `main.rs` — CLI surface

- **Responsibility**: define the clap `Cli` and `Commands` enums, parse argv,
  dispatch to exactly one command function, map `Err` to `eprintln!` + exit 2
  for a missing-flag invocation (`MissingFlags`) or a `check` that could not
  decide (`CannotCheck`), and exit 1 for every other error, including a
  failed check (`CheckFailed`). An error the command already reported on
  stdout (`already_reported()`: a failed text `check`) exits without the
  `eprintln!`.
- **Interfaces**: the process boundary — argv in, exit code out.
- **Data ownership**: none. It owns no state beyond the parsed arguments.

### `commands/` — one module per subcommand

- **Responsibility**: sequence the domain calls for a single user-facing
  operation, compute the whole result, then print it once.
- **Interfaces**: `pub fn run(...) -> Result<(), ChangelogError>`. `gen` takes
  `GenArgs`. `bundle` takes `BundleArgs`. `check` takes `CheckArgs`. `agents`
  takes `AgentsArgs`. `list`, `status`, and `version` take
  `OutputFormat`. `OutputFormat` lives in this layer: clap `ValueEnum` values
  `text` (alias `markdown`) and `json`. An unknown value is clap's exit 2,
  which names the accepted values. There is no fallback.
- **Data ownership**: none — every module loads what it needs and drops it.
- **Note**: this is the only layer permitted to write to stdout. A failure
  returns before that print, so stdout stays empty; the one exception is a
  failed `check`, which prints its report and then returns `CheckFailed`.
  `bundle` is the only module that writes the changelog file and that calls
  `VersionFiles::write`, and only on the text path; `init` is the only module
  that writes config.

### `config.rs` — configuration

- **Responsibility**: define `Config` and `TypeDef`, load `.changelogs/config.yml`
  (returning defaults when absent), and save it.
- **Interfaces**: `CHANGELOGS_DIR`, `load_config()`, `load_config_from(&Path)`,
  `save_config(&Config)`, `Config::prompt_types()`, `Config::changelog_path()`,
  `EntryRequired`.
- **Data ownership**: `.changelogs/config.yml`.
- **Constraint**: every field carries `#[serde(default)]`, so a missing file and
  a missing field behave identically. This is what keeps old configs loadable.
  `changelog_path` is CWD-relative; empty, absolute, and `..` values are
  `InvalidChangelogPath`. `commit` and `require_author` default false and are
  omitted from serialized output when false. `entry_required` is an
  `Option<EntryRequired>` (`paths: Vec<String>`), omitted when unset; absent or
  empty paths mean an entry is never required. See
  [ADR-006](./adr/ADR-006-cwd-relative-changelog-path.md),
  [ADR-008](./adr/ADR-008-bidirectional-version-files.md), and
  [ADR-014](./adr/ADR-014-logcraft-check.md).

### `entry.rs` — the entry model

- **Responsibility**: define `Entry`, `EntryType`, and `BumpLevel`; read and
  write entry files; and resolve per-type presentation against the config.
- **Interfaces**: `is_entry_file_name(&str)`, `scan_entries(&Path)` (strict:
  every candidate file as `Scanned::Entry`, `Unparseable`, or
  `MisnamedConfig`), `load_entries(&Path)` (built on it),
  `save_entry(&Path, &Entry)`, `generate_filename(&Entry)`,
  `known_types(&Config)`, `is_known_type`, `configured_default_bump`, and the
  three resolvers `resolve_heading`, `resolve_default_bump`, `resolve_order`.
- **Data ownership**: `.changelogs/*.yml` and `.changelogs/*.yaml` entry files.
- **Constraint**: `is_entry_file_name` is the one definition of an entry file:
  not hidden, not `config.yml` or `config.yaml`, and ending in `.yml` or
  `.yaml`. `scan_entries` and the entry requirement in `check.rs` both use it.
  `scan_entries` reports every entry file, plus a misnamed `config.yaml`, and
  never warns. `load_entries` returns the entries or
  `ChangelogError::UnreadableEntries`, which names every file that cannot be
  read (an unparseable entry, or `config.yaml`). It never skips an entry file: a
  skipped entry would leave a release without it and the file pending
  forever. `bundle`, `version`, `status` and `list` fail on it before any
  write. See [ADR-016](./adr/ADR-016-entry-files-fail-closed-and-yaml-is-an-entry-extension.md).
  `author` is `Option<String>`: a missing, null, or blank value loads as
  `None`, and `None` is omitted when the entry is written.

### `check.rs` — the `check` rules

- **Responsibility**: every rule `logcraft check` enforces, with no I/O.
- **Interfaces**: `Problem` (`code()`, `message()`), `entry_problems(&Entry, &Config)`,
  `PathPolicy::new(&[String])` / `matches(&str)` / `is_empty()`, `Requirement`,
  `requirement(&PathPolicy, &RangeChanges, allow_missing)`, `remedy(&Config)`.
- **Data ownership**: none.
- **Rule**: `PathPolicy` compiles `entry_required.paths` with `literal_separator(true)`,
  rejects absolute and `..` patterns through `config::cwd_relative`, and never
  matches a path under `.changelogs/`. Only an added `.changelogs/<name>.yml`
  or `.changelogs/<name>.yaml` satisfies the requirement. Parsing and file-name
  problems come from `scan_entries`, not from `entry_problems`. See
  [ADR-014](./adr/ADR-014-logcraft-check.md).

### `schema.rs` — JSON Schemas and the modeline

- **Responsibility**: the schema URLs and the `yaml-language-server` modeline
  that `gen` and `init` write as the first line of a file.
- **Interfaces**: `ENTRY_SCHEMA_URL`, `CONFIG_SCHEMA_URL`, `header_line(&str)`.
- **Data ownership**: none. `schemas/entry.schema.json` and
  `schemas/config.schema.json` are checked in and generated from `Entry` and
  `Config` by `schemars`, in test code only. A drift test fails when they
  differ from the types; `make schemas` regenerates them.
- **Constraint**: the URLs use `v{CARGO_PKG_VERSION}`. The schemas carry no
  version string. `schemars` and `jsonschema` are dev-dependencies. Runtime
  parsing does not read the modeline. See
  [ADR-015](./adr/ADR-015-json-schemas-are-the-documented-contract.md).

### `semver.rs` — versioning

- **Responsibility**: parse and bump versions, and resolve the release bump
  from a set of entries.
- **Interfaces**: `Version::parse` (`pub(crate)`), `Version::bump`,
  `resolve_bump(&[Entry])`. Callers that know the listed formats go through
  `VersionFiles::parse_version`.
- **Data ownership**: none. Current-version IO lives in `version_file/`.
- **Rule**: `resolve_bump` is `max()` over the entries' bump levels, which is
  correct because `BumpLevel` derives `Ord` with `Patch < Minor < Major`.
  `Version` is `major.minor.patch` plus an optional `build` component
  permitted only for MSBuild, plus optional prerelease identifiers
  (`pre: Vec<PreId>`, empty for a stable version). Build metadata (`+…`) is
  rejected. `Version` orders by semver §11, with a stable version above its
  own prereleases. A bump resets `build` to `0` when present and always
  returns a stable version; from a prerelease it graduates to the base when
  every component below the bump level is zero.
  See [ADR-011](./adr/ADR-011-versions-are-x-y-z-plus-msbuild-build.md) and
  [ADR-021](./adr/ADR-021-prerelease-versions.md).

### `release.rs` — the next release

- **Responsibility**: combine the current version and bump resolution into one
  `NextRelease` for `status`, `version`, and an automatic `bundle`.
- **Interfaces**: `NextRelease { current, source, bump, next }`,
  `next_release(&Config, &VersionFiles, &[Entry], &[Entry], Option<&PreTag>) -> Result<NextRelease, ChangelogError>`.
- **Data ownership**: none. It does not print and it does not open files;
  the caller passes the `VersionFiles` it already opened.
- **Rule**: `bump` is `None` iff there are no pending or carried entries, and
  `next` is `Some` iff `current` and `bump` are both `Some`. Carried entries
  count toward the bump, and carried entries with a stable current version is
  an error. A version source that
  exists but does not parse is `InvalidVersion`. `resolve_bump` still returns
  `Patch` for an empty slice; this module does not pass that through.
  Precedence of the version source is unchanged: `files.current()`, then
  `config.current_version` ([ADR-004](./adr/ADR-004-version-source-precedence.md)).

### `version_file/` — exact-set manifests

- **Responsibility**: admit the configured `version_files` list, snapshot each
  file's bytes, and surgically write the next version into every listed file.
- **Interfaces**: `VersionFiles::open(&[String])`, `current()`, `paths()`,
  `parse_version(&str)`, `write(&str)`. Empty list is a successful no-write
  handle (`current()` is `None`, `write` is a no-op, `parse_version` is
  three-part only).
- **Data ownership**: the CWD-relative manifest paths listed in config.
- **Structure**: `mod.rs` holds `VersionFiles` and a private `Format` enum that
  dispatches to one file per supported manifest — `cargo_toml.rs`,
  `cargo_lock.rs`, `package_json.rs`, `pyproject.rs`, `msbuild.rs` — with
  `toml_field.rs` holding the parse, read, and decor-preserving replace
  shared by the TOML adapters. Dispatch is filename first, then lowercase
  extension (`*.csproj` / `*.fsproj` / `*.vbproj`, plus `Directory.Build.props`
  by name). Each adapter exposes a paired `extract` + `splice`, and `splice`
  re-derives the same field `extract` read so the two cannot disagree.
- **Rule**: fail closed — unknown path, missing file, unlocatable or
  ambiguous version field, absolute path, `..`, or a duplicate listing is
  `InvalidVersionFile`. Commands `open` once before any changelog mutation.
  `version` / `status` never `write`. Dispatch is an exhaustive `match` and not
  trait objects, deliberately: the format set is closed and compiled in, so the
  compiler should name every site a new format must satisfy. See
  [ADR-008](./adr/ADR-008-bidirectional-version-files.md),
  [ADR-009](./adr/ADR-009-table-addressed-version-fields.md),
  [ADR-012](./adr/ADR-012-msbuild-version-files.md), and
  [ADR-018](./adr/ADR-018-cargo-lock-and-workspace-versions.md).

### `format.rs` — rendering

- **Responsibility**: group entries by type into config-defined order, render
  markdown or JSON, and compose the changelog file (file heading + new
  release + prior body).
- **Interfaces**: `EntryView`, `ListOutput`, `StatusOutput`, `VersionOutput`,
  `BundleOutput`, `CheckOutput`, `to_json(&T)`, `group_entries(&[Entry], &Config)`,
  `render_markdown(...)`, `FILE_HEADING`, `has_file_heading(&str)`,
  `compose_changelog(existing, section)`, `counted(count, one, many)`.
- **Data ownership**: none. Pure functions — no IO, which is why this module
  carries the densest tests.
- **Rule**: `render_markdown` emits a release only. An entry with no author
  has no trailing parentheses. Every JSON entry is an `EntryView`: `file`,
  `title`, `type`, `bump`, `heading`, `author`, `issue_ref`. `author` and
  `issue_ref` are always serialized, a string or `null`. The `# Changelog`
  file heading is assembled by `compose_changelog`. See
  [ADR-007](./adr/ADR-007-changelog-file-heading.md) and
  [ADR-013](./adr/ADR-013-agents-are-first-class-users.md).

### `git.rs` — git adapter

- **Responsibility**: read the current branch, extract an issue reference from
  its name, resolve the author, (when `commit: true`) fail closed then
  create one release commit, and report what a range of commits changed for
  `check`.
- **Interfaces**: `current_branch()`, `detect_issue_ref(&str)`, `git_author() -> Option<String>`,
  `ensure_ready_to_commit(&[PathBuf])`, `commit_paths(&[PathBuf], &str)`,
  `range_changes(&str) -> RangeChanges`, `is_shallow()`.
- **Data ownership**: none.
- **Constraint**: `gen` treats git failure as "unknown", never as fatal.
  `ensure_ready_to_commit` is not reused there. Markdown `bundle` with
  `commit: true` treats git missing, CWD not the work-tree root, or unrelated
  dirty files as fatal. `range_changes` is fail-closed: an unknown base, no
  merge base, or any git failure is an error, never an empty result. It runs
  `rev-parse --verify`, `diff --name-status --no-renames -z --relative
  <base>...HEAD`, and `log` with git's own trailer parsing. `detect_issue_ref`
  is pure; the rest touch the subprocess. No git2 crate.

### `error.rs` — error type

- **Responsibility**: one `ChangelogError` enum spanning config, entry,
  version, version-file, git, and IO failures, with `#[from]` conversions for `io::Error`,
  `serde_yaml::Error`, and `serde_json::Error`.
- **Interfaces**: the `Result` type of every fallible function in the crate,
  `ChangelogError::exit_code()` (2 for `MissingFlags` and `CannotCheck`, 1
  otherwise, including `CheckFailed`), and `ChangelogError::already_reported()`
  (true for a `CheckFailed` whose text report ended with its `FAILED:` line).

## Data Flow

### `logcraft gen` — creating an entry

0. Session: interactive only when both stdin and stderr are terminals.
   Otherwise the session is non-interactive and names the stream that is not
   (`stdin`, or `stderr` when only stderr is not a terminal).
1. `load_config()` reads `.changelogs/config.yml`, or yields defaults.
2. Issue reference: `--issue`, else `git::current_branch()` →
   `git::detect_issue_ref()`, else `None`.
3. Author: `--author` → `config.default_author` → `git::git_author()`
   (`GIT_AUTHOR_NAME`, then the effective `git config user.name`) → prompt.
   A blank value counts as unset. With `require_author` false and no terminal,
   the entry is written with no author. With `require_author` true and no
   terminal, `--author` is a missing flag and nothing is written. At a
   terminal, false asks once and an empty answer leaves the author unset;
   true asks until the answer is non-blank.
4. Title and type. Each omitted value is prompted only in an interactive
   session. Without a terminal, every missing flag is collected and `gen`
   fails once, before any file is written, with exit 2. The error names each
   missing flag. When `--type` is missing, `--bump` is not named.
5. An unknown type string becomes `EntryType::Custom`.
6. Bump: `--bump` if given. When both `--title` and `--type` were passed and
   `configured_default_bump` returns a level, that level is used with no
   prompt, including at a terminal. Without a terminal, a type with no default
   adds `--bump` to the missing-flag error. In an interactive session where
   title or type was prompted, or a custom type has no default, a `Select` is
   pre-selected at `resolve_default_bump()`.
7. `save_entry()` writes `<timestamp>-<issue>-<slug>.yml` into
   `CHANGELOGS_DIR` (`.changelogs/`).

### `logcraft bundle` — cutting a release

Before the first write, `plan()` builds a `BundlePlan` holding the target
version, the listed entries, any entry moves or deletes,
whether to remove `.changelogs/prerelease/` if empty, and the rendered
version-file images. Before writing to disk, `bundle` computes the version,
renders version files (failing on unsupported prerelease formats), checks move
targets and path collisions, checks `.changelogs/prerelease`, and (when
`commit: true`) checks for unrelated dirty files. Writes themselves are not
atomic (for example, a read-only version file fails after `CHANGELOG.md` is
updated).

1. `load_config()`, then `Config::changelog_path()` (invalid path is an error
   even on `--dry-run` / JSON). Then `ensure_prerelease_dir_is_real()`: a
   `.changelogs/prerelease` that exists must be a real directory, never a
   symlink or a file, or `bundle` exits 1 before reading any entry or writing
   anything (`IO error: .changelogs/prerelease must be a real directory, not a
   symbolic link or a file; replace it with a directory, then run this again`).
   Git tracks a symlink, not the entries behind it, so a release commit would
   miss their moves and deletes. An absent directory is fine. Then
   `load_entries(CHANGELOGS_DIR)`.
   If nothing is pending (and either `--pre` is set or `.changelogs/prerelease/`
   has no carried entries), return `NoEntries` before opening version files.
2. `VersionFiles::open(config.version_files)` — fail closed before any write.
3. Build `BundlePlan`:
   - Version: `files.parse_version` of the positional argument if given
     (explicit prereleases such as `1.0.0-rc.1` are accepted; `--pre` with
     `VERSION` is exit 2); otherwise `release::next_release` over pending plus
     carried entries, with optional `--pre <ID>`. Carried entries with a
     stable current version is an error on computed `bundle`; an explicit
     `bundle X.Y.Z` is the escape hatch. A prerelease current version
     graduates on a plain bump (`1.0.0-rc.1` → `1.0.0`).
   - Three release kinds:
     - prerelease (`--pre` or explicit prerelease): lists pending entries only
       and plans byte-identical moves into `.changelogs/prerelease/` (unless
       `--keep`);
     - final release with carried entries: lists carried entries first (in
       filename order) followed by pending entries (in filename order), plans
       deletes of both (or moves carried entries back to `.changelogs/` with
       `--keep`), and removes `.changelogs/prerelease/` if empty;
     - final release without carried entries: lists pending entries and deletes
       them (unless `--keep`).
   - Pre-write checks: reject an existing move target. Following symlinks,
     reject an output inside
     `.changelogs/prerelease/`, an output that names a pending entry, and
     any remaining move-target collision. Reject any version file format
     that cannot write a prerelease yet
     (until #138, `pyproject.toml` and MSBuild exit 1 with
     `<path>: prerelease versions are not supported in this format yet`).
     Render every version file image in memory before writing. See
     [ADR-021](./adr/ADR-021-prerelease-versions.md).
4. Render. Markdown groups `plan.listed` entries by type (preserving bundle
   order — carried entries before pending entries — within each section), sorts
   groups by `resolve_order`, and titles sections with `resolve_heading`. JSON
   builds `EntryView`s in that same bundle order with `carried` set on carried
   entries (in contrast, `list` shows pending entries before carried entries).
5. `--format json` prints that payload and returns. It writes nothing and
   deletes or moves nothing, with or without `--dry-run` or `--keep`: no
   changelog, no version files, no entry files, no commit. The steps below are
   the text path.
6. If `commit` is true and this run will write, `ensure_ready_to_commit`
   on `plan.touch_set` (changelog, version files, moved source/destination
   paths, deleted entries) runs before any mutation. Dry-run skips this check.
7. `--dry-run` prints the render (prefixed with `# Changelog` when that file
   heading would be injected), would-update lines for version files, the
   move or deletion list, and a would-commit line when `commit` is true, then
   returns before any write. It may read the existing changelog file; it does
   not write.
8. Markdown is composed into the changelog file (`changelog_path`, created if
   absent, parent directories created if missing): inject `# Changelog` when
   there is no opening ATX H1, then insert the new release after the heading
   block (H1 + any preamble) and before the first `##`. Prior release bodies
   are not rewritten. Then the pre-rendered version-file images are written.
   See [ADR-007](./adr/ADR-007-changelog-file-heading.md) and
   [ADR-008](./adr/ADR-008-bidirectional-version-files.md).
9. Entry files are moved into `.changelogs/prerelease/` (for a prerelease) or
   deleted (with `.changelogs/prerelease/` removed if empty, for a final
   release), unless `--keep` is set. With `--keep`, a prerelease leaves entries
   in place; a final release moves carried entries back to `.changelogs/` and
   removes `.changelogs/prerelease/` if those moves leave it empty. With empty
   `version_files`, `bundle` prints
   `Set current_version: "<v>" in .changelogs/config.yml`.
10. If `commit` is true, `commit_paths` stages `plan.touch_set` and creates
   `chore: release {version}`.

### `logcraft check` — gating a change

Computes one `CheckOutput`, then prints it once: stdout is valid JSON, text, or
empty, and an infrastructure failure is `CannotCheck` (exit 2) before any print.

1. `load_config()`, then `PathPolicy::new(entry_required.paths)`. An invalid,
   absolute, or `..` pattern is exit 2 and names the pattern.
2. `scan_entries(CHANGELOGS_DIR)` and, when `.changelogs/prerelease/` is a
   real directory, `scan_entries(PRERELEASE_DIR)`. When that path exists but is
   a symlink or a file, it is not scanned; it is one `unparseable` problem
   named `.changelogs/prerelease` (`must be a real directory, not a symbolic
   link or a file; …`). Every file is validated: a parse failure or
   a `config.yaml` (`misnamed_config`) is a problem; a parsed entry goes through `entry_problems`.
3. Without `--base`, the requirement is `NotEvaluated` and git never runs.
   With it, `git::range_changes(base)` runs even when `entry_required` is
   absent, then `requirement(policy, changes, allow_missing)`.
4. `CheckOutput::new` sets `ok` when no entry has a problem and the
   requirement is not `Missing`. Render (text or JSON), print, and return
   `CheckFailed { problems, summarized }` when not ok. `summarized` is true in
   text format, where the report's last line is the summary, so `main` prints
   no `Error:` line; in JSON format `main` prints `Error: check failed: …` on
   stderr.

### `logcraft version` / `logcraft status` — previewing

Both write nothing. Each computes one value, then prints it once, so a failure
leaves stdout empty in text and JSON alike.

1. `load_config()`, then `load_entries` (and carried entries in
   `.changelogs/prerelease/` through `load_carried_entries`, which exits 1
   with the `bundle` message when that path exists but is not a real
   directory; `list` reads them the same way).
2. `version` returns `NoEntries` when nothing is pending (with `--pre`, before
   reading carried entries) or when both pending and carried are empty, before
   it opens version files or parses a version — the same order as `bundle`. An
   unparseable version does not win over an empty set.
3. `VersionFiles::open`. `status` does this even when nothing is pending, so
   a listed file that is unknown, missing, or unreadable still fails, and
   fails before any print. `version` reaches it only when an entry is pending
   (or carried, without `--pre`).
4. `release::next_release` over pending plus carried entries (with `--pre` on
   `version`). No pending or carried entries makes `bump` and `next` `None`
   (`status` still exits 0). Carried entries count toward the bump; carried
   entries with a stable current version is an error for both commands. A
   source that exists but does not parse is `InvalidVersion` for both commands.
   No configured version leaves `current` and `next` `None`; `status` reports
   that, and `version` returns the existing "No current version found…" error.
5. Render. Text `version` prints only the next version string. Text `status`
   prints the pending count, the per-type breakdown, the carried count when
   non-zero, and either the next version or the bump when no current version is
   configured; with nothing pending and nothing carried it prints the count and
   `(none)`. JSON prints `VersionOutput` or `StatusOutput` via `to_json`.

## External Integrations

| Service            | Purpose                                                                           | Authentication                               |
| ------------------ | --------------------------------------------------------------------------------- | -------------------------------------------- |
| `git` (subprocess) | Current branch (issue reference), effective `user.name`, optional release commit, and the diff and trailers `check --base` reads | None — inherits the user's shell environment |
| Filesystem (CWD)   | Config, entries, changelog file, version-file read/write                          | OS file permissions                          |

There are no network calls at run time.

## Security Model

- **Authentication / authorization**: none. logcraft is a local developer tool
  that runs with the invoking user's privileges.
- **Secrets management**: none handled. Entry files contain a title, type, bump,
  author name, and issue reference; nothing sensitive is read or written.
- **Subprocess execution**: `git` is invoked via `std::process::Command` with a
  fixed argument list and no shell interpolation, so branch names cannot inject
  commands.
- **Untrusted input**: entry YAML is deserialized into a fixed struct and never
  executed. A malformed file fails `bundle`, `version`, `status` and `list`
  with exit 1 and no write; `check` reports it as a problem.
- **Write surface**: `.changelogs/`, the configured changelog file, and listed
  version files — all relative to the current working directory. `--dry-run`
  and `--format json` guarantee no writes. Absolute `changelog_path` /
  `version_files` values and `..` components are rejected.
- **Supply chain**: dependencies are pinned by `Cargo.lock` and updated through
  Renovate PRs that must pass the CI gates.

## Scalability

- **Current capacity**: entry counts per release are in the tens; the working
  set fits comfortably in memory.
- **Scaling strategy**: none needed. Every operation is a single-pass scan of
  one directory — `load_entries` is O(n) in pending entries and grouping is
  O(n·t) in entries × distinct types, with t in the single digits.
- **Known bottlenecks**: `prepend_to_changelog` reads the entire existing
  changelog file into a `String` and rewrites the whole file. Fine at any
  realistic changelog size, and it is the reason the write is not atomic — an
  interruption mid-write can truncate the file.

## Release

A release is a `vX.Y.Z` tag, and the tag must match the `Cargo.toml`
version. The Release workflow (`.github/workflows/release.yml`) is generated by
dist from `dist-workspace.toml`; never edit it by hand.

1. `plan` reads the config and fails if the tag matches no package.
2. Build: 8 targets. Three have overrides in `dist-workspace.toml` (the two
   gnu Linux targets and aarch64 Windows); dist picks the runner for the rest.
3. `build-global-artifacts` makes `sha256.sum` and `source.tar.gz`.
4. `host` collects the archives and checksums.
5. Verify: `.github/workflows/release-verify.yml` checks every checksum and
   runs `logcraft --version` for each target it can execute, which must print
   exactly `logcraft X.Y.Z`. Alongside it, `.github/workflows/npm-verify.yml`
   (`custom-npm-verify`) packs the seven npm tarballs from the six release
   archives shipped to npm with `node npm/pack.mjs` (checking each of those six
   archives against its `.sha256`), and installs and runs five of the six
   platform packages from a local registry with npm and pnpm
   (`@logcraft-cli/win32-arm64` is built, not executed).
6. `announce` creates the GitHub Release. It runs only if both verify jobs
   passed.
7. `publish-crate` (the `custom-publish-crate` job, defined in
   `.github/workflows/publish-crate.yml`) runs after `announce`. It publishes
   the crate to crates.io with trusted publishing, then installs it with
   `cargo install` and `cargo binstall` on three OSes. A prerelease is never
   published.
8. `publish-npm` (the `custom-publish-npm` job, defined in
   `.github/workflows/publish-npm.yml`) runs after `announce`, next to
   `custom-publish-crate`. It publishes the six `@logcraft-cli/*` platform
   packages first and `logcraft-cli` last with npm trusted publishing (under
   `latest` for stable releases and `next` for prereleases), waits until the
   public registry lists all seven packages, installs and runs three platform
   packages on three OSes (the other three are checked for being listed), and
   checks on Linux that provenance is attached to `logcraft-cli`.

No Release exists until step 6. The procedure is in
[docs/releasing.md](./releasing.md); the decisions are in
[ADR-017](./adr/ADR-017-release-pipeline-with-dist.md),
[ADR-019](./adr/ADR-019-crates-io-trusted-publishing.md), and
[ADR-022](./adr/ADR-022-npm-distribution-with-platform-packages.md).

## ADR References

See `docs/adr/` for all architectural decision records.

- [ADR-001](./adr/ADR-001-file-per-entry-changelog-fragments.md) — file-per-entry changelog fragments
- [ADR-002](./adr/ADR-002-flat-changelogs-directory.md) — flat `.changelogs/` directory, no released archive
- [ADR-003](./adr/ADR-003-type-definitions-map-for-entry-types.md) — `type_definitions` map as the type extension point
- [ADR-004](./adr/ADR-004-version-source-precedence.md) — superseded: project manifest as the version source of truth
- [ADR-005](./adr/ADR-005-dogfood-logcraft.md) — this repository dogfoods logcraft
- [ADR-006](./adr/ADR-006-cwd-relative-changelog-path.md) — CWD-relative `changelog_path`
- [ADR-007](./adr/ADR-007-changelog-file-heading.md) — changelog files open with `# Changelog`
- [ADR-008](./adr/ADR-008-bidirectional-version-files.md) — version files are a bidirectional exact set
- [ADR-009](./adr/ADR-009-table-addressed-version-fields.md) — version fields are addressed by table, not by first match
- [ADR-010](./adr/ADR-010-every-pending-entry-renders.md) — every pending entry renders
- [ADR-011](./adr/ADR-011-versions-are-x-y-z-plus-msbuild-build.md) — versions are `X.Y.Z`, plus an MSBuild-only build component
- [ADR-012](./adr/ADR-012-msbuild-version-files.md) — MSBuild project files are a version-file format
- [ADR-013](./adr/ADR-013-agents-are-first-class-users.md) — coding agents are first-class users of the CLI
- [ADR-014](./adr/ADR-014-logcraft-check.md) — `logcraft check` enforces entry validity and the entry requirement
- [ADR-015](./adr/ADR-015-json-schemas-are-the-documented-contract.md) — JSON Schemas are the documented contract for entry files and `config.yml`
- [ADR-016](./adr/ADR-016-entry-files-fail-closed-and-yaml-is-an-entry-extension.md) — an entry file that cannot be read fails the command, and `.yaml` is an entry extension
- [ADR-017](./adr/ADR-017-release-pipeline-with-dist.md) — releases are built, verified, and published by dist
- [ADR-018](./adr/ADR-018-cargo-lock-and-workspace-versions.md) — `Cargo.lock` is a version file, and a root `Cargo.toml` releases one version
- [ADR-019](./adr/ADR-019-crates-io-trusted-publishing.md) — the crate is published to crates.io by trusted publishing, after `announce`
- [ADR-020](./adr/ADR-020-static-website.md) — the website is a static Astro + Starlight site in `website/`, built from the latest release
- [ADR-021](./adr/ADR-021-prerelease-versions.md) — prerelease versions are read, graduated, and computed with `--pre`
- [ADR-022](./adr/ADR-022-npm-distribution-with-platform-packages.md) — logcraft is distributed on npm as `logcraft-cli` with per-platform `optionalDependencies`
