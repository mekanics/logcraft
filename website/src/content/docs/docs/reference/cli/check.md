---
title: logcraft check
description: 'logcraft check validates every pending entry and, with --base, requires an entry for changes to entry_required.paths.'
type: reference
sidebar:
  label: check
  order: 7
next:
  link: ../agents/
  label: logcraft agents
---

`logcraft check` validates every pending entry and, with `--base`, requires an entry for changes to `entry_required.paths`.

It is the release-readiness gate for CI, a git hook, or a coding agent's own loop. It never reads stdin, never writes a file, and never passes when it could not check.

## Usage

<!-- generated:start cli-help:check -->

```text
Check that entries are valid and that a change needing one has one

Usage: logcraft check [OPTIONS]

Options:
      --base <REF>       Compare HEAD with this base ref (e.g. origin/main) and require an entry for changes matching entry_required.paths
      --allow-missing    Skip the entry-required rule (entries are still validated)
      --format <FORMAT>  Output format (text or json) [default: text] [possible values: text, json]
  -h, --help             Print help
```

<!-- generated:end -->

## Options

<!-- generated:start cli-options:check -->

| Name | Value | Default | Description |
| --- | --- | --- | --- |
| `--base` | `<REF>` | — | Compare HEAD with this base ref (e.g. origin/main) and require an entry for changes matching entry_required.paths |
| `--allow-missing` | — | — | Skip the entry-required rule (entries are still validated) |
| `--format` | `text` or `json` | `text` | Output format (text or json) |
| `-h`, `--help` | — | — | Print help |

<!-- generated:end -->

## What it does

1. Reads `.changelogs/config.yml`, if it exists, and compiles the globs in `entry_required.paths`.
2. Validates every file in `.changelogs/` that ends in `.yml` or `.yaml`, except `config.yml` and hidden files, and flags a `.changelogs/config.yaml`.
3. With `--base <ref>`, runs git to list the files changed between the merge base of `<ref>` and `HEAD`, and the commits in the range, then applies the entry requirement.
4. Prints the report and exits 0, 1, or 2.

### Entry validation

Every pending entry must:

- parse as YAML with a string `title`, a `type`, and a `bump` of `patch`, `minor`, or `major`;
- have a non-empty `title`;
- have a built-in type or one defined under `type_definitions`, matched exactly;
- have a `bump` no lower than its type's default (a type with no default accepts any bump);
- have an `author`, when the config sets `require_author: true`.

Each failure is a problem with a `code`:

| `code` | Meaning |
| --- | --- |
| `unparseable` | The file is not a valid entry: bad YAML, or a missing or wrongly typed `title`, `type`, or `bump` |
| `misnamed_config` | The file is `.changelogs/config.yaml`; logcraft reads only `config.yml` |
| `empty_title` | `title` is empty or blank |
| `missing_author` | `require_author` is true and the entry has no `author` |
| `unknown_type` | The type is not built in and not defined under `type_definitions` |
| `bump_below_default` | `bump` is lower than the type's default |

