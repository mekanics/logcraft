---
title: logcraft bundle
description: 'logcraft bundle prepends one release section to the changelog file, writes the next version into every version file, and deletes the bundled entries.'
type: reference
sidebar:
  label: bundle
  order: 9
next:
  link: ../../config/
  label: Configuration
---

`logcraft bundle` prepends one release section to the changelog file, writes the next version into every version file, and deletes the bundled entries.

It does not commit unless `commit: true` is set, and it never tags, pushes, or publishes.

## Usage

<!-- generated:start cli-help:bundle -->

```text
Bundle unreleased entries into the changelog file

Usage: logcraft bundle [OPTIONS] [VERSION]

Arguments:
  [VERSION]  Target version (auto-calculated if omitted)

Options:
      --pre <ID>         Bundle a prerelease with this identifier (e.g. rc); its entries move to .changelogs/prerelease/
      --dry-run          Print output only, make no file changes
      --keep             Keep entry files after bundling (don't delete them)
      --format <FORMAT>  Output format (text or json) [default: text] [possible values: text, json]
  -h, --help             Print help
```

<!-- generated:end -->

## Options

<!-- generated:start cli-options:bundle -->

| Name | Value | Default | Description |
| --- | --- | --- | --- |
| `[VERSION]` | — | — | Target version (auto-calculated if omitted) |
| `--pre` | `<ID>` | — | Bundle a prerelease with this identifier (e.g. rc); its entries move to .changelogs/prerelease/ |
| `--dry-run` | — | — | Print output only, make no file changes |
| `--keep` | — | — | Keep entry files after bundling (don't delete them) |
| `--format` | `text` or `json` | `text` | Output format (text or json) |
| `-h`, `--help` | — | — | Print help |

<!-- generated:end -->

## What it does

1. Reads `.changelogs/config.yml`, if it exists, and refuses a `changelog_path` or version file inside `.changelogs/prerelease/`. Then reads every pending entry in `.changelogs/`, and any carried entries in `.changelogs/prerelease/`. If an entry file cannot be read, or `.changelogs/config.yaml` exists, it stops before writing anything. If nothing is pending (and either `--pre` is set or nothing is carried), it exits 1.
2. Opens every file in `version_files`. A missing or unsupported file stops it before writing anything.
3. Resolves the version: the `[VERSION]` argument if given; otherwise the current version, from the first version file or `current_version`, bumped by the highest bump level among pending and carried entries. With `--pre <ID>`, computes the next prerelease `T-ID.k`. Without `--pre`, a prerelease current version graduates: from `1.0.0-rc.1`, any bump gives `1.0.0` (see [Prerelease current versions](../../version-files/#prerelease-current-versions)).
4. Before the first write, computes the version, renders every version file in memory (refusing formats that do not support writing prereleases yet), checks move targets and path collisions, checks `.changelogs/prerelease`, and (with `commit: true`) checks for unrelated dirty files. Writes themselves are not atomic: for example, a read-only version file fails after `CHANGELOG.md` is updated.
5. Renders the release section: `## [<version>] - <date>`, with the date in local time as `YYYY-MM-DD`, then one `### <heading>` section per entry type, in type order. A prerelease lists pending entries only; a final release lists carried plus pending entries.
6. Prepends the section to the changelog file (`CHANGELOG.md`, or `changelog_path`), after the file heading and any preamble. A file without a level-1 heading gets `# Changelog` first; a missing file is created, with any missing parent directories.
7. Writes the version into every file in `version_files`.
8. Unless `--keep` is passed: a prerelease moves the pending entries byte-identical into `.changelogs/prerelease/`; a final release deletes the bundled entries (pending and carried), then removes `.changelogs/prerelease/` if it is empty, including a directory that was already empty. With `--keep`, every listed entry stays unreleased: a prerelease moves nothing; a final release with carried entries moves each one byte-identical back to `.changelogs/`, then removes `.changelogs/prerelease/` if the moves emptied it; a final release without carried entries moves nothing and leaves an already-empty `.changelogs/prerelease/` in place. A directory that still holds a non-entry file, such as `.gitkeep`, is always kept.
9. With `commit: true` in the config, creates one git commit of the files it touched.

`bundle` never rewrites an older release. It does not change `current_version` in the config.

### The `[VERSION]` argument

A version passed to `bundle` replaces the computed one. It accepts `X.Y.Z` (with one optional leading `v`), `X.Y.Z.B` when every file in `version_files` is an MSBuild file, or a prerelease such as `1.0.0-rc.1`. An explicit version is not compared against the current version, so `bundle 1.0.0-beta.1` over `1.0.0-rc.1` succeeds. Build metadata such as `1.0.0+sha.1`, or anything that is not a version, exits 1 and writes nothing. `[VERSION]` cannot be combined with `--pre` (exit 2). A project with no version configured needs the argument.

### Prereleases (`--pre`)

Pass `--pre <ID>` to cut a prerelease, where `<ID>` starts with a letter and uses only letters, digits, and hyphens (`^[A-Za-z][0-9A-Za-z-]*$`, otherwise exit 2). A prerelease bundle lists only pending entries and, unless `--keep` is passed, moves them into `.changelogs/prerelease/`, where they wait as **carried** entries. The next plain `bundle` lists carried plus pending entries and, unless `--keep` is passed, deletes both and removes `.changelogs/prerelease/` if empty. With `--keep`, it moves the carried entries back to `.changelogs/`, and removes `.changelogs/prerelease/` if that empties it, so the next `bundle` releases them again; a pending entry with the same file name as a carried one exits 1, naming both paths, before anything is written.

Carried entries with a stable current version is an error on a computed `bundle`; pass an explicit `bundle X.Y.Z` to bundle the final release. With an empty `version_files`, `bundle` allows prereleases and prints `Set current_version: "<v>" in .changelogs/config.yml` so you can update `current_version` by hand. Until [#138](https://github.com/mekanics/logcraft/issues/138), writing a prerelease to `pyproject.toml` or an MSBuild file exits 1 (`<path>: prerelease versions are not supported in this format yet`).

Three rules keep a prerelease from succeeding only for the final `bundle` to fail. Each exits 1 with the tree unchanged. First, `.changelogs/prerelease`, when it exists, must be a real directory, never a symbolic link or a file: git tracks a link, not the entries behind it, so a release commit would miss their moves and deletes. Every `bundle` checks this before it reads any entry or writes anything, and fails with `IO error: .changelogs/prerelease must be a real directory, not a symbolic link or a file; replace it with a directory, then run this again`. `status` and `list` fail the same way, and so does `version`, except that `version --pre` with nothing pending exits 1 with `No unreleased entries found in .changelogs` first; `check` reports it as a problem. An absent directory is fine. Second, nothing `bundle` writes may live inside `.changelogs/prerelease/`: on every `bundle`, prerelease or final, with or without `--keep`, `changelog_path` and every listed version file are compared after following symbolic links, whether or not the directory exists. This is checked before any entry or version file is read. Likewise, `changelog_path` and version files must not be the same file as a pending entry (including a hard link, on Unix); that is checked after the entries and version files are read, before any write. Third, a pending entry that a prerelease moves, or a carried entry that a final `--keep` moves back, must not be a symbolic link: a link (whatever its target) is refused before the first write; replace it with a copy of its target. A FIFO or another special file never gets that far: like every command that reads entries, `bundle` reports it without reading it as an entry file that cannot be read (`not a valid entry: not a regular file`) and stops before writing anything. Symbolic links elsewhere, such as a symlinked `changelog_path` outside `.changelogs/prerelease/`, keep working.

### How an entry renders

Each entry is one line under its type's section: `- <title> (<issue_ref>) (<author>)`. The issue reference and author are left out when the entry has none. Sections are ordered by `type_definitions.<type>.order`, else the built-in order (`breaking`, `feat`, `fix`, `chore`, `docs`), with custom types last; within a section, entries keep bundle order (in a final release, carried entries in file-name order before pending entries in file-name order).

### `--dry-run`

`--dry-run` prints the section, the version files it would update, the entry files it would move or delete, and the commit it would create, and writes nothing.

### `--format json`

`--format json` prints the release as one JSON object and writes nothing: no changelog, no version files, no moves or deletions, no commit, with or without `--dry-run` or `--keep`.

### `commit: true`

With `commit: true` in `.changelogs/config.yml`, a text `bundle` (not `--dry-run`, not `--format json`) commits the changelog file, the version files, and the moved (both sides of each move when the entry was tracked) or deleted entries in one commit with the message `chore: release <version>`. Before writing anything, it checks that git runs, that the current directory is the root of the work tree, and that no other file has uncommitted changes; otherwise it exits 1.

## Output

### Text

`bundle --dry-run`:

```console
$ logcraft bundle --dry-run
# Changelog

## [2.0.0] - 2026-12-07

### Breaking Changes
- Require Node.js 20 or newer (PROJ-101) (coding-agent)

### Features
- Add dark mode to the dashboard (#123) (Dana Reyes)

### Fixes
- Fix the login redirect loop after a session expires (#124) (Sam Okafor)

[dry-run] Would update package.json to 2.0.0

[dry-run] Would delete 3 entry files:
  .changelogs/20261207142949-123-add-dark-mode-to-the-dashboard.yml
  .changelogs/20261207142949-124-fix-the-login-redirect-loop-after-a-sess.yml
  .changelogs/20261207142949-PROJ-101-require-node-js-20-or-newer.yml

[dry-run] No files were changed.
```

The `# Changelog` line appears only when the changelog file has no file heading yet. With `commit: true`, the dry run also prints a line such as `[dry-run] Would commit: chore: release 0.3.2`.

`bundle`:

```console
$ logcraft bundle
Updated CHANGELOG.md
Updated package.json
Deleted 3 entry files from .changelogs/
```

With `--keep`, `Kept <n> entry files (--keep flag set)` replaces the `Deleted` or `Moved` line. A final release with carried entries prints `Moved <n> carried entry files back to .changelogs/` right after it. Then, with an empty `version_files`, comes `Set current_version: "<version>" in .changelogs/config.yml`, and with `commit: true` a last line `Committed chore: release <version>`; the commit records each move back as a rename. The dry run of a final `--keep` with carried entries prints `[dry-run] Would move <n> carried entry files back to .changelogs/` followed by each carried path. With a count of 1, a line that counts files says `entry file`.

`bundle --pre rc`:

```console
$ logcraft bundle --pre rc
Updated CHANGELOG.md
Updated package.json
Moved 1 entry file to .changelogs/prerelease/
```

With an empty `version_files`, a prerelease bundle also prints a reminder to update `current_version`:

```console
$ logcraft bundle --pre rc
Updated CHANGELOG.md
Moved 1 entry file to .changelogs/prerelease/
Set current_version: "0.10.0-rc.1" in .changelogs/config.yml
```

### JSON

`--format json` prints `{version, date, entries}`, with every entry in the same shape as `logcraft list`:

```json
{
  "version": "2.0.0",
  "date": "2026-12-07",
  "entries": [
    {
      "file": ".changelogs/20261207142949-123-add-dark-mode-to-the-dashboard.yml",
      "title": "Add dark mode to the dashboard",
      "type": "feat",
      "bump": "minor",
      "heading": "Features",
      "author": "Dana Reyes",
      "issue_ref": "#123",
      "carried": false
    },
    {
      "file": ".changelogs/20261207142949-124-fix-the-login-redirect-loop-after-a-sess.yml",
      "title": "Fix the login redirect loop after a session expires",
      "type": "fix",
      "bump": "patch",
      "heading": "Fixes",
      "author": "Sam Okafor",
      "issue_ref": "#124",
      "carried": false
    },
    {
      "file": ".changelogs/20261207142949-PROJ-101-require-node-js-20-or-newer.yml",
      "title": "Require Node.js 20 or newer",
      "type": "breaking",
      "bump": "major",
      "heading": "Breaking Changes",
      "author": "coding-agent",
      "issue_ref": "PROJ-101",
      "carried": false
    }
  ]
}
```

In a final release, `entries` lists carried entries first (in file-name order, with `"carried": true`) followed by pending entries (in file-name order, with `"carried": false`), not grouped by section; `logcraft list` shows pending entries first. See [JSON output](../../json-output/#logcraft-bundle).

## Exit codes

| Code | Cause |
| --- | --- |
| 0 | The release was written, previewed, or printed as JSON |
| 1 | Nothing is pending (or carried for a final release); an entry file cannot be read (including a FIFO or another special file); a version file is missing, unsupported, or rejected; the version is invalid or missing, or a computed `--pre` version is not newer than current; carried entries exist on a stable current version; a move target exists or collides with `changelog_path` or a version file; a pending entry a prerelease would move is a symbolic link; `changelog_path` or a version file lies inside `.changelogs/prerelease/` or is a pending entry; `.changelogs/prerelease` exists but is a symbolic link or a file, not a real directory; `changelog_path` is invalid; a `commit: true` precondition failed. |
| 2 | A usage error, such as an unknown `--format` value, an invalid `--pre` identifier, or `--pre` combined with `[VERSION]` |

```console
$ logcraft bundle
Error: No unreleased entries found in .changelogs
```

```console
$ logcraft bundle --pre beta
Error: 1.0.0-beta.1 would not be newer than 1.0.0-rc.1; use a later identifier or bundle the final release
```

```console
$ logcraft bundle --pre 1x
error: invalid value '1x' for '--pre <ID>': --pre must start with a letter and use only letters, digits and hyphens

For more information, try '--help'.
```

## Examples

Preview, then release the computed version:

```sh
logcraft bundle --dry-run
logcraft bundle
```

Cut a release candidate, then roll up into the final release:

```sh
logcraft bundle --pre rc
logcraft bundle
```

Release a version you choose:

```sh
logcraft bundle 1.0.0
```

Write release notes from the pending entries without touching any file:

```sh
logcraft bundle --format json > release.json
```

## See also

- [Cut a release](../../../guides/cut-a-release/)
- [Write the version into your manifests](../../../guides/version-files/)
- [How logcraft works](../../../concepts/how-it-works/)
