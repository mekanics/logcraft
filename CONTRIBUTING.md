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

### Checking your change

CI runs `logcraft check --base origin/main` on every pull request and fails a change to `src/**` or `Cargo.toml` that adds no entry. Run the same check before you push (the lefthook `pre-push` hook does):

```sh
cargo run -- check --base origin/main
```

If the change needs no entry, say so in git: add a `Changelog: skip` trailer as the last paragraph of a commit message in the pull request. A maintainer can instead add the `skip-changelog` label to the pull request. Renovate commits carry the trailer already. Entries are always validated, even when the requirement is skipped. See [ADR-014](docs/adr/ADR-014-logcraft-check.md).

### Schemas

After you change the fields of `Entry` or `Config`, run `make schemas` and commit the changed files in `schemas/`; a test fails when they drift from the Rust types. See [ADR-015](docs/adr/ADR-015-json-schemas-are-the-documented-contract.md).

### Entry types

| Type       | Semver bump |
| ---------- | ----------- |
| `feat`     | minor       |
| `fix`      | patch       |
| `breaking` | major       |
| `chore`    | patch       |
| `docs`     | patch       |

### Rust version and CI jobs

`rust-version` in `Cargo.toml` is the minimum supported Rust version (MSRV). The policy is latest stable minus 2. Raise it deliberately, with a `chore` changelog entry, when it falls more than two releases behind stable. If a dependency or code change needs a Rust newer than stable minus 2, hold that change until the window moves; the `MSRV` CI job blocks it. See [ADR-017](docs/adr/ADR-017-release-pipeline-with-dist.md).

Two CI jobs guard the crate:

- `MSRV` reads `rust-version` from `Cargo.toml`, installs that toolchain, and runs `cargo check --locked --bins`. A dependency bump that needs newer Rust fails here instead of merging.
- `Package` runs `cargo publish --dry-run --locked`. It fails if `cargo package --list` contains anything under `.changelogs/`, `docs/`, `tests/`, `.github/`, `schemas/`, or `target/`.

### At release time

```sh
# Preview what the next release looks like
logcraft status
logcraft version

# Bundle entries into CHANGELOG.md, stamp Cargo.toml and Cargo.lock, delete the entry files
logcraft bundle
```

Bundling is the first step. Tagging, the Release workflow, and recovery from a failed run are in [docs/releasing.md](docs/releasing.md).
