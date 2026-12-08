---
title: Validate entries in your editor
description: 'Files that logcraft gen and init write link to a JSON Schema in their first line, so an editor with the YAML language server validates them.'
type: how-to
sidebar:
  label: Validate entries in your editor
  order: 10
next:
  link: ../../reference/entry-file/
  label: Entry file format
---

Files that `logcraft gen` and `logcraft init` write start with a `# yaml-language-server: $schema=…` line, so an editor with the YAML language server validates and completes them with no setup.

## How it works

The first line of an entry that logcraft {version} writes links the file to the entry JSON Schema:

```yaml
# yaml-language-server: $schema=https://raw.githubusercontent.com/mekanics/logcraft/v{version}/schemas/entry.schema.json
```

An editor with the [YAML language server](https://github.com/redhat-developer/yaml-language-server), such as VS Code with the Red Hat YAML extension, reads that line and validates the file against the schema. It completes keys, offers `patch`, `minor`, and `major` for `bump`, and marks a misspelt key. `.changelogs/config.yml`, as `logcraft init` writes it, links to `config.schema.json` the same way.

The URL is pinned to the tag of the logcraft release that wrote the file, so a file keeps validating against the schema it was written for. To YAML, the line is a comment: logcraft and every other YAML reader ignore it, and logcraft never fetches the schema.

## Add it to a hand-written file

A file without the line loads exactly as one with it. To get editor validation in an entry or a config you wrote by hand, copy the first line from a file `logcraft gen` or `logcraft init` wrote, or paste the matching line:

```yaml
# yaml-language-server: $schema=https://raw.githubusercontent.com/mekanics/logcraft/v{version}/schemas/entry.schema.json
title: Add dark mode to the dashboard
type: feat
bump: minor
```

For `.changelogs/config.yml`, use `config.schema.json` in place of `entry.schema.json`.

## Validate without an editor

The schemas are plain JSON Schema (draft 2020-12), in the repository under [`schemas/`](https://github.com/mekanics/logcraft/tree/main/schemas): `entry.schema.json` and `config.schema.json`. Any JSON Schema validator that reads YAML can check an entry against `entry.schema.json`, for example in a pre-commit hook. The [Entry file format](../../reference/entry-file/) and [Configuration](../../reference/config/) pages list every key from the schemas.

## Schema-valid is not check-valid

An entry that passes the schema can still fail `logcraft check`. The schema cannot see `.changelogs/config.yml`, so it accepts any string as `type`. `logcraft check` is the one that rejects an unknown custom type and a `bump` below the type's default:

```sh
logcraft check
```

Run `logcraft check` after editing an entry by hand, or let CI run it; see [Require entries in CI and git hooks](../enforce-in-ci/).

## Unknown keys

The schemas are strict: a key they do not define is an error, so an editor marks a typo such as `issue:` for `issue_ref:`. logcraft itself ignores unknown keys when it reads a file, so the same typo loads without an error at run time.

:::note[Planned (#110)]
Reporting unknown keys at run time is planned in [#110](https://github.com/mekanics/logcraft/issues/110). Until then, rely on the editor or a schema validator to catch them.
:::

Two removed config keys stay valid in the schema, marked deprecated, so old configs do not turn red: `unreleased_dir` and `type_definitions.*.omit`. logcraft ignores both; delete them.

## Files written by a source build

A file written by logcraft built from source points at the tag of the version in that build's `Cargo.toml`. If that tag does not exist yet, the editor shows "unable to load schema". Pending entries are deleted at the next `bundle`, but a `config.yml` keeps its first line: change the version in the URL to a released one, such as `v{version}`.
