---
title: logcraft version
description: 'logcraft version prints the next version and nothing else, for scripts and CI.'
type: reference
sidebar:
  label: version
  order: 6
next:
  link: ../check/
  label: logcraft check
---

`logcraft version` prints the next version and nothing else, for scripts and CI.

`logcraft version` is not the same as `logcraft --version`: `--version` prints the version of logcraft itself.

## Usage

<!-- generated:start cli-help:version -->

```text
Print the next version string (CI-friendly)

Usage: logcraft version [OPTIONS]

Options:
      --format <FORMAT>  Output format (text or json) [default: text] [possible values: text, json]
      --pre <ID>         Compute a prerelease version with this identifier (e.g. rc)
  -h, --help             Print help
```

<!-- generated:end -->

## Options

<!-- generated:start cli-options:version -->

| Name | Value | Default | Description |
| --- | --- | --- | --- |
| `--format` | `text` or `json` | `text` | Output format (text or json) |
| `--pre` | `<ID>` | — | Compute a prerelease version with this identifier (e.g. rc) |
| `-h`, `--help` | — | — | Print help |

<!-- generated:end -->

## What it does

1. Reads `.changelogs/config.yml`, if it exists, and every pending entry in `.changelogs/`.
2. Fails with exit 1 if nothing is pending.
3. Reads the current version from the first file in `version_files`, or from `current_version` when `version_files` is empty, and fails if there is none.
4. Prints the current version bumped by the highest bump level among the pending entries. A prerelease current version graduates: from `1.0.0-rc.1`, any bump gives `1.0.0` (see [Prerelease current versions](../../version-files/#prerelease-current-versions)).

`logcraft version` writes nothing. It computes the same version `logcraft bundle` would release.

## Output

### Text

The next version alone, followed by a newline:

```console
$ logcraft version
2.0.0
```

An MSBuild project with a four-part version prints four parts, such as `1.3.0.0`.

### JSON

`--format json` prints `{current_version, next_version, bump}`. All three are always strings:

```json
{
  "current_version": "1.4.2",
  "next_version": "2.0.0",
  "bump": "major"
}
```

See [JSON output](../../json-output/#logcraft-version).

## Exit codes

| Code | Cause |
| --- | --- |
| 0 | The next version was printed |
| 1 | Nothing is pending, no version is configured, the current version cannot be parsed, an entry file cannot be read, `.changelogs/config.yaml` exists, a version file is missing or not supported, or the config is invalid |
| 2 | A usage error, such as an unknown `--format` value |

Nothing pending, in both formats:

```console
$ logcraft version
Error: No unreleased entries found in .changelogs
```

No version configured:

```console
$ logcraft version
Error: Invalid version string: No current version found. Set current_version in .changelogs/config.yml or add version_files.
```

On exit 1, stdout is empty in both formats.

## Examples

Use the next version in a shell script:

```sh
next=$(logcraft version)
echo "Releasing $next"
```

In a GitHub Actions step, expose it as an output:

```sh
echo "next=$(logcraft version)" >> "$GITHUB_OUTPUT"
```

## See also

- [`logcraft status`](../status/), which exits 0 with nothing pending
- [`logcraft bundle`](../bundle/)
- [Cut a release](../../../guides/cut-a-release/)
