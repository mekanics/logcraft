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

1. Reads `.changelogs/config.yml`, if it exists, and every pending entry. If an entry file cannot be read, or `.changelogs/config.yaml` exists, it stops before writing anything. If nothing is pending, it exits 1.
2. Opens every file in `version_files`. A missing or unsupported file stops it before writing anything.
3. Resolves the version: the `[VERSION]` argument if given; otherwise the current version, from the first version file or `current_version`, bumped by the highest bump level among the pending entries. A prerelease current version graduates: from `1.0.0-rc.1`, any bump gives `1.0.0` (see [Prerelease current versions](../../version-files/#prerelease-current-versions)).
4. Renders the release section: `## [<version>] - <date>`, with the date in local time as `YYYY-MM-DD`, then one `### <heading>` section per entry type, in type order.
5. Prepends the section to the changelog file (`CHANGELOG.md`, or `changelog_path`), after the file heading and any preamble. A file without a level-1 heading gets `# Changelog` first; a missing file is created, with any missing parent directories.
6. Writes the version into every file in `version_files`.
7. Deletes the bundled entry files, unless `--keep` is passed.
8. With `commit: true` in the config, creates one git commit of the files it touched.

`bundle` never rewrites an older release. It does not change `current_version` in the config.

### The `[VERSION]` argument

A version passed to `bundle` replaces the computed one. It must be `X.Y.Z`, with one optional leading `v`, or `X.Y.Z.B` when every file in `version_files` is an MSBuild file. A prerelease such as `1.0.0-rc.2`, build metadata such as `1.0.0+sha.1`, or anything that is not a version exits 1 and writes nothing. Bundling a prerelease is planned in [#137](https://github.com/mekanics/logcraft/issues/137). A project with no version configured needs the argument.

### How an entry renders

Each entry is one line under its type's section: `- <title> (<issue_ref>) (<author>)`. The issue reference and author are left out when the entry has none. Sections are ordered by `type_definitions.<type>.order`, else the built-in order (`breaking`, `feat`, `fix`, `chore`, `docs`), with custom types last; within a section, entries are in file-name order.

### `--dry-run`

`--dry-run` prints the section, the version files it would update, the entry files it would delete, and the commit it would create, and writes nothing.

### `--format json`

`--format json` prints the release as one JSON object and writes nothing: no changelog, no version files, no deletions, no commit, with or without `--dry-run` or `--keep`.

### `commit: true`

With `commit: true` in `.changelogs/config.yml`, a text `bundle` (not `--dry-run`, not `--format json`) commits the changelog file, the version files, and the deleted entries in one commit with the message `chore: release <version>`. Before writing anything, it checks that git runs, that the current directory is the root of the work tree, and that no other file has uncommitted changes; otherwise it exits 1.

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

[dry-run] Would delete 3 entry file(s):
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
Deleted 3 entry file(s) from .changelogs/
```

With `--keep`, the last line is `Kept <n> entry file(s) (--keep flag set)`. With `commit: true`, a last line `Committed chore: release <version>` follows.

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
      "issue_ref": "#123"
    },
    {
      "file": ".changelogs/20261207142949-124-fix-the-login-redirect-loop-after-a-sess.yml",
      "title": "Fix the login redirect loop after a session expires",
      "type": "fix",
      "bump": "patch",
      "heading": "Fixes",
      "author": "Sam Okafor",
      "issue_ref": "#124"
    },
    {
      "file": ".changelogs/20261207142949-PROJ-101-require-node-js-20-or-newer.yml",
      "title": "Require Node.js 20 or newer",
      "type": "breaking",
      "bump": "major",
      "heading": "Breaking Changes",
      "author": "coding-agent",
      "issue_ref": "PROJ-101"
    }
  ]
}
```

`entries` is in file-name order, not grouped by section. See [JSON output](../../json-output/#logcraft-bundle).

## Exit codes

| Code | Cause |
| --- | --- |
| 0 | The release was written, previewed, or printed as JSON |
| 1 | Nothing is pending; an entry file cannot be read; a version file is missing, unsupported, or rejected; the version is invalid or missing; `changelog_path` is invalid; a `commit: true` precondition failed. Nothing is written |
| 2 | A usage error, such as an unknown `--format` value |

```console
$ logcraft bundle
Error: No unreleased entries found in .changelogs
```

```console
$ logcraft bundle 1.0.0-rc.2
Error: Invalid version string: 1.0.0-rc.2: bundling a prerelease is not supported yet
```

## Examples

Preview, then release the computed version:

```sh
logcraft bundle --dry-run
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
