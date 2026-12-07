---
title: How logcraft works
description: 'Each change adds its own entry file; at release, bundle applies the highest pending bump, prepends one section, writes the version, and deletes the entries.'
type: explanation
sidebar:
  label: How logcraft works
  order: 1
next:
  link: ../entries-not-commits/
  label: Why entries and not commit messages
---

Every change adds an entry file, so no two authors edit the same bytes; at release, logcraft takes the highest bump among the pending entries, renders one section, prepends it to the changelog, writes the version, and deletes the entries.

```text
.changelogs/*.yml  ──  logcraft bundle  ──►  CHANGELOG.md   (one new section, prepended)
                                        ──►  package.json   (the next version)
                                        ──►  entries deleted
```

## The entry directory

Every pending change lives in `.changelogs/` as one small YAML file, next to `config.yml`. The directory is flat and its name is fixed. Two pull requests that each add an entry add two different files, so they never conflict, however many authors or coding agents work in parallel. `logcraft gen` puts a timestamp and the title in each file name, which keeps names unique and sorts them by creation time.

A conflict in `CHANGELOG.md` happens because every change edits the same lines at the top of one file. Moving each change into its own file removes the shared lines. The changelog file is written once per release, by one command. See [ADR-001: File-per-entry changelog fragments](https://github.com/mekanics/logcraft/blob/main/docs/adr/ADR-001-file-per-entry-changelog-fragments.md).

## Bump resolution

Each entry carries a bump level: `patch`, `minor`, or `major`. The release takes the highest one among the pending entries, with `patch` < `minor` < `major`, and applies it to the current version once.

In a project at `1.4.2` with three pending entries, a `feat` (minor), a `fix` (patch), and a `breaking` change (major), the release is major:

```console
$ logcraft status
Unreleased entries: 3
  breaking: 1  feat: 1  fix: 1
Next version: 2.0.0 (major bump)
```

The bump is decided when each change is made, by the person or agent who understands it, and reviewed with it. At release time nobody has to reconstruct which changes were breaking.

## Rendering

`bundle` groups the pending entries by type. Each type becomes one `###` section with its heading: `Breaking Changes`, `Features`, `Fixes`, `Chores`, `Documentation`, or the heading set under `type_definitions`. Sections are ordered by type: `breaking`, `feat`, `fix`, `chore`, `docs`, then custom types, unless `type_definitions` sets an `order`. Each entry is one line: its title, its issue reference, and its author.

```markdown
## [2.0.0] - 2026-12-07

### Breaking Changes
- Require Node.js 20 or newer (PROJ-101) (coding-agent)

### Features
- Add dark mode to the dashboard (#123) (Dana Reyes)

### Fixes
- Fix the login redirect loop after a session expires (#124) (Sam Okafor)
```

Every pending entry renders. There is no type that is hidden from the changelog: if a change should not appear, it should not have an entry. See [ADR-010: Every pending entry renders](https://github.com/mekanics/logcraft/blob/main/docs/adr/ADR-010-every-pending-entry-renders.md).

## Prepending

`bundle` writes the new section at the top of the changelog file, below the file heading. If the file opens with a level-1 heading, such as `# Changelog` or a custom one, that heading and any text before the first `##` heading stay where they are. A file without a level-1 heading gets `# Changelog` first, and a missing file is created. Released sections below are never rewritten. See [ADR-007: Changelog files open with `# Changelog`](https://github.com/mekanics/logcraft/blob/main/docs/adr/ADR-007-changelog-file-heading.md).

## Version files

The current version comes from the first file in `version_files`, such as `package.json` or `Cargo.toml`, or from `current_version` when no file is listed. `bundle` writes the next version into every listed file, so the changelog heading and the version you publish match. logcraft finds the version field by its position in the file, so a dependency with the same version string is never touched. See [ADR-008: Version files are a bidirectional exact set](https://github.com/mekanics/logcraft/blob/main/docs/adr/ADR-008-bidirectional-version-files.md) and [Supported version files](../../reference/version-files/).

## What is deleted and why

After writing the changelog and the version files, `bundle` deletes the entry files it bundled. There is no archive directory. The released section in `CHANGELOG.md` holds what the entries said, and git history holds the files themselves, with their authors and commits. An archive would be a third copy that nothing reads. `bundle --keep` leaves the files in place when you need them. See [ADR-002: Flat `.changelogs/` directory, entries deleted on bundle](https://github.com/mekanics/logcraft/blob/main/docs/adr/ADR-002-flat-changelogs-directory.md).

## What logcraft touches

logcraft writes only inside the current directory:

- `.changelogs/`: `gen` adds entry files, `init` creates the directory and `config.yml`, and `bundle` deletes bundled entries.
- The changelog file, `CHANGELOG.md` by default: only `bundle` writes it.
- The files in `version_files`: only `bundle` writes them.

`bundle --dry-run` and `bundle --format json` write nothing. Absolute paths and paths with `..` are rejected in the config.

logcraft makes no network calls. The only program it runs is `git`, as a subprocess: `gen` reads the branch name and `user.name`, `check --base` reads the diff and the commit trailers, and `bundle` commits when `commit: true` is set. Without git, `gen` still works; `check --base` and `commit: true` fail.
