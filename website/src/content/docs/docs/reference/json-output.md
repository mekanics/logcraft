---
title: JSON output
description: 'list, status, version, check, and bundle print one JSON object with --format json, or nothing when the command fails; field names are a stable contract.'
type: reference
sidebar:
  label: JSON output
  order: 13
next:
  link: ../exit-codes/
  label: Exit codes and errors
---

`list`, `status`, `version`, `check`, and `bundle` print one JSON object with `--format json`, or nothing when the command fails; field names are a stable contract.

## The contract

These rules hold for every command that takes `--format json`:

- stdout holds exactly one JSON object, pretty-printed, or nothing.
- On failure, stdout is empty, the error is on stderr, and the exit code is 1 or 2.
- `logcraft check` is the exception: on exit 1, a failed rule is its result, so it still prints its report. On exit 2, its stdout is empty too.
- `--format json` never prompts, and `bundle --format json` never writes a file.

Field names, `check` problem `code` values, and `entry_required.status` values are a contract. `message` text is not. Adding a field is a compatible change. Renaming or removing a field, or changing its type, including making it nullable, is a `breaking` change in logcraft's own changelog. See [ADR-013: Coding agents are first-class users of the CLI](https://github.com/mekanics/logcraft/blob/main/docs/adr/ADR-013-agents-are-first-class-users.md).

## The entry object

`list` and `bundle` describe each entry with the same object:

| Field | Type | Value |
| --- | --- | --- |
| `file` | string | The entry file, as `.changelogs/<name>.yml` or `.yaml`, with `/` on every platform |
| `title` | string | The title as written |
| `type` | string | The entry type, such as `feat` or `security` |
| `bump` | string | `patch`, `minor`, or `major` |
| `heading` | string | The section heading the entry renders under, after `type_definitions` |
| `author` | string or `null` | The author, or `null` when the entry has none |
| `issue_ref` | string or `null` | The issue reference, or `null` when the entry has none |

`author` and `issue_ref` are always present.

## `logcraft list`

`{entries}`: every pending entry, in file-name order.

| Field | Type |
| --- | --- |
| `entries` | array of entry objects; empty when nothing is pending |

```json
{
  "entries": [
    {
      "file": ".changelogs/20261207142949-123-add-dark-mode-to-the-dashboard.yml",
      "title": "Add dark mode to the dashboard",
      "type": "feat",
      "bump": "minor",
      "heading": "Features",
      "author": "Dana Reyes",
      "issue_ref": "#123"
    },
    {
      "file": ".changelogs/20261207142949-124-fix-the-login-redirect-loop-after-a-sess.yml",
      "title": "Fix the login redirect loop after a session expires",
      "type": "fix",
      "bump": "patch",
      "heading": "Fixes",
      "author": "Sam Okafor",
      "issue_ref": "#124"
    },
    {
      "file": ".changelogs/20261207142949-PROJ-101-require-node-js-20-or-newer.yml",
      "title": "Require Node.js 20 or newer",
      "type": "breaking",
      "bump": "major",
      "heading": "Breaking Changes",
      "author": "coding-agent",
      "issue_ref": "PROJ-101"
    }
  ]
}
```

## `logcraft status`

`{pending, by_type, bump, current_version, next_version}`:

| Field | Type | Value |
| --- | --- | --- |
| `pending` | number | The count of pending entries |
| `by_type` | object | The count per entry type, keys in alphabetical order; `{}` when nothing is pending |
| `bump` | string or `null` | The highest bump level among the pending entries; `null` when nothing is pending |
| `current_version` | string or `null` | The current version; `null` when no version is configured |
| `next_version` | string or `null` | The next version; `null` when nothing is pending or no version is configured |

```json
{
  "pending": 3,
  "by_type": {
    "breaking": 1,
    "feat": 1,
    "fix": 1
  },
  "bump": "major",
  "current_version": "1.4.2",
  "next_version": "2.0.0"
}
```

## `logcraft version`

`{current_version, next_version, bump}`, all strings. `version` fails, with empty stdout, when nothing is pending or no version is configured, so none of the fields is ever `null`.

```json
{
  "current_version": "1.4.2",
  "next_version": "2.0.0",
  "bump": "major"
}
```

## `logcraft check`

`{ok, entries, entry_required, remedy}`, printed on exit 0 and exit 1:

