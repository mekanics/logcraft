---
title: Entry file format
description: 'An entry is a YAML file in .changelogs/ ending in .yml or .yaml, with title, type, and bump required and author and issue_ref optional.'
type: reference
sidebar:
  label: Entry file format
  order: 11
next:
  link: ../json-output/
  label: JSON output
---

An entry is a YAML file in `.changelogs/` ending in `.yml` or `.yaml`, with `title`, `type`, and `bump` required and `author` and `issue_ref` optional.

The machine-readable form of this page is the JSON Schema [`entry.schema.json`](https://github.com/mekanics/logcraft/blob/main/schemas/entry.schema.json).

## Fields

This table is generated from `schemas/entry.schema.json`:

<!-- generated:start schema:entry -->

| Key | Type | Required | Description |
| --- | --- | --- | --- |
| `title` | string | yes | What changed, written for the people who use the project. Must not be blank. |
| `type` | string | yes | The entry type: one of the built-in types `breaking`, `feat`, `fix`, `chore`, and `docs`, or a custom type defined under `type_definitions` in `.changelogs/config.yml`. |
| `bump` | `patch`, `minor`, or `major` | yes | How far the release version moves for this change. |
| `author` | string or null | no | Who made the change. A blank value counts as no author. |
| `issue_ref` | string or null | no | The issue the change belongs to, such as `"#93"` or `PROJ-101`. |

<!-- generated:end -->

`type` is case-sensitive in a file: `Feat` is a custom type, not `feat`. The built-in types are `feat`, `fix`, `breaking`, `chore`, and `docs`; any other value needs a type definition in `.changelogs/config.yml` to pass `logcraft check`.

A minimal entry, written by hand, has three keys:

```yaml
title: Add dark mode to the dashboard
type: feat
bump: minor
```

An entry as `logcraft gen` writes it starts with a line that links it to the schema, for editor validation:

```yaml
# yaml-language-server: $schema=https://raw.githubusercontent.com/mekanics/logcraft/v{version}/schemas/entry.schema.json
title: Add dark mode to the dashboard
type: feat
bump: minor
author: Dana Reyes
issue_ref: '#123'
```

Quote an `issue_ref` that starts with `#`, as `gen` does: unquoted, YAML reads `#123` as a comment.

## File names

Any file directly in `.changelogs/` that ends in `.yml` or `.yaml` is an entry, except:

- `config.yml`, the configuration;
- `config.yaml`, which is flagged as a misnamed config;
- hidden files, whose names start with `.`.

Subdirectories are ignored. `logcraft gen` names files `<timestamp>-<issue>-<slug>.yml`, so they sort by creation time; see [`logcraft gen`](../cli/gen/#file-name). A hand-written entry can have any name, such as `.changelogs/dark-mode.yml`.

## How an entry renders

`logcraft bundle` renders each entry as one line under its type's section:

```markdown
- Add dark mode to the dashboard (#123) (Dana Reyes)
```

The format is `- <title> (<issue_ref>) (<author>)`. The issue reference and the author are left out when the entry has none. The title is copied verbatim, Markdown included.

## Validation

`logcraft check` validates every entry: it must parse, its title must not be blank, its type must be built in or defined, its bump must not be lower than its type's default, and it must have an author when `require_author` is true. See [`logcraft check`](../cli/check/#entry-validation) and the [problem codes](../exit-codes/#check-problem-codes).

The schema checks the shape of one file, but not the config: a schema-valid entry can still fail `check` with an unknown type or a bump below the default.

## Unreadable files fail the command

An entry file that cannot be read is never left out of a release. `list`, `status`, `version`, and `bundle` exit 1 when any entry file is not a valid entry, name every such file, and write nothing:

```console
$ logcraft list
Error: 2 entry files cannot be read:
  .changelogs/bad-three.yaml: not a valid entry: title: invalid type: sequence, expected a string at line 1 column 8
  .changelogs/config.yaml: logcraft reads .changelogs/config.yml, so this file is ignored; rename it to config.yml
Fix or delete them, then run this again. `logcraft check` lists every problem.
```

`logcraft check` reports the same files as `unparseable` and `misnamed_config` problems, along with every other problem. See [ADR-016: An entry file that cannot be read fails the command, and `.yaml` is an entry extension](https://github.com/mekanics/logcraft/blob/main/docs/adr/ADR-016-entry-files-fail-closed-and-yaml-is-an-entry-extension.md).
