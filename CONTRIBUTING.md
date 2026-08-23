# Contributing to logcraft

## Changelog entries

This project uses `logcraft` to manage its own changelog (dogfooding 🐕).

**Instead of editing `CHANGELOG.md` directly**, create a small YAML entry for each change:

```sh
# Install logcraft from the repo
cargo install --path .

# Create an entry for your change
logcraft gen
```

This creates a `.yml` file in `.changelogs/` that will be bundled into `CHANGELOG.md` at release time.

### Entry types

| Type       | Semver bump | Appears in CHANGELOG |
| ---------- | ----------- | -------------------- |
| `feat`     | minor       | ✅                   |
| `fix`      | patch       | ✅                   |
| `breaking` | major       | ✅                   |
| `chore`    | patch       | ❌ (omitted)         |
| `docs`     | patch       | ❌ (omitted)         |

### At release time

```sh
# Preview what the next release looks like
logcraft status
logcraft version

# Bundle entries into CHANGELOG.md, stamp Cargo.toml, delete the .yml files
logcraft bundle
```
