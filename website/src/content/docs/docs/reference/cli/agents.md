---
title: logcraft agents
description: 'logcraft agents prints this project''s changelog instructions as Markdown for AGENTS.md, CLAUDE.md, or a Cursor rule.'
type: reference
sidebar:
  label: agents
  order: 8
next:
  link: ../bundle/
  label: logcraft bundle
---

`logcraft agents` prints this project's changelog instructions as Markdown for `AGENTS.md`, `CLAUDE.md`, or a Cursor rule.

The instructions tell a coding agent when a change needs an entry, the exact `gen` command to create one, the project's types and bumps, and how to confirm with `check`.

## Usage

<!-- generated:start cli-help:agents -->

```text
Print this project's changelog instructions for AGENTS.md as Markdown

Usage: logcraft agents [OPTIONS]

Options:
      --command <COMMAND>  How to invoke logcraft in the printed commands (e.g. "pnpm exec logcraft", "cargo run --") [default: logcraft]
      --base <REF>         Base ref for the printed `check --base` command [default: origin/main]
  -h, --help               Print help
```

<!-- generated:end -->

## Options

<!-- generated:start cli-options:agents -->

| Name | Value | Default | Description |
| --- | --- | --- | --- |
| `--command` | `<COMMAND>` | `logcraft` | How to invoke logcraft in the printed commands (e.g. "pnpm exec logcraft", "cargo run --") |
| `--base` | `<REF>` | `origin/main` | Base ref for the printed `check --base` command |
| `-h`, `--help` | — | — | Print help |

<!-- generated:end -->

## What it does

1. Reads `.changelogs/config.yml`, if it exists.
2. Prints one Markdown section, `## Changelog entries`, built from the config: `entry_required.paths`, the types and their bumps and headings from `type_definitions`, `changelog_path`, `version_files` or `current_version`, `require_author`, and `default_author`.
3. Uses `--command` as the way to invoke logcraft in every printed command, and `--base` as the ref in the printed `check --base` command.

The output depends only on the config and the two flags: `agents` runs no git, reads no clock, and never reads stdin. It writes only to stdout and never edits a file, so appending it to a file is your choice:

```sh
logcraft agents >> AGENTS.md
```

Re-run it after you change `.changelogs/config.yml`, and replace the old section.

## Output

For a project with the config below, `logcraft agents` prints the Markdown that follows it:

<!-- generated:start agents:demo -->

```yaml
# .changelogs/config.yml
version_files: [package.json]
entry_required:
  paths: ['src/**', 'package.json']
```

````markdown
## Changelog entries

This project records each user-visible change as one YAML entry file in `.changelogs/`, managed with logcraft. At release time `logcraft bundle` turns the pending entries into `CHANGELOG.md`.

### When a change needs an entry

A change to any of these paths needs a new entry: `src/**`, `package.json`. `logcraft check --base origin/main` enforces it and fails when one is missing.

A change that needs no entry passes with a `Changelog: skip` trailer as the last paragraph of a commit message. Never add the trailer to a change a user would notice.

### Create an entry

```sh
logcraft gen --title "<what changed for users>" --type <feat|fix|breaking|chore|docs>
```

Without a terminal, `gen` never prompts: it exits 2 and names every missing flag. `--issue` takes a reference such as `"#93"` or `PROJ-101`; when omitted, it is detected from a branch named like `fix/93-...`. The author defaults to `GIT_AUTHOR_NAME`, then `git config user.name`; with neither, the entry has no author.

| Type | Default bump | Heading |
| --- | --- | --- |
| `feat` | minor | Features |
| `fix` | patch | Fixes |
| `breaking` | major | Breaking Changes |
| `chore` | patch | Chores |
| `docs` | patch | Documentation |

### Rules

- Never edit `CHANGELOG.md` directly. `logcraft bundle` writes it at release time.
- Never change the version in `package.json` by hand. `logcraft bundle` writes it at release time. For a release candidate, run `logcraft bundle --pre rc`; a plain `logcraft bundle` then releases the final version with every entry since the last stable release.
- Commit the new `.changelogs/*.yml` file in the same pull request as the change.

### Confirm

