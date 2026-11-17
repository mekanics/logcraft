# Contributing to logcraft

## Changelog entries

This project uses `logcraft` to manage its own changelog (dogfooding 🐕). Coding agents should follow [AGENTS.md](AGENTS.md).

**Instead of editing `CHANGELOG.md` directly**, create a small YAML entry for each user-visible change: `feat`, `fix`, `breaking`, and user-facing `docs` or `chore` (see `.changelogs/config.yml`). Many pull requests need no entry: dependency bumps (including Renovate), CI or tooling-only changes, refactors, internal docs, and tests-only changes. If someone using the published binary would not notice the change, skip the entry.

```sh
# Install logcraft from the repo
cargo install --path .

# Create an entry for your change. Omitting flags opens prompts.
logcraft gen
```

Running `logcraft gen` with no flags is fine for a person at a terminal. An agent passes `--title` and `--type`. Without a terminal, `gen` never prompts and names any missing flag. The exact command is in [AGENTS.md](AGENTS.md).

This creates a `.yml` file in `.changelogs/`. Commit that file in the same pull request as the change. It is bundled into `CHANGELOG.md` at release time. Never edit `CHANGELOG.md` directly, and never bump the `version` in `Cargo.toml` by hand. Only `logcraft bundle` does that.

### Entry types

| Type       | Semver bump |
| ---------- | ----------- |
| `feat`     | minor       |
| `fix`      | patch       |
| `breaking` | major       |
| `chore`    | patch       |
| `docs`     | patch       |

### At release time

```sh
# Preview what the next release looks like
logcraft status
logcraft version

# Bundle entries into CHANGELOG.md, stamp Cargo.toml, delete the .yml files
logcraft bundle
```
