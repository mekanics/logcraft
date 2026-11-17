# logcraft

> Conflict-free changelog management for teams — written in Rust.

Instead of every contributor editing `CHANGELOG.md` directly (and fighting merge conflicts), each contributor drops a small YAML entry file per change. At release time, `logcraft bundle` assembles all entries, auto-calculates the semver bump, and prepends a formatted section to the changelog file (`CHANGELOG.md` by default).

Inspired by [`towncrier`](https://towncrier.readthedocs.io/) and [`changesets`](https://github.com/changesets/changesets).

## Installation

```sh
cargo install logcraft
```

## Quick Start

```sh
# Set up your repo
logcraft init

# Create an entry for your change
logcraft gen --title "Add dark mode support" --type feat

# See what's pending
logcraft list
logcraft status

# Preview the next version (CI-friendly)
logcraft version

# Bundle at release time
logcraft bundle
logcraft bundle 1.2.0          # specify version explicitly
logcraft bundle --dry-run      # preview without writing
```

## How It Works

Each change creates a small YAML file in `.changelogs/`:

```yaml
title: 'Add dark mode support'
type: feat
bump: minor
author: alex
issue_ref: '#123'
```

`logcraft bundle` reads all entries, groups them by type, resolves the highest semver bump, prepends a section to `CHANGELOG.md`, and writes that version into every listed version file:

```markdown
# Changelog

## [1.2.0] - 2026-03-30

### Features

- Add dark mode support (#123) (alex)

### Bug Fixes

- Fix login redirect (#124) (bob)
```

Bundled entry files are then deleted — `CHANGELOG.md` and your git history are the record. Pass `--keep` to leave them in place.

## Commands

| Command                                    | Description                                         |
| ------------------------------------------ | --------------------------------------------------- |
| `logcraft init`                            | Initialize `.changelogs/` + `config.yml`            |
| `logcraft gen`                             | Create a new changelog entry (interactive or flags) |
| `logcraft list [--format text\|json]`      | Show all pending entries                            |
| `logcraft status [--format text\|json]`    | Summary of pending entries + next version preview   |
| `logcraft version [--format text\|json]`   | Print next version string (CI-safe, no decorations) |
| `logcraft bundle [VERSION]`                | Assemble entries into the changelog file            |

### `logcraft gen` flags

`--title`, `--type`, `--bump`, `--author`, `--issue`. At a terminal, an omitted title, type, or bump is prompted for. An omitted author comes from `default_author`, then `GIT_AUTHOR_NAME`, then the effective `git config user.name` (see `require_author` below for when none is found), and an omitted issue reference is detected from the branch. When `--title` and `--type` are both given, `--bump` defaults to that type's bump and is not prompted. Without a terminal, `gen` never prompts: it exits 2 and names every missing flag.

### `logcraft bundle` flags

| Flag            | Effect                                                               |
| --------------- | -------------------------------------------------------------------- |
| `--dry-run`     | Print the section, version-file writes, and deletions; write nothing |
| `--keep`        | Write the changelog file but leave entry files in place              |
| `--format json` | Print the release as JSON and write nothing                          |

`text` is the default. `markdown` is an alias of `text`, so `bundle --format markdown` still prints the markdown section. `--format json` on `bundle` prints the payload and returns: it does not write the changelog, does not update version files, and does not delete entry files, with or without `--dry-run` or `--keep`.

### JSON output

`list`, `status`, `version`, and `bundle` take `--format text|json`. The values are lowercase. Anything else exits 2 and names `text` and `json`. JSON is one object, or empty stdout when the command fails (the error goes to stderr, exit 1).

An entry has the same shape in every payload: `file` (`.changelogs/<name>.yml`), `title`, `type`, `bump`, `heading`, `author`, `issue_ref`. `author` and `issue_ref` are always present: a string, or `null` when the entry has none.

| Command   | Object                                                                 |
| --------- | ---------------------------------------------------------------------- |
| `list`    | `{entries}`                                                            |
| `status`  | `{pending, by_type, bump, current_version, next_version}`              |
| `version` | `{current_version, next_version, bump}`                                |
| `bundle`  | `{version, date, entries}`                                             |

`status` uses `null` for "there is none", and an error for "I could not tell":

- `bump` and `next_version` are `null` when nothing is pending. `status` still exits 0.
- `current_version` and `next_version` are `null` when no version is configured. `status` still exits 0.
- An unparseable current version is exit 1 and empty stdout, from `status` and from `version`, in both formats. `null` does not mean "unparseable".
- `version` with nothing pending exits 1 and prints nothing, in both formats.

Adding a JSON field is compatible. Renaming a field, removing one, or changing its type (including making it nullable) is `breaking` once a release has shipped. Before the first release, the contract may still be corrected. See [ADR-013](docs/adr/ADR-013-agents-are-first-class-users.md).

## Configuration (`.changelogs/config.yml`)

```yaml
default_author: alex
current_version: '1.0.0'
version_files: ['Cargo.toml']
# commit: true
# require_author: true

type_definitions:
  breaking:
    heading: 'Breaking Changes'
    bump: major
    order: 0
  feat:
    heading: 'Features'
    bump: minor
    order: 1
  fix:
    heading: 'Bug Fixes'
    bump: patch
    order: 2
  chore:
    heading: 'Chores'
    bump: patch
    order: 3
```

All fields are optional with sensible defaults — an empty config works.

`changelog_path` is the repo's changelog file. Omit the key (or set it to `null`) to use `CHANGELOG.md`. If set, it must be CWD-relative: empty, absolute, and `..` values are rejected. Parent directories are created on `bundle` if missing. See [ADR-006](docs/adr/ADR-006-cwd-relative-changelog-path.md).

`version_files` is an exact set of manifests logcraft may read and write. List only files this project has — a missing file, or a path outside the supported set, is an error on `bundle`, `version`, and `status`. The first file supplies the current version; markdown `bundle` writes the next version into every listed file. An empty list falls back to `current_version` and writes no manifest.

`bundle <VERSION>` must be `X.Y.Z`, or `X.Y.Z.B` when every listed file is MSBuild. A prerelease or a non-version is an error and writes nothing.

| Path                               | Version field                                                                    |
| ---------------------------------- | -------------------------------------------------------------------------------- |
| `Cargo.toml`                       | `package.version`, or `workspace.package.version` when that is the only one      |
| `package.json`                     | the top-level `version` key                                                      |
| `pyproject.toml`                   | `project.version` (PEP-621) and `tool.poetry.version`; both are updated together |
| `*.csproj`, `*.fsproj`, `*.vbproj` | `<Version>` and/or `<VersionPrefix>`; both are updated together                  |
| `Directory.Build.props`            | same MSBuild properties                                                          |

Fields are addressed by their position in the file, not by pattern matching, so a dependency's pinned version is never mistaken for the project's own. Comments, key order, and indentation survive the write — including a trailing comment on the version line. A `Cargo.toml` whose version is inherited (`version.workspace = true`), a `pyproject.toml` with `dynamic = ["version"]`, an MSBuild file with `<VersionSuffix>`, or a `pyproject.toml` / MSBuild file whose two declarations disagree, is rejected rather than guessed at. See [ADR-009](docs/adr/ADR-009-table-addressed-version-fields.md), [ADR-011](docs/adr/ADR-011-versions-are-x-y-z-plus-msbuild-build.md), and [ADR-012](docs/adr/ADR-012-msbuild-version-files.md).

`commit` defaults to false and is omitted from `init`. When true, markdown `bundle` (not `--dry-run`, not `--format json`) creates one git commit of the files it touched, message `chore: release {version}`. Git must be available, the command must run from the work-tree root, and files outside that touch set must be clean. No tag, no push.

`require_author` defaults to false and is omitted from `init`. When false, `gen` writes an entry with no author if no name is found and there is no terminal; at a terminal it asks once and an empty answer leaves the author unset. When true, `gen` asks until the answer is non-blank, and without a terminal it exits 2 and names `--author`.

### Entry types

`feat`, `fix`, `breaking`, `chore`, and `docs` work out of the box. Any other name — `security`, `perf`, `refactor` — is a valid custom type; give it a `type_definitions` block to control how it appears.

| Field     | Effect                                                             |
| --------- | ------------------------------------------------------------------ |
| `heading` | Section title in `CHANGELOG.md` (defaults to the type name)        |
| `bump`    | Default bump: pre-selected in the `gen` picker, used when `--bump` is omitted |
| `order`   | Section position; lower sorts first (unconfigured types sort last) |

The key order of `type_definitions` is the order the `gen` prompt offers types in.

## Branch-Based Issue Detection

`logcraft gen` auto-detects issue refs from your current git branch:

| Branch                   | Detected ref |
| ------------------------ | ------------ |
| `feat/123-add-dark-mode` | `#123`       |
| `fix/GH-456-login-bug`   | `#456`       |
| `feat/PROJ-101-refactor` | `PROJ-101`   |

## Development

Quality gates live in the Makefile. CI and git hooks call these names — not `cargo` directly.

```sh
make check      # rustfmt --check + clippy -D warnings
make format     # rustfmt
make lint       # clippy -D warnings
make typecheck  # cargo check
make test       # cargo test
```

Git hooks use [lefthook](https://github.com/evilmartians/lefthook):

```sh
brew install lefthook   # or see https://lefthook.dev/install/
lefthook install
```

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md) — logcraft manages its own changelog, so each change ships with an entry.

## License

MIT
