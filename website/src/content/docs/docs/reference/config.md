---
title: Configuration
description: 'logcraft reads .changelogs/config.yml; every key is optional, and an empty or missing file uses the defaults.'
type: reference
sidebar:
  label: Configuration
  order: 10
next:
  link: ../entry-file/
  label: Entry file format
---

logcraft reads `.changelogs/config.yml`; every key is optional, and an empty or missing file uses the defaults.

Paths in the config are relative to the directory logcraft runs from, normally the repository root. Absolute paths and paths with `..` are rejected. The machine-readable form of this page is the JSON Schema [`config.schema.json`](https://github.com/mekanics/logcraft/blob/main/schemas/config.schema.json).

## Keys

This table is generated from `schemas/config.schema.json`:

<!-- generated:start schema:config -->

| Key | Type | Default | Description |
| --- | --- | --- | --- |
| `changelog_path` | string or null | — | The changelog file, CWD-relative. Unset means `CHANGELOG.md`. |
| `commit` | boolean | — | When true, `bundle` commits the files it changed in one git commit. |
| `current_version` | string or null | `null` | Version `bundle` releases from when no file in `version_files` holds one. |
| `default_author` | string or null | `null` | Author `gen` writes when `--author` is omitted. Takes precedence over `GIT_AUTHOR_NAME` and `git config user.name`. |
| `entry_required` | object or null | — | Paths whose change needs a pending entry, enforced by `check --base`. |
| `entry_required.paths` | array of string | `[]` | CWD-relative globs: `*` stays within one directory, `**` crosses directories. |
| `require_author` | boolean | — | When true, `gen` requires an author: it prompts until one is given, and without a terminal it exits 2 naming `--author`. Default false; omit the key. |
| `type_definitions` | object | `{}` | Heading, default bump, and order per entry type, keyed by type ID such as `feat`, `fix`, or a custom `security`. A key that is not a built-in type defines a custom type. When set, the `gen` picker offers these types in the order they are listed. The built-in types (`breaking`, `feat`, `fix`, `chore`, `docs`) stay valid either way. |
| `type_definitions.*.bump` | `patch`, `minor`, `major`, or null | — | Default bump for the type: pre-selected in the `gen` picker, and used when `--bump` is omitted. |
| `type_definitions.*.heading` | string or null | — | Section heading for this type in the changelog, such as "Bug Fixes" for `fix`. |
| `type_definitions.*.order` | integer or null | — | Position of this type's section in the changelog; lower comes first. Unset uses the built-in order for built-in types and 99 for custom types. |
| `version_files` | array of string | `[]` | CWD-relative manifests, such as `Cargo.toml` or `package.json`, that hold the version. `bundle` reads the current version from them and writes the next one. |
| `type_definitions.*.omit` | boolean | — | **Deprecated.** Removed: every pending entry is rendered. logcraft ignores this key; delete it. |
| `unreleased_dir` | string | — | **Deprecated.** Removed: entries always live in `.changelogs/`. logcraft ignores this key; delete it. |

<!-- generated:end -->

## `version_files`

- **Type**: list of paths. **Default**: `[]`.
- **Effect**: the exact set of manifests logcraft reads the current version from and `bundle` writes the next version into.

The first file supplies the current version. `bundle` writes the next version into every listed file. Each path must exist and be a supported version file, and may be listed once; otherwise `bundle`, `version`, and `status` exit 1 and name the file. An empty list falls back to `current_version` and writes no manifest.

```yaml
version_files: [package.json]
```

Supported files are `package.json`, `Cargo.toml`, `pyproject.toml`, `*.csproj`, `*.fsproj`, `*.vbproj`, and `Directory.Build.props`. See [Supported version files](../version-files/).

## `current_version`

- **Type**: string or `null`. **Default**: `null`.
- **Effect**: the version the next release is computed from, used only when `version_files` is empty.

```yaml
current_version: '1.4.2'
```

Quote the value, so YAML reads it as a string. `bundle` does not update `current_version`: set it to the released version after each release. When `version_files` lists a file, `current_version` is ignored.

## `changelog_path`

- **Type**: string or `null`. **Default**: `CHANGELOG.md`.
- **Effect**: the changelog file `bundle` prepends each release to.

```yaml
changelog_path: apps/web/CHANGELOG.md
```

The path must not be empty, absolute, or contain `..`. `bundle` creates missing parent directories. `init` does not write this key.

## `entry_required`

- **Type**: object with `paths`, or `null`. **Default**: absent, so no change needs an entry.
- **Effect**: the paths whose change needs a new entry, enforced by `logcraft check --base`.

```yaml
entry_required:
  paths: ['src/**', 'Cargo.toml']
```

`paths` is a list of globs, relative to the current directory. `*` matches within one directory, `**` crosses directories, a plain path such as `Cargo.toml` matches only that file, and paths under `.changelogs/` never match. An invalid, absolute, or `..` glob makes `check` exit 2. An absent `entry_required` or an empty `paths` list means no change needs an entry. See [Require entries in CI and git hooks](../../guides/enforce-in-ci/).

## `type_definitions`

- **Type**: map from type name to a type definition. **Default**: `{}`.
- **Effect**: the heading, default bump, and section order per entry type, and any custom types.

```yaml
type_definitions:
  fix:
    heading: Bug Fixes
  security:
    heading: Security
    bump: patch
    order: 0
```

Each type definition takes three optional keys:

| Key | Effect | When unset |
| --- | --- | --- |
| `heading` | The section heading in the changelog | The built-in heading, or the type name for a custom type |
| `bump` | The default bump: used by `gen` when `--bump` is omitted, and the lowest bump `check` accepts | The built-in default; none for a custom type |
| `order` | The section position; lower comes first | The built-in order (0 to 4), or 99 for a custom type |

A key that is not a built-in type defines a custom type; an empty block (`security: {}`) is enough to make `check` accept it. Type names match exactly. When `type_definitions` is set, the `gen` picker offers its keys in the order written. See [Customize entry types and headings](../../guides/custom-types/).

## `default_author`

- **Type**: string or `null`. **Default**: `null`.
- **Effect**: the author `gen` writes when `--author` is omitted, before `GIT_AUTHOR_NAME` and `git config user.name`.

```yaml
default_author: release-bot
```

A blank value counts as unset. Useful for a project where every entry should carry one name, such as a bot.

## `require_author`

- **Type**: boolean. **Default**: `false`.
- **Effect**: when `true`, every entry must have an author.

```yaml
require_author: true
```

With `true`, `gen` without a terminal exits 2 and names `--author` when no name is found, `gen` at a terminal asks until the answer is not blank, and `check` reports `missing_author` for an entry without an author. `init` does not write this key.

## `commit`

- **Type**: boolean. **Default**: `false`.
- **Effect**: when `true`, `bundle` creates one git commit of the files it touched, with the message `chore: release <version>`.

```yaml
commit: true
```

The commit needs git, must run from the root of the work tree, and fails if a file outside the ones `bundle` touches has uncommitted changes. `bundle --dry-run` and `bundle --format json` never commit. No tag, no push. `init` does not write this key.

## Deprecated keys

Two keys from earlier versions are ignored. The schema still accepts them, marked deprecated, so old configs validate. Delete them:

| Key | Was | Now |
| --- | --- | --- |
| `unreleased_dir` | The entry directory | Entries always live in `.changelogs/` |
| `type_definitions.*.omit` | Hide a type from the changelog | Every pending entry renders |

## Full example

logcraft releases itself with logcraft. Its own `.changelogs/config.yml`, as it applies to logcraft 0.2.0:

```yaml
version_files:
  - Cargo.toml

entry_required:
  paths: ["src/**", "Cargo.toml"]

type_definitions:
  breaking:
    heading: "Breaking Changes"
    bump: major
    order: 0
  feat:
    heading: "Features"
    bump: minor
    order: 1
  fix:
    heading: "Bug Fixes"
    bump: patch
    order: 2
  chore:
    heading: "Chores"
    bump: patch
    order: 3
  docs:
    heading: "Documentation"
    bump: patch
    order: 4
```

:::note[Next release]
The next release lists `Cargo.lock` under `version_files` too ([#70](https://github.com/mekanics/logcraft/issues/70)). In 0.2.0, `Cargo.lock` is not a version file.
:::

## `config.yaml` is not read

logcraft reads only `.changelogs/config.yml`. A file named `.changelogs/config.yaml` is ignored as a config, and flagged: `check` reports it as `misnamed_config`, and `bundle`, `version`, `status`, and `list` exit 1:

```console
$ logcraft status
Error: 1 entry file cannot be read:
  .changelogs/config.yaml: logcraft reads .changelogs/config.yml, so this file is ignored; rename it to config.yml
Fix or delete it, then run this again. `logcraft check` lists every problem.
```

Rename it to `config.yml`.

## Unknown keys

At run time, logcraft ignores keys it does not know, so a misspelt key such as `entry_requried` loads without an error and has no effect. The schema rejects unknown keys, so an editor with the YAML language server marks them. See [Validate entries in your editor](../../guides/editor-validation/). Planned ([#110](https://github.com/mekanics/logcraft/issues/110)): report unknown keys at run time.

A key with a value of the wrong type is an error for every command that reads the config:

```console
$ logcraft status
Error: YAML parse error: version_files: invalid type: string "package.json", expected a sequence at line 1 column 16
```
