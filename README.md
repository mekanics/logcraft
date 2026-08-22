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

`logcraft bundle` reads all entries, groups them by type, resolves the highest semver bump, and prepends a section to `CHANGELOG.md`:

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

| Command                     | Description                                         |
| --------------------------- | --------------------------------------------------- |
| `logcraft init`             | Initialize `.changelogs/` + `config.yml`            |
| `logcraft gen`              | Create a new changelog entry (interactive or flags) |
| `logcraft list`             | Show all pending entries                            |
| `logcraft status`           | Summary of pending entries + next version preview   |
| `logcraft version`          | Print next version string (CI-safe, no decorations) |
| `logcraft bundle [VERSION]` | Assemble entries into the changelog file            |

### `logcraft gen` flags

`--title`, `--type`, `--bump`, `--author`, `--issue`. Anything you omit is prompted for — except the author and issue reference, which are detected from git.

### `logcraft bundle` flags

| Flag            | Effect                                                                    |
| --------------- | ------------------------------------------------------------------------- |
| `--dry-run`     | Print the section (and `# Changelog` if it would be added); write nothing |
| `--keep`        | Write the changelog file but leave entry files in place                   |
| `--format json` | Emit the release as JSON instead of markdown                              |

## Configuration (`.changelogs/config.yml`)

```yaml
default_author: alex
current_version: '1.0.0'
version_files: ['Cargo.toml', 'package.json']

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
    omit: true
```

All fields are optional with sensible defaults — an empty config works.

`changelog_path` is the repo's changelog file. Omit the key (or set it to `null`) to use `CHANGELOG.md`. If set, it must be CWD-relative: empty, absolute, and `..` values are rejected. Parent directories are created on `bundle` if missing. See [ADR-006](docs/adr/ADR-006-cwd-relative-changelog-path.md).

`version_files` takes precedence over `current_version`: logcraft reads the current version from your project manifest, so you never have to keep the config in sync with a release. Set `current_version` only if you have no `Cargo.toml` or `package.json`.

### Entry types

`feat`, `fix`, `breaking`, `chore`, and `docs` work out of the box. Any other name — `security`, `perf`, `refactor` — is a valid custom type; give it a `type_definitions` block to control how it appears.

| Field     | Effect                                                                             |
| --------- | ---------------------------------------------------------------------------------- |
| `heading` | Section title in `CHANGELOG.md` (defaults to the type name)                        |
| `bump`    | Bump level pre-selected in the `gen` prompt                                        |
| `order`   | Section position; lower sorts first (unconfigured types sort last)                 |
| `omit`    | Hide the section from `CHANGELOG.md` — entries still count toward the version bump |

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
