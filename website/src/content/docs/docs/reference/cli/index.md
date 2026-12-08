---
title: CLI reference
description: 'logcraft has eight commands — init, gen, list, status, version, check, agents, and bundle — and every one runs without a terminal.'
type: reference
sidebar:
  label: CLI overview
  order: 1
next:
  link: gen/
  label: logcraft gen
---

logcraft has eight commands: `init`, `gen`, `list`, `status`, `version`, `check`, `agents`, and `bundle`; every one runs without a terminal.

## Commands

Each command has its own page. The list comes from `logcraft --help`:

<!-- generated:start cli-commands -->

| Command | What it does |
| --- | --- |
| [`logcraft init`](init/) | Initialize changelog configuration and directories |
| [`logcraft gen`](gen/) | Generate a new changelog entry |
| [`logcraft list`](list/) | List unreleased changelog entries |
| [`logcraft status`](status/) | Show status summary of unreleased entries |
| [`logcraft version`](version/) | Print the next version string (CI-friendly) |
| [`logcraft check`](check/) | Check that entries are valid and that a change needing one has one |
| [`logcraft agents`](agents/) | Print this project's changelog instructions for AGENTS.md as Markdown |
| [`logcraft bundle`](bundle/) | Bundle unreleased entries into the changelog file |

<!-- generated:end -->

## Global options

`logcraft --help` prints the command list and the two global options:

<!-- generated:start cli-help:logcraft -->

```text
Conflict-free changelog management CLI

Usage: logcraft <COMMAND>

Commands:
  init     Initialize changelog configuration and directories
  gen      Generate a new changelog entry
  list     List unreleased changelog entries
  status   Show status summary of unreleased entries
  version  Print the next version string (CI-friendly)
  check    Check that entries are valid and that a change needing one has one
  agents   Print this project's changelog instructions for AGENTS.md as Markdown
  bundle   Bundle unreleased entries into the changelog file
  help     Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version
```

<!-- generated:end -->

| Option | Effect |
| --- | --- |
| `-h`, `--help` | Print help. `logcraft <command> --help` prints the help of one command. |
| `-V`, `--version` | Print `logcraft` and the version, for example `logcraft {version}`. |

## Conventions shared by every command

### Working directory

Every path resolves from the current directory: `.changelogs/`, `.changelogs/config.yml`, the changelog file, the version files, and the globs in `entry_required.paths`. Run logcraft from the repository root. No command searches parent directories.

### Configuration

Every command reads `.changelogs/config.yml` if it exists. Without it, every key has its default. A config that is not valid YAML, or has a key of the wrong type, fails every command except `init`. See [Configuration](../config/).

### No prompts without a terminal

Only `logcraft gen` prompts, and only when both stdin and stderr are terminals. Without a terminal, `gen` never waits: it exits 2 and names every missing flag. No other command reads stdin.

### Output formats

`list`, `status`, `version`, `check`, and `bundle` take `--format text` (the default) or `--format json`. `markdown` is accepted as an alias of `text`. Any other value exits 2:

```console
$ logcraft list --format yaml
error: invalid value 'yaml' for '--format <FORMAT>'
  [possible values: text, json]

For more information, try '--help'.
```

JSON output is one object on stdout, or nothing when the command fails. See [JSON output](../json-output/).

### Exit codes

Every command exits 0 on success, 1 on an error you fix in the repository, and 2 on a usage error or a missing flag. `logcraft check` also exits 2 when it could not check. See [Exit codes and errors](../exit-codes/).
