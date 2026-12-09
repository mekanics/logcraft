---
title: logcraft status
description: 'logcraft status summarises pending entries by type and shows the next version.'
type: reference
sidebar:
  label: status
  order: 5
next:
  link: ../version/
  label: logcraft version
---

`logcraft status` summarises pending entries by type and shows the next version.

## Usage

<!-- generated:start cli-help:status -->

```text
Show status summary of unreleased entries

Usage: logcraft status [OPTIONS]

Options:
      --format <FORMAT>  Output format (text or json) [default: text] [possible values: text, json]
  -h, --help             Print help
```

<!-- generated:end -->

## Options

<!-- generated:start cli-options:status -->

| Name | Value | Default | Description |
| --- | --- | --- | --- |
| `--format` | `text` or `json` | `text` | Output format (text or json) |
| `-h`, `--help` | — | — | Print help |

<!-- generated:end -->

## What it does

1. Reads `.changelogs/config.yml`, if it exists, every pending entry in `.changelogs/`, and any carried entries in `.changelogs/prerelease/`.
2. Reads the current version from the first file in `version_files`, or from `current_version` when `version_files` is empty.
3. Counts pending entries by type and carried entries, takes the highest bump level across both, and computes the next version.

`logcraft status` writes nothing. Unlike `logcraft version`, it exits 0 when nothing is pending and when no version is configured.

## Output

### Text

With pending entries and a version:

```console
$ logcraft status
Unreleased entries: 3
  breaking: 1  feat: 1  fix: 1
Next version: 2.0.0 (major bump)
```

Types are listed in alphabetical order. With pending entries but no version configured, the last line names the bump only:

```console
$ logcraft status
Unreleased entries: 1
  feat: 1
Next bump: minor (no current version detected)
```

With nothing pending:

```console
$ logcraft status
Unreleased entries: 0
  (none)
```

With a carried entry from `0.10.0-rc.1` and one pending `fix` entry:

```console
$ logcraft status
Unreleased entries: 1
  fix: 1
Carried from prereleases: 1
Next version: 0.10.0 (minor bump)
```

### JSON

`--format json` prints `{pending, by_type, carried, bump, current_version, next_version}`:

```json
{
  "pending": 1,
  "by_type": {
    "fix": 1
  },
  "carried": 1,
  "bump": "minor",
  "current_version": "0.10.0-rc.1",
  "next_version": "0.10.0"
}
```

With nothing pending and nothing carried, after a release to `2.0.0`:

```json
{
  "pending": 0,
  "by_type": {},
  "carried": 0,
  "bump": null,
  "current_version": "2.0.0",
  "next_version": null
}
```

`null` means "there is none", never "could not tell":

| Field | `null` when |
| --- | --- |
| `bump` | Nothing is pending and nothing is carried |
| `current_version` | No version is configured: `version_files` is empty and `current_version` is not set |
| `next_version` | Nothing is pending or carried, or no version is configured |

A current version that cannot be parsed, or carried entries on a stable current version, is an error (exit 1, empty stdout), not `null`. See [JSON output](../../json-output/#logcraft-status).

## Exit codes

| Code | Cause |
| --- | --- |
| 0 | The summary was printed, including with nothing pending or no version configured |
| 1 | An entry file cannot be read, `.changelogs/config.yaml` exists, a version file is missing or not supported, the current version cannot be parsed, carried entries exist on a stable current version, or the config is invalid |
| 2 | A usage error, such as an unknown `--format` value |

A prerelease current version, such as `1.0.0-rc.1`, is read. An automatic bump graduates it: with one `feat` entry pending, `next_version` is `1.0.0`. See [Prerelease current versions](../../version-files/#prerelease-current-versions).

A current version with build metadata, such as `1.0.0+sha.1`, or one that is not a version, fails:

```console
$ logcraft status
Error: Invalid version string: not-a-version
```

## Examples

Check that the next release is the one you expect, in a script:

```sh
test "$(logcraft status --format json | jq -r .next_version)" = "2.0.0"
```

Confirm an entry is pending after `logcraft gen`:

```sh
logcraft status --format json | jq .pending
```

## See also

- [`logcraft version`](../version/)
- [Cut a release](../../../guides/cut-a-release/)
- [How logcraft works](../../../concepts/how-it-works/#bump-resolution)