| Field | Type | Value |
| --- | --- | --- |
| `ok` | boolean | `true` when the check passes |
| `entries` | array | Only the entry files with problems, each `{file, problems}` |
| `entries[].problems` | array | Each `{code, message}`; `code` is one of `unparseable`, `misnamed_config`, `empty_title`, `missing_author`, `unknown_type`, `bump_below_default` |
| `entry_required` | object or `null` | `null` without `--base` |
| `entry_required.base` | string | The `--base` ref as given |
| `entry_required.status` | string | `not_required`, `satisfied`, `skipped`, or `missing` |
| `entry_required.matched_paths` | array of strings | The changed files that need an entry; empty unless `status` is `missing` |
| `entry_required.skipped_by` | string or `null` | `trailer` or `allow_missing` when `status` is `skipped`; otherwise `null` |
| `remedy` | string or `null` | The `logcraft gen` command that adds the missing entry; `null` unless `status` is `missing` |

Entry problems, without `--base`:

```json
{
  "ok": false,
  "entries": [
    {
      "file": ".changelogs/bad-one.yml",
      "problems": [
        {
          "code": "empty_title",
          "message": "title is empty"
        },
        {
          "code": "unknown_type",
          "message": "unknown type `feet`; define it under `type_definitions` or use one of: feat, fix, breaking, chore, docs"
        }
      ]
    },
    {
      "file": ".changelogs/bad-three.yaml",
      "problems": [
        {
          "code": "unparseable",
          "message": "not a valid entry: title: invalid type: sequence, expected a string at line 1 column 8"
        }
      ]
    },
    {
      "file": ".changelogs/bad-two.yml",
      "problems": [
        {
          "code": "bump_below_default",
          "message": "bump `patch` is lower than the default `major` for type `breaking`"
        }
      ]
    },
    {
      "file": ".changelogs/config.yaml",
      "problems": [
        {
          "code": "misnamed_config",
          "message": "logcraft reads .changelogs/config.yml, so this file is ignored; rename it to config.yml"
        }
      ]
    }
  ],
  "entry_required": null,
  "remedy": null
}
```

A missing entry, with `--base`:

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

Both exit 1, and stderr adds `Error: check failed: <n> problem(s)`.

## `logcraft bundle`

`{version, date, entries}`. `bundle --format json` writes nothing: no changelog, no version files, no deletions, no commit.

| Field | Type | Value |
| --- | --- | --- |
| `version` | string | The version the release would have |
| `date` | string | Today's local date, `YYYY-MM-DD` |
| `entries` | array of entry objects | Every pending entry, in file-name order |

```json
{
  "version": "2.0.0",
  "date": "2026-12-07",
  "entries": [
    {
      "file": ".changelogs/20261207142949-123-add-dark-mode-to-the-dashboard.yml",
      "title": "Add dark mode to the dashboard",
      "type": "feat",
      "bump": "minor",
      "heading": "Features",
      "author": "Dana Reyes",
      "issue_ref": "#123"
    },
    {
      "file": ".changelogs/20261207142949-124-fix-the-login-redirect-loop-after-a-sess.yml",
      "title": "Fix the login redirect loop after a session expires",
      "type": "fix",
      "bump": "patch",
      "heading": "Fixes",
      "author": "Sam Okafor",
      "issue_ref": "#124"
    },
    {
      "file": ".changelogs/20261207142949-PROJ-101-require-node-js-20-or-newer.yml",
      "title": "Require Node.js 20 or newer",
      "type": "breaking",
      "bump": "major",
      "heading": "Breaking Changes",
      "author": "coding-agent",
      "issue_ref": "PROJ-101"
    }
  ]
}
```

## `null` versus an error

`null` means "there is none". An error means "logcraft could not tell". The rules for `status` and `version`:

| Situation | `status` | `version` |
| --- | --- | --- |
| Nothing pending | Exit 0; `bump` and `next_version` are `null` | Exit 1, empty stdout |
| No version configured | Exit 0; `current_version` and `next_version` are `null` | Exit 1, empty stdout |
| A current version that cannot be parsed | Exit 1, empty stdout | Exit 1, empty stdout |
| An entry file that cannot be read, or `.changelogs/config.yaml` | Exit 1, empty stdout | Exit 1, empty stdout |

`list` and `bundle` also exit 1 with empty stdout for an entry file that cannot be read. A JSON reader that gets empty stdout should read stderr and the exit code; see [Exit codes and errors](../exit-codes/).
