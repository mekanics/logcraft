---
title: logcraft init
description: 'logcraft init creates .changelogs/ and a default config.yml, and never overwrites an existing config.'
type: reference
sidebar:
  label: init
  order: 2
next:
  link: ../gen/
  label: logcraft gen
---

`logcraft init` creates `.changelogs/` and a default `config.yml`, and never overwrites an existing config.

## Usage

<!-- generated:start cli-help:init -->

```text
Initialize changelog configuration and directories

Usage: logcraft init

Options:
  -h, --help  Print help
```

<!-- generated:end -->

## Options

<!-- generated:start cli-options:init -->

| Name | Value | Default | Description |
| --- | --- | --- | --- |
| `-h`, `--help` | — | — | Print help |

<!-- generated:end -->

## What it does

1. Creates the entry directory `.changelogs/` in the current directory, if it does not exist.
2. Writes `.changelogs/config.yml` with the default settings, if no `config.yml` exists. An existing `config.yml` is left as it is, and `init` prints a warning.
3. Prints a hint to run `logcraft agents`.

`logcraft init` is safe to run again: it never overwrites a file. It asks no questions. It does not create `CHANGELOG.md`; `bundle` creates it at the first release.

The config it writes holds the defaults, after a first line that links the file to its JSON Schema for editor validation:

```yaml
# yaml-language-server: $schema=https://raw.githubusercontent.com/mekanics/logcraft/v{version}/schemas/config.schema.json
default_author: null
current_version: null
version_files: []
type_definitions: {}
```

The version in the URL is the version of the logcraft that wrote the file. Every key is optional; see [Configuration](../../config/).

## Output

The first run prints what it created:

```console
$ logcraft init
Created .changelogs/
Created .changelogs/config.yml
Next: run `logcraft agents` and paste its output into AGENTS.md so coding agents follow this project's changelog rules.
```

A second run prints the warning on stderr and the hint on stdout:

```console
$ logcraft init
Warning: .changelogs/config.yml already exists, skipping.
Next: run `logcraft agents` and paste its output into AGENTS.md so coding agents follow this project's changelog rules.
```

`logcraft init` has no JSON output.

## Exit codes

| Code | Cause |
| --- | --- |
| 0 | The directory and config exist, created now or before |
| 1 | A file could not be written, for example because the directory is read-only |
| 2 | A usage error, such as an unknown flag |

## Examples

Set up logcraft in a repository and give coding agents the project's rules:

```sh
logcraft init
logcraft agents >> AGENTS.md
```

## See also

- [Add logcraft to an existing project](../../../guides/add-to-an-existing-project/)
- [Quickstart](../../../quickstart/)
- [`logcraft agents`](../agents/)
