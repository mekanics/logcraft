---
title: logcraft list
description: 'logcraft list prints every pending entry with its type, bump, heading, title, author, and issue reference.'
type: reference
sidebar:
  label: list
  order: 4
next:
  link: ../status/
  label: logcraft status
---

`logcraft list` prints every pending entry with its type, bump, heading, title, author, and issue reference.

## Usage

<!-- generated:start cli-help:list -->

```text
List unreleased changelog entries

Usage: logcraft list [OPTIONS]

Options:
      --format <FORMAT>  Output format (text or json) [default: text] [possible values: text, json]
  -h, --help             Print help
```

<!-- generated:end -->

## Options

<!-- generated:start cli-options:list -->

| Name | Value | Default | Description |
| --- | --- | --- | --- |
| `--format` | `text` or `json` | `text` | Output format (text or json) |
| `-h`, `--help` | — | — | Print help |

<!-- generated:end -->

## What it does

1. Reads `.changelogs/config.yml`, if it exists, for the section headings.
2. Reads every entry file in `.changelogs/`: each file ending in `.yml` or `.yaml`, except `config.yml` and hidden files.
3. Prints one row per entry, in file-name order, which for files that `logcraft gen` wrote is creation order.

`logcraft list` writes nothing. If any entry file cannot be read, or `.changelogs/config.yaml` exists, it prints nothing on stdout and fails with exit 1.

## Output

### Text

One row per entry. `HEADING` is the section the entry renders under. A title longer than 43 characters is cut to its first 40 characters and `...`. A missing author or issue reference shows as `-`:

```console
$ logcraft list
TYPE       BUMP     HEADING                        TITLE                                         AUTHOR          ISSUE REF
-------------------------------------------------------------------------------------------------------------------
feat       minor    Features                       Add dark mode to the dashboard                Dana Reyes      #123
fix        patch    Fixes                          Fix the login redirect loop after a sess...   Sam Okafor      #124
breaking   major    Breaking Changes               Require Node.js 20 or newer                   coding-agent    PROJ-101
```

With no pending entries:

```console
$ logcraft list
No unreleased entries found in .changelogs
```

### JSON

`--format json` prints `{entries}`, with every entry in full. `author` and `issue_ref` are always present, as a string or `null`:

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

With no pending entries, `entries` is empty: `{"entries": []}`, printed over three lines. See [JSON output](../../json-output/#logcraft-list).

## Exit codes

| Code | Cause |
| --- | --- |
| 0 | The entries were listed, including none |
| 1 | An entry file cannot be read, `.changelogs/config.yaml` exists, or the config is invalid |
| 2 | A usage error, such as an unknown `--format` value |

An entry file that cannot be read stops `list`, and the error names every such file:

```console
$ logcraft list
Error: 2 entry files cannot be read:
  .changelogs/bad-three.yaml: not a valid entry: title: invalid type: sequence, expected a string at line 1 column 8
  .changelogs/config.yaml: logcraft reads .changelogs/config.yml, so this file is ignored; rename it to config.yml
Fix or delete them, then run this again. `logcraft check` lists every problem.
```

## Examples

Count the pending entries in a script:

```sh
logcraft list --format json | jq '.entries | length'
```

List the titles of pending `breaking` entries:

```sh
logcraft list --format json | jq -r '.entries[] | select(.type == "breaking") | .title'
```

## See also

- [`logcraft status`](../status/)
- [JSON output](../../json-output/)
- [Entry file format](../../entry-file/)
