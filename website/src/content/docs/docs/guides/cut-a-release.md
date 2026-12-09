---
title: Cut a release
description: 'Preview with logcraft bundle --dry-run, then run logcraft bundle to write CHANGELOG.md and your version files; tag and publish with your own tools.'
type: how-to
sidebar:
  label: Cut a release
  order: 7
next:
  link: ../version-files/
  label: Write the version into your manifests
---

Run `logcraft bundle --dry-run` to preview, then `logcraft bundle` to prepend the section to `CHANGELOG.md`, write the version into your version files, and delete the bundled entries; tag and publish with your own tools.

Most examples on this page come from a project with three pending entries and `package.json` at `1.4.2`.

## Preview the next version

`logcraft status` shows the pending entries by type and the next version. `logcraft version` prints the next version alone, for scripts:

```console
$ logcraft status
Unreleased entries: 3
  breaking: 1  feat: 1  fix: 1
Next version: 2.0.0 (major bump)
$ logcraft version
2.0.0
```

The next version is the current version bumped by the highest bump level among the pending and carried entries. One `breaking` entry makes it a major release.

A prerelease current version graduates to its final version when every number below the bump level is zero. With `package.json` at `1.0.0-rc.1` and one `feat` entry, the next version is `1.0.0`, not `1.1.0`:

```console
$ logcraft status
Unreleased entries: 1
  feat: 1
Next version: 1.0.0 (minor bump)
```