The `code` values are a stable contract; the `message` text is not. [Exit codes and errors](../../exit-codes/#check-problem-codes) has each message.

### Entry requirement

The entry requirement applies only with `--base`. It compares `<base>...HEAD`: the commits on the current branch since it left the base, not the working tree. An entry file that is not committed does not count.

`entry_required.status` takes one of four values, decided in this order:

| `status` | When |
| --- | --- |
| `not_required` | `entry_required.paths` is absent or empty, or no changed file matches it |
| `satisfied` | A file matches, and the range adds a new `.changelogs/<name>.yml` or `.changelogs/<name>.yaml` |
| `skipped` | A file matches, no entry was added, and a commit in the range has a `Changelog: skip` trailer (`skipped_by: "trailer"`), or `--allow-missing` was passed (`skipped_by: "allow_missing"`) |
| `missing` | A file matches, and none of the above applies. This fails the check |

Only an added entry file counts: editing an existing entry does not satisfy the requirement. Paths are compared relative to the current directory; `*` stays within one directory, `**` crosses directories, and paths under `.changelogs/` never match.

## Output

### Text

Problems first, one line per problem, then the entry requirement, then a summary line:

```console
$ logcraft check
.changelogs/bad-one.yml: title is empty
.changelogs/bad-one.yml: unknown type `feet`; define it under `type_definitions` or use one of: feat, fix, breaking, chore, docs
.changelogs/bad-three.yaml: not a valid entry: title: invalid type: sequence, expected a string at line 1 column 8
.changelogs/bad-two.yml: bump `patch` is lower than the default `major` for type `breaking`
.changelogs/config.yaml: logcraft reads .changelogs/config.yml, so this file is ignored; rename it to config.yml
FAILED: 5 problems
```

The files behind this output:

```yaml
# .changelogs/bad-one.yml
title: ""
type: feet
bump: patch
```

```yaml
# .changelogs/bad-two.yml
title: Drop the v1 API
type: breaking
bump: patch
```

```yaml
# .changelogs/bad-three.yaml
title: [unclosed
```

`.changelogs/config.yaml` is an empty file.

With `--base`, the entry requirement adds one line, or a block when an entry is missing:

| Status | Text |
| --- | --- |
| `not_required` | `No entry required for these changes.` |
| `satisfied` | `Entry requirement satisfied.` |
| `skipped` | `Entry requirement skipped (Changelog: skip trailer).` or `Entry requirement skipped (--allow-missing).` |
| `missing` | The block below |

```console
$ logcraft check --base main
These changes need a changelog entry and none was added:
  src/index.ts
Add one with: logcraft gen --title "<what changed for users>" --type <feat|fix|breaking|chore|docs>
Or add a `Changelog: skip` trailer to a commit in the range.
FAILED: 1 problem
```

The summary line is `OK: <n> entries checked` when the check passes, and `FAILED: <n> problems` when it fails. With a count of 1 the noun is singular: `OK: 1 entry checked`, `FAILED: 1 problem`. A missing entry counts as one problem. The whole report is on stdout; in text format a failed check prints nothing on stderr.

### JSON

`--format json` prints `{ok, entries, entry_required, remedy}`, also on exit 1:

```json
{
  "ok": false,
  "entries": [],
  "entry_required": {
    "base": "main",
    "status": "missing",
    "matched_paths": [
      "src/index.ts"
    ],
    "skipped_by": null
  },
  "remedy": "logcraft gen --title \"<what changed for users>\" --type <feat|fix|breaking|chore|docs>"
}
```

| Field | Value |
| --- | --- |
| `ok` | `true` when the check passes |
| `entries` | Only the files with problems, each `{file, problems}`, with `problems` a list of `{code, message}` |
| `entry_required` | `null` without `--base`; otherwise `{base, status, matched_paths, skipped_by}` |
| `entry_required.matched_paths` | The changed files that need an entry; filled only when `status` is `missing` |
| `entry_required.skipped_by` | `"trailer"` or `"allow_missing"` when `status` is `skipped`, otherwise `null` |
| `remedy` | The `logcraft gen` command to run; set only when `status` is `missing` |

On exit 1, stdout is still exactly that one JSON value, and stderr adds a line for whoever reads the log: `Error: check failed: <n> problems`.

See [JSON output](../../json-output/#logcraft-check) for an example with entry problems.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Release-ready: every entry is valid, and the entry requirement is `not_required`, `satisfied`, or `skipped` |
| 1 | A rule failed: an entry has a problem, or the entry requirement is `missing`. The report is on stdout |
| 2 | `check` could not decide, so it does not pass. stdout is empty and stderr names the reason |

`check` exits 2 when:

- the config is not valid, or a glob in `entry_required.paths` is invalid, absolute, or contains `..`;
- with `--base`: git cannot run, the current directory is not in a git repository, the base ref is unknown, or the clone is shallow and has no merge base;
- `--allow-missing` is passed without `--base`.

With `--base`, git always runs, even when the config has no `entry_required`, so a CI job without full history fails on its first run. `--base` needs git 2.22 or later.

```console
$ logcraft check --base does-not-exist
Error: cannot check: unknown base ref does-not-exist
```

```console
$ logcraft check --base origin/main
Error: cannot check: cannot compare origin/main with HEAD: fatal: origin/main...HEAD: no merge base. This is a shallow clone: fetch the full history (in GitHub Actions, actions/checkout with `fetch-depth: 0`)
```

```console
$ logcraft check
Error: cannot check: invalid entry_required.paths pattern `/abs/**`: /abs/** is not a CWD-relative path
```

## Examples

Validate every pending entry, without git:

```sh
logcraft check
```

Gate a pull request on its base branch:

```sh
logcraft check --base origin/main
```

Validate entries but skip the entry requirement, and read the result as JSON:

```sh
logcraft check --base origin/main --allow-missing --format json
```

## See also

- [Require entries in CI and git hooks](../../../guides/enforce-in-ci/)
- [Skip the entry requirement for a change](../../../guides/skip-a-change/)
- [Exit codes and errors](../../exit-codes/)
- [ADR-014: `logcraft check` enforces entry validity and the entry requirement](https://github.com/mekanics/logcraft/blob/main/docs/adr/ADR-014-logcraft-check.md)
