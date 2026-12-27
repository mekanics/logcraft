---
title: Exit codes and errors
description: 'Every command exits 0 on success, 1 on an error you fix in the repository, and 2 on a usage error or a missing flag; check also uses 2 when it could not check.'
type: reference
sidebar:
  label: Exit codes and errors
  order: 14
next:
  link: ../../guides/coding-agents/
  label: Use logcraft from a coding agent
---

Every command exits 0 on success, 1 on an error you fix in the repository, and 2 on a usage error or a missing flag; `check` also uses 2 when it could not check.

Errors go to stderr, prefixed with `Error: ` for logcraft's own errors and `error: ` for errors in the command line itself. One failure prints nothing on stderr: a failed `check` in text format, whose report on stdout already ends with `FAILED: <n> problems`. Exit codes are a stable contract; message text is not.

## Summary

| Code | Meaning | Examples |
| --- | --- | --- |
| 0 | Success | The command did what it was asked; `check` found the change release-ready |
| 1 | An error in the repository: fix a file or the config, then run again | No pending entries for `version` or `bundle`; an entry file that cannot be read; a version file that is missing or rejected; an invalid version; `check` found a problem |
| 2 | A usage error: the command line is wrong or incomplete | A missing flag for `gen` without a terminal; an unknown flag or `--format` value; an invalid `--bump`; `--allow-missing` without `--base` |
| 2 | `check` could not check | An unknown base ref, a shallow clone, no git repository, an invalid config |
| 127 | The npm launcher could not find or start the binary | Unsupported platform, optional platform package skipped (`--omit=optional` or `--no-optional`), or binary cannot be started (npm channel only; `logcraft` itself never exits 127) |

## `check` exit codes

| Code | Meaning | stdout |
| --- | --- | --- |
| 0 | Release-ready: every entry is valid, and the entry requirement is `not_required`, `satisfied`, or `skipped` | The report |
| 1 | A rule failed: an entry has a problem, or a required entry is `missing` | The report, in text or JSON. The text report ends with `FAILED: <n> problems` and stderr is empty; with `--format json`, stderr adds `Error: check failed: <n> problems` |
| 2 | `check` could not decide, so it does not pass | Empty |

`check` exits 2 when the config is invalid, a glob in `entry_required.paths` is invalid, absolute, or contains `..`, or, with `--base`, when git cannot run, the directory is not a git repository, the base ref is unknown, or the clone is shallow and has no merge base. `--allow-missing` without `--base` is also exit 2.