The rule for every bump is in [Prerelease current versions](../../reference/version-files/#prerelease-current-versions).

## Preview the release

`logcraft bundle --dry-run` prints the section it would write, the version files it would update, and the entry files it would delete. It writes nothing:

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
  .changelogs/<timestamp>-123-add-dark-mode-to-the-dashboard.yml
  .changelogs/<timestamp>-124-fix-the-login-redirect-loop-after-a-sess.yml
  .changelogs/<timestamp>-PROJ-101-require-node-js-20-or-newer.yml

[dry-run] No files were changed.
```

The `# Changelog` line appears because this project has no `CHANGELOG.md` yet; `bundle` adds the file heading to a new file. The date is today's date in local time. `<timestamp>` stands for the time each entry was created.

## Bundle

`logcraft bundle` writes the release:

```console
$ logcraft bundle
Updated CHANGELOG.md
Updated package.json
Deleted 3 entry file(s) from .changelogs/
```

It did three things:

1. Prepended the release section to `CHANGELOG.md`, after the file heading and any preamble. Older releases are never rewritten.
2. Wrote `2.0.0` into every file in `version_files`.
3. Deleted the bundled entry files from `.changelogs/`.

The resulting `CHANGELOG.md`:

```markdown
# Changelog

## [2.0.0] - 2026-12-07

### Breaking Changes
- Require Node.js 20 or newer (PROJ-101) (coding-agent)

### Features
- Add dark mode to the dashboard (#123) (Dana Reyes)

### Fixes
- Fix the login redirect loop after a session expires (#124) (Sam Okafor)
```

`bundle` stops before writing anything when there is nothing to release, or when an entry file cannot be read:

```console
$ logcraft bundle
Error: No unreleased entries found in .changelogs
```

Both exit 1. For an unreadable entry file, the error lists every such file; `logcraft check` explains each one.

## Cut a prerelease

Pass `--pre <ID>` to cut a release candidate (or any identifier starting with a letter and using only letters, digits, and hyphens). Starting from `0.9.0` with a `feat` entry:

```console
$ logcraft version --pre rc
0.10.0-rc.1
$ logcraft bundle --pre rc
Updated CHANGELOG.md
Updated package.json
Moved 1 entry file(s) to .changelogs/prerelease/
```

The prerelease lists only the pending entries and, unless `--keep` is passed, moves them into `.changelogs/prerelease/` as **carried** entries. Add another entry (`fix`) and cut the next candidate:

```console
$ logcraft status
Unreleased entries: 1
  fix: 1
Carried from prereleases: 1
Next version: 0.10.0 (minor bump)
$ logcraft bundle --pre rc
Updated CHANGELOG.md
Updated package.json
Moved 1 entry file(s) to .changelogs/prerelease/
```

When ready for the final release, run a plain `logcraft bundle`. It rolls up carried plus pending entries into `0.10.0` and, unless `--keep` is passed, deletes both and removes `.changelogs/prerelease/` if empty. With `--keep`, it moves the carried entries back to `.changelogs/` instead (see [Keep the entry files](#keep-the-entry-files)):

```console
$ logcraft bundle
Updated CHANGELOG.md
Updated package.json
Deleted 2 entry file(s) from .changelogs/
```

With an empty `version_files`, `bundle --pre` prints `Set current_version: "<v>" in .changelogs/config.yml` so you can update `current_version` by hand. Until [#138](https://github.com/mekanics/logcraft/issues/138), writing a prerelease to `pyproject.toml` or an MSBuild file exits 1 (`<path>: prerelease versions are not supported in this format yet`).

## Choose the version yourself

Pass a version to `bundle` to release that version instead of the computed one:

```sh
logcraft bundle 1.0.0
```

The version accepts `X.Y.Z`, one leading `v` (`v1.0.0`), a fourth part `X.Y.Z.B` when every file in `version_files` is an MSBuild file, or a prerelease such as `1.0.0-rc.1`. A build-metadata suffix is an error, exits 1, and writes nothing:

```console
$ logcraft bundle 1.0.0+sha.1
Error: Invalid version string: 1.0.0+sha.1: build metadata (+…) is not supported
```

Passing both `--pre` and an explicit version is an error (exit 2).

A project with no version configured needs the explicit version. Without one, `bundle` exits 1:

```console
$ logcraft bundle
Error: Invalid version string: No current version found. Use `logcraft bundle <VERSION>` or set current_version in .changelogs/config.yml.
```

## Commit the release

`bundle` leaves its changes in the working tree for you to commit. Commit them by hand:

```sh
git add -A && git commit -m "Release 2.0.0"
```

Or set `commit: true` in `.changelogs/config.yml`. `bundle` then creates one commit of the files it touched, with the message `chore: release <version>`:

```console
$ logcraft bundle
Updated CHANGELOG.md
Updated package.json
Deleted 1 entry file(s) from .changelogs/
Committed chore: release 0.4.0
```

With `commit: true`, `bundle --dry-run` names the commit it would create, for example `[dry-run] Would commit: chore: release 0.3.2`. The commit needs git, and two conditions, checked before anything is written:

- `bundle` runs from the root of the git work tree.
- No file outside the ones `bundle` touches has uncommitted changes. Otherwise it exits 1, for example with `Error: Git error: unrelated dirty files: src/`.

`commit: true` creates no tag and pushes nothing.

## Keep the entry files

`bundle --keep` writes the changelog file and the version files, and leaves the entry files in `.changelogs/`:

```console
$ logcraft bundle --keep
Updated CHANGELOG.md
Updated package.json
Kept 1 entry file(s) (--keep flag set)
```

A later `bundle` releases the kept entries again. Delete them yourself once you no longer need them.

A final release with `--keep` also moves the carried entries back from `.changelogs/prerelease/` to `.changelogs/`, byte-identical, and removes the emptied directory, so `status` counts them as pending and the next `bundle` releases them with any new entries:

```console
$ logcraft bundle --keep
Updated CHANGELOG.md
Updated package.json
Kept 2 entry file(s) (--keep flag set)
Moved 1 carried entry file(s) back to .changelogs/
```

If a pending entry has the same file name as a carried one, `bundle --keep` exits 1, naming both files, and changes nothing. A prerelease with `--keep` moves nothing.

## Get the release as JSON

`logcraft bundle --format json` prints the release as one JSON object and writes nothing, with or without `--dry-run` or `--keep`. Use it to build release notes:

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

`entries` lists the entries in file-name order, not by section. See [JSON output](../../reference/json-output/#logcraft-bundle) for the shape.

## Then tag and publish

logcraft stops at the files. Tag the release commit, push, and publish with your own tools, for example:

```sh
git tag v2.0.0 && git push origin v2.0.0
```

logcraft releases itself this way: its maintainer's procedure is in [`docs/releasing.md`](https://github.com/mekanics/logcraft/blob/main/docs/releasing.md).
