# logcraft

> Conflict-free changelog management for teams — written in Rust.

Instead of every contributor editing `CHANGELOG.md` directly (and fighting merge conflicts), each contributor drops a small YAML entry file per change. At release time, `logcraft bundle` assembles all entries, auto-calculates the semver bump, and prepends a formatted section to the changelog file (`CHANGELOG.md` by default).

Inspired by [`towncrier`](https://towncrier.readthedocs.io/) and [`changesets`](https://github.com/changesets/changesets).

## Installation

```sh
cargo install logcraft --locked
# or, prebuilt:
cargo binstall logcraft
```

`--locked` builds with the dependency versions the release was tested with. `cargo install` needs Rust 1.98 or newer (the MSRV). `cargo binstall` downloads the archive from GitHub Releases instead of compiling.

**From npm** (needs Node 18 or newer for the small launcher; no install scripts):

```sh
pnpm add -D logcraft-cli          # or: npm install -D logcraft-cli / yarn add -D logcraft-cli / bun add -d logcraft-cli
pnpm exec logcraft --version
npx logcraft-cli --version        # one-shot, no install
```

The package named `logcraft` on npm is not this tool. Do not run `npx logcraft` outside a project that has `logcraft-cli` installed.

Two alternatives work too.

**Prebuilt archive from GitHub Releases.** Pick the archive for your platform (`logcraft-<target>.tar.gz`, or `.zip` on Windows) and check it:

```sh
gh release download vX.Y.Z --repo mekanics/logcraft --pattern 'logcraft-<target>.tar.gz*'
sha256sum -c logcraft-<target>.tar.gz.sha256
```

On Windows, compare the hash of the zip with the `.sha256` file:

```powershell
Get-FileHash logcraft-x86_64-pc-windows-msvc.zip -Algorithm SHA256
```

Extract the archive and put `logcraft` (or `logcraft.exe`) on your PATH.

The archive holds the `logcraft` binary, `README.md`, `LICENSE`, and `CHANGELOG.md`. See [docs/releasing.md](docs/releasing.md) for the targets.

**Build from the repository.** This needs Rust 1.98 or newer:

```sh
cargo install --git https://github.com/mekanics/logcraft --locked
```

Other package managers come later.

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

After a final release, bundled entry files are deleted — `CHANGELOG.md` and your git history are the record. Pass `--keep` to keep them unreleased.

## Commands

| Command                                           | Description                                               |
| ------------------------------------------------- | --------------------------------------------------------- |
| `logcraft init`                                   | Initialize `.changelogs/` + `config.yml`                  |
| `logcraft gen`                                    | Create a new changelog entry (interactive or flags)       |
| `logcraft list [--format text\|json]`               | Show pending and carried entries                          |
| `logcraft status [--format text\|json]`             | Summary of pending and carried entries + next version     |
| `logcraft version [--pre ID] [--format text\|json]` | Print next version string (CI-safe, no decorations)       |
| `logcraft check [--base REF]`                      | Fail when an entry is invalid or a change lacks one       |
| `logcraft agents [--command PREFIX] [--base REF]`  | Print this project's changelog instructions for AGENTS.md |
| `logcraft bundle [--pre ID] [VERSION]`             | Assemble entries into the changelog file                  |

### `logcraft gen` flags

`--title`, `--type`, `--bump`, `--author`, `--issue`. At a terminal, an omitted title, type, or bump is prompted for. An omitted author comes from `default_author`, then `GIT_AUTHOR_NAME`, then the effective `git config user.name` (see `require_author` below for when none is found), and an omitted issue reference is detected from the branch. When `--title` and `--type` are both given, `--bump` defaults to that type's bump and is not prompted. Without a terminal, `gen` never prompts: it exits 2 and names every missing flag.

### `logcraft check`

```sh
logcraft check                                 # validate every pending entry
logcraft check --base origin/main              # also require an entry for changes to entry_required.paths
logcraft check --base origin/main --allow-missing --format json
```

`check` is the release-readiness gate for CI, a git hook, or an agent's own loop. It exits 0 when ready, 1 when a rule fails (fix the change), and 2 when it could not check: invalid config or `entry_required.paths` pattern, no `git`, an unknown base, a shallow clone without the merge base (fetch full history, `fetch-depth: 0` in GitHub Actions), or `--allow-missing` without `--base`. It fails closed and never reads stdin.

Every pending entry must parse, have a non-empty `title`, have an `author` when `require_author` is true, have a built-in type or one defined under `type_definitions`, and have a `bump` no lower than its type's default (a `breaking` entry with `bump: patch` fails; a higher bump is fine; a defined custom type with no `bump` accepts any). Entry files may end in `.yml` or `.yaml`. A `.changelogs/config.yaml` is flagged, because logcraft reads only `config.yml`.

With `--base`, a change matching `entry_required.paths` must add a `.changelogs/*.yml` or `*.yaml` file, otherwise `check` lists the matching paths and prints the `logcraft gen` command to run. Opt out with a `Changelog: skip` trailer on a commit in the range, or pass `--allow-missing` (entries are still validated; it requires `--base`). `--base` needs `git` 2.22 or later.

```yaml
entry_required:
  paths: ['src/**', 'Cargo.toml']   # absent or empty = never required
```

Globs are CWD-relative. `*` stays within one directory, `**` crosses directories, `Cargo.toml` matches only the root file, and paths under `.changelogs/` never match. See [ADR-014](docs/adr/ADR-014-logcraft-check.md).

`--format json` prints `{ok, entries, entry_required, remedy}`. `entries` lists only files with problems, each with `problems` of `{code, message}`; `code` is one of `unparseable`, `misnamed_config`, `empty_title`, `missing_author`, `unknown_type`, `bump_below_default`. `entry_required` is `null` without `--base`; otherwise `{base, status, matched_paths, skipped_by}` with `status` one of `not_required`, `satisfied`, `skipped`, `missing`. `remedy` is set only when the status is `missing`. On exit 2 stdout is empty.

### `logcraft agents`

```sh
logcraft agents                                  # print the instructions
logcraft agents >> AGENTS.md                     # append them to a file
logcraft agents --command "pnpm exec logcraft"   # how the printed commands invoke logcraft
logcraft agents --command "cargo run --" --base origin/develop
```

`agents` prints this project's changelog instructions as Markdown, for `AGENTS.md`, `CLAUDE.md`, or a Cursor rule. It builds them from `.changelogs/config.yml`: the types and their bumps, `entry_required.paths`, `changelog_path`, `version_files`, `require_author`, and `default_author`.

`--command <PREFIX>` sets how the printed commands invoke logcraft (default `logcraft`). `--base <REF>` sets the ref in the printed `check --base` command (default `origin/main`). The output depends only on the config and these flags. `agents` writes to stdout, never edits a file, and never reads stdin. `logcraft init` prints a hint that points at it. Coding agents are a target user of the CLI: see [ADR-013](docs/adr/ADR-013-agents-are-first-class-users.md) and [ADR-015](docs/adr/ADR-015-json-schemas-are-the-documented-contract.md).

### `logcraft bundle` flags

| Flag            | Effect                                                                                                    |
| --------------- | --------------------------------------------------------------------------------------------------------- |
| `--pre <ID>`    | Bundle a prerelease with this identifier (e.g. `rc`); carry pending entries unless `--keep` is set         |
| `--dry-run`     | Print the section, version-file writes, and moves or deletions; write nothing                             |
| `--keep`        | Keep entries unreleased; a final bundle moves carried entries back to `.changelogs/`                     |
| `--format json` | Print the release as JSON and write nothing                                                               |

`text` is the default. `markdown` is an alias of `text`, so `bundle --format markdown` still prints the markdown section. `--format json` on `bundle` prints the payload and returns: it does not write the changelog, does not update version files, and does not delete entry files, with or without `--dry-run` or `--keep`.

### JSON output

`list`, `status`, `version`, `check`, and `bundle` take `--format text|json`. The values are lowercase. Anything else exits 2 and names `text` and `json`. JSON is one object, or empty stdout when the command fails (the error goes to stderr, exit 1). `check` is the exception: on exit 1 it still prints its report, because a failed rule is its result.

An entry has the same shape in every payload: `file` (`.changelogs/<name>.yml` or `.yaml`, or under `.changelogs/prerelease/`), `title`, `type`, `bump`, `heading`, `author`, `issue_ref`, `carried`. `author` and `issue_ref` are always present: a string, or `null` when the entry has none. `carried` is `true` for entries in `.changelogs/prerelease/` and `false` for pending entries.

| Command   | Object                                                                 |
| --------- | ---------------------------------------------------------------------- |
| `list`    | `{entries}`                                                            |
| `status`  | `{pending, by_type, carried, bump, current_version, next_version}`     |
| `version` | `{current_version, next_version, bump}`                                |
| `bundle`  | `{version, date, entries}`                                             |

`status` uses `null` for "there is none", and an error for "I could not tell":

- `bump` and `next_version` are `null` when nothing is pending. `status` still exits 0.
- `current_version` and `next_version` are `null` when no version is configured. `status` still exits 0.
- An unparseable current version is exit 1 and empty stdout, from `status` and from `version`, in both formats. `null` does not mean "unparseable".
- `version` with nothing pending exits 1 and prints nothing, in both formats.
- An entry file that cannot be read, or a `.changelogs/config.yaml`, is exit 1 and empty stdout from `bundle`, `version`, `status` and `list`, in both formats; nothing is written. `logcraft check` lists every problem.

Adding a JSON field is compatible. Renaming a field, removing one, or changing its type (including making it nullable) is `breaking` once a release has shipped. Before the first release, the contract may still be corrected. See [ADR-013](docs/adr/ADR-013-agents-are-first-class-users.md).

## Writing entries by hand

`logcraft gen` and `logcraft init` write a first line that links the file to a JSON Schema:

```yaml
# yaml-language-server: $schema=https://raw.githubusercontent.com/mekanics/logcraft/v0.1.0/schemas/entry.schema.json
title: 'Add dark mode support'
type: feat
bump: minor
```

An editor with the [YAML language server](https://github.com/redhat-developer/yaml-language-server) then validates and completes the file. The version in the URL is the version of the logcraft that wrote the file, and `config.yml` links to `config.schema.json` the same way. A file without the line loads exactly as before. To use the line in a hand-written file, copy it.

The schemas are in [`schemas/`](schemas/): `entry.schema.json` and `config.schema.json`. They are generated from the Rust types and checked in. They are strict: an unknown key is an error, except the removed keys `unreleased_dir` and `type_definitions.*.omit`, which are marked `deprecated` so old configs stay valid.

A modeline URL resolves once the tag for the writing binary's version exists. A released binary always points at an existing tag. A file written by an unreleased build points at a tag that may never exist, for example a source build at 0.1.0 while the next release is 0.2.0: editors then show "unable to load schema". Pending entries are deleted at `bundle`, but a `config.yml` written by such a build keeps the URL, so update the version in its first line by hand. logcraft itself never fetches the schema.

A schema-valid entry can still fail `logcraft check`. The schema cannot see `type_definitions`, so `check` is the one that rejects an unknown custom type and a `bump` below the type's default. At runtime logcraft still ignores unknown keys, so a typo loads without an error (#110). See [ADR-015](docs/adr/ADR-015-json-schemas-are-the-documented-contract.md).

## Configuration (`.changelogs/config.yml`)

```yaml
default_author: alex
current_version: '1.0.0'
version_files: ['Cargo.toml', 'Cargo.lock']
# commit: true
# require_author: true
# entry_required:
#   paths: ['src/**', 'Cargo.toml']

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

`bundle <VERSION>` accepts `X.Y.Z`, `X.Y.Z.B` when every listed file is MSBuild, or a prerelease such as `1.0.0-rc.1`. A non-version or build metadata (`+…`) is an error and writes nothing. `--pre` and `<VERSION>` cannot be combined (exit 2).

A current version can be a prerelease, such as `1.0.0-rc.1`. An automatic bump graduates it: it releases the base version when the bump fits, so `1.0.0-rc.1` with any bump gives `1.0.0`, and `1.2.3-rc.1` with a minor bump gives `1.3.0`.

To cut a prerelease, run `logcraft bundle --pre <ID>` (or `logcraft version --pre <ID>` to preview), where `<ID>` starts with a letter and uses only letters, digits, and hyphens. From `0.9.0` with a minor bump, `--pre rc` gives `0.10.0-rc.1`; after adding a new pending entry (for example a `fix`), a second `--pre rc` gives `0.10.0-rc.2` (repeating `--pre rc` with no new pending entry exits 1 with `No unreleased entries found in .changelogs`), and a plain `logcraft bundle` releases `0.10.0`.

A prerelease bundle lists pending entries only and, unless `--keep` is passed, moves them into `.changelogs/prerelease/` (**carried** entries). The final `bundle` lists carried plus pending entries and, unless `--keep` is passed, deletes both and removes `.changelogs/prerelease/` if empty. With `--keep`, the final `bundle` moves carried entries back to `.changelogs/`, so the next `bundle` releases them again. Carried entries with a stable current version is an error for `status`, `version`, and computed `bundle` (pass an explicit `bundle X.Y.Z` to recover). With an empty `version_files`, `bundle` prints `Set current_version: "<v>" in .changelogs/config.yml` so you can update `current_version` by hand. Until #138, a `pyproject.toml` must use the `1.0.0-rc.1` form when reading (`1.0.0rc1` is an error), an MSBuild `<VersionSuffix>` is refused, and writing a prerelease to `pyproject.toml` or an MSBuild file exits 1 (`<path>: prerelease versions are not supported in this format yet`). See [ADR-021](docs/adr/ADR-021-prerelease-versions.md).

| Path                               | Version field                                                                                     |
| ---------------------------------- | ------------------------------------------------------------------------------------------------- |
| `Cargo.toml`                       | `package.version` and `workspace.package.version`; both are updated together and must agree       |
| `Cargo.lock`                       | the `[[package]]` entries of the crates the sibling `Cargo.toml` releases, and references to them |
| `package.json`                     | the top-level `version` key                                                                       |
| `pyproject.toml`                   | `project.version` (PEP-621) and `tool.poetry.version`; both are updated together                  |
| `*.csproj`, `*.fsproj`, `*.vbproj` | `<Version>` and/or `<VersionPrefix>`; both are updated together                                   |
| `Directory.Build.props`            | same MSBuild properties                                                                           |

A root `[package]` with `version.workspace = true` releases `workspace.package.version`.

`Cargo.lock` needs the `Cargo.toml` next to it, and that manifest decides which crates change. For a single crate, it is the `package.name`. When the root releases the workspace version, it is every workspace member that has `version.workspace = true`, plus the root crate if it inherits. Members are as Cargo defines them: `workspace.members` (globs expanded, `exclude` honoured) plus path dependencies inside the workspace root. When the root's two literal versions agree, it is the root crate plus the inheriting members. Members are kept in step only when they inherit the version; versioning workspace packages independently is not supported (#68). Only `[[package]]` entries with those names and no `source` change, so a registry or git crate with the same name is never touched. Dependency references that read exactly `"name old-version"` change too, and references with a source suffix are left alone. If the new version is one a registry or git crate of the same name already has, its bare `"name new-version"` references gain that crate's source, as Cargo would write them. Every other line of the lock stays byte-identical, in lockfile versions 1–4.

Fields are addressed by their position in the file, not by pattern matching, so a dependency's pinned version is never mistaken for the project's own. Comments, key order, and indentation survive the write — including a trailing comment on the version line. A member `Cargo.toml` whose version is inherited (`version.workspace = true`; the error says to list the workspace root's `Cargo.toml` instead), a root `Cargo.toml` whose `[package]` and `[workspace.package]` versions disagree, a `Cargo.lock` with no `Cargo.toml` beside it, a `pyproject.toml` with `dynamic = ["version"]`, an MSBuild file with `<VersionSuffix>`, or a `pyproject.toml` / MSBuild file whose two declarations disagree, is rejected rather than guessed at. See [ADR-009](docs/adr/ADR-009-table-addressed-version-fields.md), [ADR-018](docs/adr/ADR-018-cargo-lock-and-workspace-versions.md), [ADR-011](docs/adr/ADR-011-versions-are-x-y-z-plus-msbuild-build.md), and [ADR-012](docs/adr/ADR-012-msbuild-version-files.md).

`commit` defaults to false and is omitted from `init`. When true, markdown `bundle` (not `--dry-run`, not `--format json`) creates one git commit of the files it touched, message `chore: release {version}`. Git must be available, the command must run from the work-tree root, and files outside that touch set must be clean. No tag, no push.

`require_author` defaults to false and is omitted from `init`. When false, `gen` writes an entry with no author if no name is found and there is no terminal; at a terminal it asks once and an empty answer leaves the author unset. When true, `gen` asks until the answer is non-blank, and without a terminal it exits 2 and names `--author`.

### Entry types

`feat`, `fix`, `breaking`, `chore`, and `docs` work out of the box. Any other name — `security`, `perf`, `refactor` — is a custom type; give it a `type_definitions` block to control how it appears. `logcraft check` fails an entry whose custom type has no `type_definitions` block (a typo such as `feet`), so define the types you use; an empty block (`security: {}`) is enough.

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
make schemas    # regenerate schemas/*.json after changing Entry or Config
```

Git hooks use [lefthook](https://github.com/evilmartians/lefthook):

```sh
brew install lefthook   # or see https://lefthook.dev/install/
lefthook install
```

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md) — logcraft manages its own changelog, so each change ships with an entry.

## License

MIT, see [LICENSE](LICENSE)
