---
title: logcraft gen
description: 'logcraft gen writes one entry file to .changelogs/ from flags, prompting only at a terminal.'
type: reference
sidebar:
  label: gen
  order: 3
next:
  link: ../list/
  label: logcraft list
---

`logcraft gen` writes one entry file to `.changelogs/` from flags, prompting only at a terminal.

## Usage

<!-- generated:start cli-help:gen -->

```text
Generate a new changelog entry

Usage: logcraft gen [OPTIONS]

Options:
      --title <TITLE>    Entry title
      --type <TYPE>      Entry type (feat, fix, chore, docs, breaking)
      --bump <BUMP>      Bump level (patch, minor, major)
      --author <AUTHOR>  Author name
      --issue <ISSUE>    Issue reference (e.g. "#123" or "PROJ-101")
  -h, --help             Print help
```

<!-- generated:end -->

## Options

<!-- generated:start cli-options:gen -->

| Name | Value | Default | Description |
| --- | --- | --- | --- |
| `--title` | `<TITLE>` | — | Entry title |
| `--type` | `<TYPE>` | — | Entry type (feat, fix, chore, docs, breaking) |
| `--bump` | `<BUMP>` | — | Bump level (patch, minor, major) |
| `--author` | `<AUTHOR>` | — | Author name |
| `--issue` | `<ISSUE>` | — | Issue reference (e.g. "#123" or "PROJ-101") |
| `-h`, `--help` | — | — | Print help |

<!-- generated:end -->

## What it does

1. Reads `.changelogs/config.yml`, if it exists.
2. Resolves each field of the entry from its flag, the config, git, or a prompt, as described below.
3. Without a terminal, fails with exit 2 if any required value is still missing, naming every missing flag. Nothing is written.
4. Writes the entry to `.changelogs/<file-name>.yml`, creating `.changelogs/` if needed, and prints the path.

### Title and type

`--title` and `--type` are required. At a terminal, `gen` prompts for a missing title and offers a picker for a missing type. The picker lists the keys of `type_definitions` in config order, or the five built-in types when `type_definitions` is empty.

`--type` is lowercased: `--type Feat` writes `type: feat`. Any type name other than `feat`, `fix`, `breaking`, `chore`, and `docs` is a custom type; `logcraft check` fails it unless `type_definitions` defines it.

### Bump

When `--bump` is omitted, `gen` uses the type's default bump: `type_definitions.<type>.bump`, else the built-in default (`feat` minor, `breaking` major, `fix`, `chore`, and `docs` patch). At a terminal, `gen` shows the bump picker, with the default selected, only when it prompted for the title or the type. When `--title` and `--type` are both passed, the default is used without a prompt.

A custom type with no default bump needs `--bump`: without a terminal, `gen` exits 2 and names it; at a terminal, it shows the picker.

### Author

`gen` takes the first non-blank name from:

1. `--author`
2. `default_author` in `.changelogs/config.yml`
3. the `GIT_AUTHOR_NAME` environment variable
4. `git config user.name`, as git resolves it in the current directory, so a repository-local name counts
5. a prompt, at a terminal only

With no name from 1 to 4 and no terminal, `gen` writes the entry without an author. With `require_author: true` in the config, a missing author is an error instead: without a terminal, `gen` exits 2 and names `--author`; at a terminal, it asks until the answer is not blank.

A blank `--author "  "` is rejected before anything else runs:

```console
$ logcraft gen --title "Blank author" --type fix --author "  "
error: invalid value '  ' for '--author <AUTHOR>': author cannot be empty

For more information, try '--help'.
```

### Issue reference

`--issue` sets the issue reference as written, such as `"#123"` or `PROJ-101`. Without it, `gen` reads the current git branch name and detects a reference from its second path segment:

| Branch | `issue_ref` |
| --- | --- |
| `feat/123-add-dark-mode` | `#123` |
| `fix/GH-456-login-bug` | `#456` |
| `fix/GL-77-pipeline` | `#77` |
| `feat/PROJ-101-refactor` | `PROJ-101` |
| `agent/drop-node-18` | none |
| `team/feat/12-nested` | none |