```sh
logcraft status --format json
logcraft check --base origin/main
```

`check` exits 0 when release-ready, 1 when an entry is invalid or a required entry is missing (the output names the files and the `gen` command), and 2 when it could not check, for example a missing base or a shallow clone.
````

<!-- generated:end -->

Without `entry_required` in the config, the "When a change needs an entry" section says that nothing enforces the requirement. This is the output for the config `logcraft init` writes:

<!-- generated:start agents:init -->

```yaml
# .changelogs/config.yml
default_author: null
current_version: null
version_files: []
type_definitions: {}
```

````markdown
## Changelog entries

This project records each user-visible change as one YAML entry file in `.changelogs/`, managed with logcraft. At release time `logcraft bundle` turns the pending entries into `CHANGELOG.md`.

### When a change needs an entry

This project does not configure `entry_required`, so nothing enforces it. Add an entry for every change a user would notice.

### Create an entry

```sh
logcraft gen --title "<what changed for users>" --type <feat|fix|breaking|chore|docs>
```

Without a terminal, `gen` never prompts: it exits 2 and names every missing flag. `--issue` takes a reference such as `"#93"` or `PROJ-101`; when omitted, it is detected from a branch named like `fix/93-...`. The author defaults to `GIT_AUTHOR_NAME`, then `git config user.name`; with neither, the entry has no author.

| Type | Default bump | Heading |
| --- | --- | --- |
| `feat` | minor | Features |
| `fix` | patch | Fixes |
| `breaking` | major | Breaking Changes |
| `chore` | patch | Chores |
| `docs` | patch | Documentation |

### Rules

- Never edit `CHANGELOG.md` directly. `logcraft bundle` writes it at release time.
- This project lists no version files and no `current_version`, so `logcraft bundle` needs the version and only writes `CHANGELOG.md`. For a release candidate, run `logcraft bundle 1.0.0-rc.1`; a later `logcraft bundle <VERSION>` releases the final version with every entry since the last stable release.
- Commit the new `.changelogs/*.yml` file in the same pull request as the change.

### Confirm

```sh
logcraft status --format json
logcraft check --base origin/main
```

`check` exits 0 when release-ready, 1 when an entry is invalid or a required entry is missing (the output names the files and the `gen` command), and 2 when it could not check, for example a missing base or a shallow clone.
````

<!-- generated:end -->

The config changes the output in these ways:

| Config | Effect on the output |
| --- | --- |
| `entry_required.paths` | Lists the paths and the `check --base` command; absent or empty, says nothing enforces it |
| `type_definitions` | Adds custom types to the table and to the `--type` list; a type with no default bump shows `none, pass --bump` and adds a line asking for `--bump` |
| `version_files` | Names the files in the rule against changing the version by hand |
| `current_version`, with no `version_files` | The version rule names `current_version` instead |
| `changelog_path` | Names that file instead of `CHANGELOG.md` |
| `default_author` | Says every entry's author is that name unless `--author` is passed |
| `require_author: true`, with no `default_author` | Says an author is required, and adds `--author "<NAME>"` to the `gen` command |

## Exit codes

| Code | Cause |
| --- | --- |
| 0 | The instructions were printed |
| 1 | The config is not valid, or `changelog_path` is empty, absolute, or contains `..`. Nothing is printed |
| 2 | A usage error, such as an empty `--command` or `--base` |

## Examples

Append the instructions to `AGENTS.md`:

```sh
logcraft agents >> AGENTS.md
```

A repository that runs logcraft through Cargo, with `develop` as the base branch:

```sh
logcraft agents --command "cargo run --" --base origin/develop
```

The printed commands then read `cargo run -- gen …` and `cargo run -- check --base origin/develop`. logcraft's own repository keeps the output of `logcraft agents --command "cargo run --"` in its `AGENTS.md`, and a test there fails when the two differ.

## See also

- [Use logcraft from a coding agent](../../../guides/coding-agents/)
- [Designed for callers without a terminal](../../../concepts/built-for-agents/)
- [ADR-013: Coding agents are first-class users of the CLI](https://github.com/mekanics/logcraft/blob/main/docs/adr/ADR-013-agents-are-first-class-users.md)
