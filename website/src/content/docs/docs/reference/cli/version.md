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

1. Reads `.changelogs/config.yml`, if it exists, and every pending entry in `.changelogs/`. With `--pre`, if nothing is pending, it exits 1 before reading `.changelogs/prerelease/`. Otherwise it also reads any carried entries in `.changelogs/prerelease/` and exits 1 if both are empty.
2. Reads the current version from the first file in `version_files`, or from `current_version` when `version_files` is empty, and fails if there is none. Carried entries with a stable current version is an error (exit 1).
3. Prints the current version bumped by the highest bump level among pending and carried entries. With `--pre <ID>`, computes the next prerelease `T-ID.k` (`<ID>` must start with a letter and use only letters, digits, and hyphens, else exit 2); if the result is not newer than the current version, exits 1. Without `--pre`, a prerelease current version graduates: from `1.0.0-rc.1`, any bump gives `1.0.0` (see [Prerelease current versions](../../version-files/#prerelease-current-versions)).

`logcraft version` writes nothing. It computes the next version even for formats where `logcraft bundle --pre` refuses to write a prerelease yet (`pyproject.toml` and MSBuild, until [#138](https://github.com/mekanics/logcraft/issues/138)): `version` computes, and `bundle` validates the write.

## Output

### Text

The next version alone, followed by a newline:

```console
$ logcraft version
2.0.0
```

With `--pre rc` from `0.9.0` and a `feat` entry:

```console
$ logcraft version --pre rc
0.10.0-rc.1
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

With `--pre rc`:

```json
{
  "current_version": "0.9.0",
  "next_version": "0.10.0-rc.1",
  "bump": "minor"
}
```

See [JSON output](../../json-output/#logcraft-version).

## Exit codes

| Code | Cause |
| --- | --- |
| 0 | The next version was printed |
| 1 | Nothing is pending (or carried for a final release), no version is configured, the current version cannot be parsed, carried entries exist on a stable current version, the computed prerelease is not newer than current, an entry file cannot be read, `.changelogs/config.yaml` exists, a version file is missing or not supported, or the config is invalid |
| 2 | A usage error, such as an unknown `--format` value or an invalid `--pre` identifier |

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

Preview the next release candidate:

```sh
logcraft version --pre rc
```

## See also

- [`logcraft status`](../status/), which exits 0 with nothing pending
- [`logcraft bundle`](../bundle/)
- [Cut a release](../../../guides/cut-a-release/)