The prefix before the first `/` can be any name. Only the segment right after it is read, so a branch with two prefixes, such as `team/feat/12-nested`, gets no reference. A plain number must be followed by `-`. A tracker key is uppercase letters, `-`, and digits. Outside a git repository, no reference is detected.

### File name

The file name is `<timestamp>-<issue>-<slug>.yml`:

- `<timestamp>` is the local time as `YYYYMMDDHHMMSS`, so files sort by creation time.
- `<issue>` is the issue reference without a leading `#`, with `/` replaced by `-`. It is left out, with its `-`, when the entry has no issue reference.
- `<slug>` is the title in lowercase, with each run of characters other than letters and digits replaced by one `-`, cut to its first 40 bytes.

For example, `logcraft gen --title "Fix the login redirect loop after a session expires" --type fix` on branch `fix/GH-124-login-redirect` writes `.changelogs/<timestamp>-124-fix-the-login-redirect-loop-after-a-sess.yml`.

### File content

The file starts with a line that links it to the entry JSON Schema, for editor validation, followed by the entry. `author` is left out when there is none; `issue_ref` is written as `null`:

```yaml
# yaml-language-server: $schema=https://raw.githubusercontent.com/mekanics/logcraft/v{version}/schemas/entry.schema.json
title: Add CSV export
type: feat
bump: minor
issue_ref: null
```

See [Entry file format](../../entry-file/).

## Output

`gen` prints the path of the file it wrote, relative to the current directory:

```console
$ logcraft gen --title "Add dark mode to the dashboard" --type feat
Created .changelogs/20261207142949-123-add-dark-mode-to-the-dashboard.yml
```

`gen` has no JSON output.

## Exit codes

| Code | Cause |
| --- | --- |
| 0 | The entry was written |
| 1 | The config could not be read, or the file could not be written |
| 2 | A required value is missing without a terminal, or a flag has an invalid value |

### Missing flags without a terminal

Without a terminal, `gen` names every missing flag in one message, in the order `--title`, `--type`, `--bump`, `--author`, and shows how to pass each. The message names `stdin`, or `stderr` when stdin is a terminal but stderr is not.

```console
$ logcraft gen
Error: missing --title, --type (stdin is not a terminal, so logcraft cannot prompt). Re-run with --title "<TITLE>" --type feat|fix|breaking|chore|docs.
```

```console
$ logcraft gen --title "Add CSV export"
Error: missing --type (stdin is not a terminal, so logcraft cannot prompt). Re-run with --type feat|fix|breaking|chore|docs.
```

A custom type with no default bump:

```console
$ logcraft gen --type security --title "Rotate session keys"
Error: missing --bump (stdin is not a terminal, so logcraft cannot prompt). Re-run with --bump patch|minor|major.
```

With `require_author: true` and no name in the config or git:

```console
$ logcraft gen --title "Rotate session keys" --type security
Error: missing --author (stdin is not a terminal, so logcraft cannot prompt). Re-run with --author "<NAME>".
```

The `--type` hint lists the types the picker would offer: the keys of `type_definitions`, or the built-in types.

## Examples

Create an entry; the bump, author, and issue reference are filled in:

```sh
logcraft gen --title "Add dark mode to the dashboard" --type feat
```

Create a breaking entry with an explicit author and issue reference, as a coding agent on a branch without an issue number would:

```console
$ logcraft gen --title "Require Node.js 20 or newer" --type breaking --author coding-agent --issue PROJ-101
Created .changelogs/20261207142949-PROJ-101-require-node-js-20-or-newer.yml
```

Raise the bump above the type's default:

```sh
logcraft gen --title "Return 404 for an unknown user instead of an empty list" --type fix --bump minor
```

## See also

- [Write a good entry](../../../guides/write-an-entry/)
- [Use logcraft from a coding agent](../../../guides/coding-agents/)
- [Customize entry types and headings](../../../guides/custom-types/)
- [`logcraft check`](../check/)
