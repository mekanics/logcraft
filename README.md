# logcraft

> Conflict-free changelog management for teams — written in Rust.

Instead of every contributor editing `CHANGELOG.md` directly (and fighting merge conflicts), each contributor drops a small YAML entry file per change. At release time, `logcraft bundle` assembles all entries, auto-calculates the semver bump, and prepends a formatted section to `CHANGELOG.md`.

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

Each change creates a small YAML file in `changelogs/unreleased/`:

```yaml
title: "Add dark mode support"
type: feat
bump: minor
author: alex
issue_ref: "#123"
```

`logcraft bundle` reads all entries, groups them by type, resolves the highest semver bump, and prepends a section to `CHANGELOG.md`:

```markdown
## [1.2.0] - 2026-03-30

### Features
- Add dark mode support (#123) (alex)

### Fixes
- Fix login redirect (#124) (bob)
```

Bundled entry files are moved to `changelogs/released/<version>/` — kept for history, out of the way.

## Commands

| Command | Description |
|---|---|
| `logcraft init` | Initialize `.changelogs/config.yml` + directory structure |
| `logcraft gen` | Create a new changelog entry (interactive or flags) |
| `logcraft list` | Show all unreleased entries |
| `logcraft status` | Summary of unreleased entries + next version preview |
| `logcraft version` | Print next version string (CI-safe, no decorations) |
| `logcraft bundle [VERSION]` | Assemble entries into `CHANGELOG.md` |

## Configuration (`.changelogs/config.yml`)

```yaml
default_author: alex
current_version: "1.0.0"
version_files: ["Cargo.toml", "package.json"]
unreleased_dir: changelogs/unreleased
released_dir: changelogs/released
types: [feat, fix, chore, docs, breaking]
```

All fields are optional with sensible defaults.

## Branch-Based Issue Detection

`logcraft gen` auto-detects issue refs from your current git branch:

| Branch | Detected ref |
|---|---|
| `feat/123-add-dark-mode` | `#123` |
| `fix/GH-456-login-bug` | `#456` |
| `feat/PROJ-101-refactor` | `PROJ-101` |

## License

MIT