| stderr | Cause | Fix |
| --- | --- | --- |
| `Error: cannot check: unknown base ref does-not-exist` | The base ref is not in the clone | Fetch it: `git fetch origin main` |
| ``Error: cannot check: cannot compare origin/main with HEAD: fatal: origin/main...HEAD: no merge base. This is a shallow clone: fetch the full history (in GitHub Actions, actions/checkout with `fetch-depth: 0`)`` | A shallow clone without the merge base | `git fetch --unshallow`, or `fetch-depth: 0` in GitHub Actions |
| `Error: cannot check: not a git repository` | `--base` outside a git repository | Run from the repository root |
| ``Error: cannot check: invalid entry_required.paths pattern `/abs/**`: /abs/** is not a CWD-relative path`` | An invalid, absolute, or `..` glob | Fix `entry_required.paths` |
| `Error: cannot check: YAML parse error: …` | `.changelogs/config.yml` is not a valid config | Fix the config |

## Missing flags

`logcraft gen` without a terminal never prompts. When a required value is missing, it exits 2, writes nothing, and names every missing flag in one message:

```text
Error: missing <flags> (<stream> is not a terminal, so logcraft cannot prompt). Re-run with <how to pass each flag>.
```

`<flags>` lists the missing flags in the order `--title`, `--type`, `--bump`, `--author`. `<stream>` is `stdin`, or `stderr` when stdin is a terminal and stderr is not.

```console
$ logcraft gen
Error: missing --title, --type (stdin is not a terminal, so logcraft cannot prompt). Re-run with --title "<TITLE>" --type feat|fix|breaking|chore|docs.
# exit 2
```

```console
$ logcraft gen --title "Add CSV export"
Error: missing --type (stdin is not a terminal, so logcraft cannot prompt). Re-run with --type feat|fix|breaking|chore|docs.
# exit 2
```

```console
$ logcraft gen --type security --title "Rotate session keys"
Error: missing --bump (stdin is not a terminal, so logcraft cannot prompt). Re-run with --bump patch|minor|major.
# exit 2
```

```console
$ logcraft gen --title "Rotate session keys" --type security
Error: missing --author (stdin is not a terminal, so logcraft cannot prompt). Re-run with --author "<NAME>".
# exit 2
```

The `--bump` error appears for a custom type with no default bump; the `--author` error with `require_author: true` and no name in the config or git.

## Common errors

| Message | Exit | Cause | Fix |
| --- | --- | --- | --- |
| `Error: No unreleased entries found in .changelogs` | 1 | `version` or `bundle` with nothing to release: no pending or carried entries for a final release, or no pending entries for any prerelease bundle (`--pre` or an explicit prerelease version) | Add an entry with `logcraft gen`, or skip the release |
| `Error: <n> entry files cannot be read:` followed by one line per file | 1 | An entry file is not a valid entry, or is a FIFO or another special file (reported as `not a valid entry: not a regular file`, without reading it), or `.changelogs/config.yaml` exists; from `list`, `status`, `version`, `bundle`, and as a problem from `check` | Fix or delete the files; `logcraft check` explains each |
| `Error: .changelogs/prerelease/ holds 1 entry but the current version 1.0.0 in package.json is not a prerelease; bundle the final release explicitly or move the entries back to .changelogs/` | 1 | Carried entries exist while the current version in a version file is stable (`status`, `version`, computed `bundle`) | Run `logcraft bundle <X.Y.Z>`, or move the entries back to `.changelogs/` |
| `Error: .changelogs/prerelease/ holds 2 entries but current_version 1.0.0 in .changelogs/config.yml is not a prerelease; set it to the last prerelease you bundled, bundle the final release explicitly, or move the entries back to .changelogs/` | 1 | Carried entries exist while `current_version` in `.changelogs/config.yml` is stable | Set `current_version` to the last prerelease, run `logcraft bundle <X.Y.Z>`, or move the entries back to `.changelogs/` |
| `Error: 1.0.0-beta.1 would not be newer than 1.0.0-rc.1; use a later identifier or bundle the final release` | 1 | Computed `--pre` version (`version --pre` or `bundle --pre`) is not greater than the current version (an explicit `bundle <VERSION>` is not compared) | Use a later `--pre` identifier, or bundle the final release |
| `Error: pyproject.toml: prerelease versions are not supported in this format yet` | 1 | Writing a prerelease to `pyproject.toml` or an MSBuild file (until [#138](https://github.com/mekanics/logcraft/issues/138)) | Release a stable version, or wait for #138 |
| `Error: IO error: .changelogs/prerelease must be a real directory, not a symbolic link or a file; replace it with a directory, then run this again` | 1 | `.changelogs/prerelease` exists but is a symbolic link (dangling or not), a regular file, or anything else that is not a real directory; from `bundle` (before reading any entry or writing anything), `status`, `list`, and `version` (except `version --pre` with nothing pending, which exits 1 with `No unreleased entries found in .changelogs` first), and as an `unparseable` problem on `.changelogs/prerelease` from `check`. An absent directory is fine | Replace it with a real directory (move the carried entries into it), or delete it, then run again |
| `Error: .changelogs/prerelease/e1.yml already exists; cannot move .changelogs/e1.yml into .changelogs/prerelease/` | 1 | A prerelease bundle would overwrite an existing carried entry | Rename or remove the conflicting file |
| `Error: .changelogs/e1.yml already exists; cannot move .changelogs/prerelease/e1.yml into .changelogs/` | 1 | A final `bundle --keep` would move a carried entry back onto a pending entry of the same name | Rename or remove the conflicting file |
| `Error: IO error: .changelogs/e1.yml is a symbolic link; pending entries must be regular files to be carried into .changelogs/prerelease/. Replace it with a copy of its target, then run this again` | 1 | A prerelease bundle would move a pending entry that is a symbolic link, whatever its target | Replace the link with a copy of its target |
| `Error: IO error: .changelogs/prerelease/e1.yml is a symbolic link; carried entries must be regular files to be moved back to .changelogs/. Replace it with a copy of its target, then run this again` | 1 | A final `bundle --keep` would move back a carried entry that is a symbolic link, whatever its target | Replace the link with a copy of its target |
| `Error: IO error: .changelogs/e1.yml is not a regular file; pending entries must be regular files to be carried into .changelogs/prerelease/. Replace it with a regular file, then run this again` | 1 | A prerelease bundle would move a pending entry that stopped being a regular file after it was read. A FIFO or another special file is normally refused earlier, by every command that reads entries, as an entry file that cannot be read | Replace it with a regular file |
| `Error: Invalid changelog_path: .changelogs/prerelease/history.yml: must not be inside .changelogs/prerelease/, where carried entries live` | 1 | `changelog_path` resolves inside `.changelogs/prerelease/`, following symbolic links; every `bundle` (prerelease or final, with or without `--keep`) checks this before reading any entry or version file | Set `changelog_path` to a path outside `.changelogs/prerelease/` |
| `Error: Invalid version file: .changelogs/prerelease/package.json: must not be inside .changelogs/prerelease/, where carried entries live` | 1 | A path in `version_files` resolves inside `.changelogs/prerelease/`, following symbolic links; every `bundle` (prerelease or final, with or without `--keep`) checks this before reading any entry or version file | Move the version file outside `.changelogs/prerelease/` |
| `Error: Invalid changelog_path: .changelogs/change.yml: must not overwrite the pending entry .changelogs/change.yml` | 1 | `changelog_path` (or a version file, with `Invalid version file:`) is the same file as a pending entry (following symbolic links, and including a hard link on Unix); every `bundle` checks this before writing | Set `changelog_path` (or the version file) to a path that is not an entry file |
| `Error: Invalid changelog_path: .changelogs/prerelease: bundle would move .changelogs/e1.yml to .changelogs/prerelease/e1.yml, inside it, but writes it as a file` | 1 | A move target, of a prerelease or of a final `bundle --keep` moving carried entries back, is or lies under `changelog_path` (or a version file, with `Invalid version file:`) | Set `changelog_path` (or the version file) to a path outside `.changelogs/` |
| `Error: Invalid version string: 1.0.0+sha.1: build metadata (+…) is not supported` | 1 | A version with build metadata passed to `bundle`, or found as the current version | Remove the `+…` suffix |
| `Error: Invalid version string: No current version found. Set current_version in .changelogs/config.yml or add version_files.` | 1 | `version` with no version configured | Set `version_files` or `current_version` |
| ``Error: Invalid version string: No current version found. Use `logcraft bundle <VERSION>` or set current_version in .changelogs/config.yml.`` | 1 | `bundle` with no version configured | Pass the version, or configure one |
| `Error: Invalid version file: package.json: file not found` | 1 | A path in `version_files` does not exist | Fix the path |
| `Error: Invalid version file: setup.py: not a known version file` | 1 | An unsupported file in `version_files` | See [Supported version files](../version-files/) |
| `Error: Invalid changelog_path: /tmp/x.md is not a CWD-relative path` | 1 | An absolute, empty, or `..` `changelog_path` | Use a relative path |
| `Error: YAML parse error: …` | 1 | `.changelogs/config.yml` is not a valid config | Fix the YAML or the value's type |
| `Error: Git error: unrelated dirty files: src/main.rs` | 1 | `bundle` with `commit: true` and other uncommitted changes | Commit or stash them first |
| `error: invalid value '1x' for '--pre <ID>': --pre must start with a letter and use only letters, digits and hyphens` | 2 | An invalid `--pre` identifier | Start with a letter and use only letters, digits, and hyphens (e.g. `rc`) |
| `error: the argument '--pre <ID>' cannot be used with '[VERSION]'` | 2 | Both `--pre` and an explicit `[VERSION]` passed to `bundle` | Pass either `--pre <ID>` or `[VERSION]`, not both |
| `error: invalid value 'yaml' for '--format <FORMAT>'` | 2 | An unknown `--format` value | Use `text` or `json` |
| `error: invalid value 'huge' for '--bump <BUMP>': Invalid bump level: 'huge'. Use patch, minor, or major.` | 2 | An invalid `--bump` | Use `patch`, `minor`, or `major` |
| `error: invalid value '  ' for '--author <AUTHOR>': author cannot be empty` | 2 | A blank `--author` | Pass a name, or leave the flag out |
| `error: the following required arguments were not provided:` | 2 | `--allow-missing` without `--base` | Add `--base <ref>` |

The full list of version file errors is in [Supported version files](../version-files/#rejected-on-purpose).

An entry file that cannot be read stops `list`, `status`, `version`, and `bundle`:

```console
$ logcraft list
Error: 2 entry files cannot be read:
  .changelogs/bad-three.yaml: not a valid entry: title: invalid type: sequence, expected a string at line 1 column 8
  .changelogs/config.yaml: logcraft reads .changelogs/config.yml, so this file is ignored; rename it to config.yml
Fix or delete them, then run this again. `logcraft check` lists every problem.
# exit 1
```

## `check` problem codes

`logcraft check` reports each problem with one of these codes, in the JSON `entries[].problems[].code` field. The text output prints the message after the file name. Most of these captures come from the files shown in [`logcraft check`](../cli/check/#text).

### `unparseable`

The file is not a valid entry: the YAML does not parse, or `title`, `type`, or `bump` is missing or has the wrong type.

```text
.changelogs/bad-three.yaml: not a valid entry: title: invalid type: sequence, expected a string at line 1 column 8
```

Fix the YAML. See [Entry file format](../entry-file/).

`.changelogs/prerelease` itself is reported with this code when it exists but is a symbolic link or a file, and nothing behind it is checked:

```text
.changelogs/prerelease: not a valid entry: must be a real directory, not a symbolic link or a file; replace it with a directory, then run this again
```

### `misnamed_config`

`.changelogs/config.yaml` exists. logcraft reads only `config.yml`, so this config would be ignored.

```text
.changelogs/config.yaml: logcraft reads .changelogs/config.yml, so this file is ignored; rename it to config.yml
```

Rename the file to `config.yml`.

### `empty_title`

`title` is empty or only whitespace.

```text
.changelogs/bad-one.yml: title is empty
```

Write a title for the people who use the project.

### `missing_author`

The config sets `require_author: true`, and the entry has no `author`, or a blank one.

```text
.changelogs/no-author.yml: author is missing and require_author is true in .changelogs/config.yml
```

Add `author: <name>` to the entry.

### `unknown_type`

The type is not one of the built-in types and not a key of `type_definitions`. Matching is exact: `Feat` is not `feat`.

```text
.changelogs/bad-one.yml: unknown type `feet`; define it under `type_definitions` or use one of: feat, fix, breaking, chore, docs
```

Use a listed type, or add the custom type to `type_definitions`.

### `bump_below_default`

`bump` is lower than the type's default bump.

```text
.changelogs/bad-two.yml: bump `patch` is lower than the default `major` for type `breaking`
```

Raise `bump` to the default or higher. A higher bump than the default is fine.

## The npm launcher

When you run logcraft through the npm package `logcraft-cli`, a small Node launcher finds and runs the platform binary. Arguments, stdin, stdout, stderr, and the exit code of `logcraft` pass through unchanged. If `logcraft` is killed by a signal, the launcher exits 128 plus the signal number (or 128 when Node cannot name the signal, such as some Linux real-time signals).

Exit code **127** comes only from the npm launcher; `logcraft` itself exits only 0, 1, or 2. On exit 127, the launcher prints one line on stderr starting with `logcraft-cli:` (a line break or control character in a path is shown escaped). The three messages are:

```text
logcraft-cli: no prebuilt logcraft binary for <platform>-<arch>. Supported: darwin-arm64, darwin-x64, linux-arm64, linux-x64, win32-arm64, win32-x64. Other ways to install: https://mekanics.github.io/logcraft/docs/install/ Or set LOGCRAFT_BINARY to the path of a logcraft binary.
logcraft-cli: the package <package> is not installed. It is an optional dependency of logcraft-cli, and your package manager skipped it (for example with --omit=optional or --no-optional). Reinstall with optional dependencies. Or set LOGCRAFT_BINARY to the path of a logcraft binary.
logcraft-cli: cannot run <path>: <OS error message>. Or set LOGCRAFT_BINARY to the path of a logcraft binary.
```

Set `LOGCRAFT_BINARY=<path>` to make the launcher run a specific binary instead. Give the path of a real `logcraft` binary, not a bare command name such as `logcraft` (which is looked up on `PATH` and could find the launcher itself).
