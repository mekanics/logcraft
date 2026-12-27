---
title: Use logcraft from a coding agent
description: 'The exact non-interactive commands a coding agent runs to decide whether a change needs a changelog entry, create it, and confirm it passes logcraft check.'
type: how-to
sidebar:
  label: Use logcraft from a coding agent
  order: 1
next:
  link: ../../reference/json-output/
  label: JSON output
---

A coding agent records a user-visible change by running
`logcraft gen --title "<what-changed-for-users>" --type <type>`, committing
the new file in `.changelogs/` with the change, and confirming with
`logcraft check --base origin/main`. No logcraft command waits for input when
stdin is not a terminal: a missing input is an error that names the flag.

This page is for the agent doing the work, and for the maintainer who sets the
agent up. Commands are shown as `logcraft`. If the repository runs logcraft
another way, such as `cargo run --`, use the command its `AGENTS.md` shows.

## The workflow in four commands

A coding agent runs these commands, in this order, in the repository root:

```sh
# 1. Create the entry (only if the change needs one; see the next section)
logcraft gen --title "<what-changed-for-users>" --type <feat|fix|breaking|chore|docs>

# 2. Commit the entry with the change, in the same pull request
git add .changelogs && git commit -m "<subject>"

# 3. Confirm the change is release-ready (exit 0)
logcraft check --base origin/main --format json

# 4. Confirm the entry is pending and the next version is what you expect
logcraft status --format json
```

## Decide whether a change needs an entry

A change needs a logcraft entry when someone using the published project
would notice it. To decide:

1. Read `entry_required.paths` in `.changelogs/config.yml`. A change to a
   matching path must add an entry, or `logcraft check --base` fails.
2. Paths outside that list can still need an entry, if users would notice.
3. These usually need no entry: dependency bumps, CI or tooling changes,
   refactors with no visible effect, internal docs, and tests-only changes.

When the change needs no entry but touches a required path, add a
`Changelog: skip` trailer instead (see
[Skip a change that needs no entry](#skip-a-change-that-needs-no-entry)).
Never add the trailer to a change a user would notice.

## Choose the entry type and bump

The entry type sets the changelog section and the default bump level.
logcraft's built-in types are:

| Type | Default bump | Section heading (built-in) | Use for |
| --- | --- | --- | --- |
| `feat` | minor | Features | New behaviour users can use |
| `fix` | patch | Fixes | Behaviour that was wrong and now is right |
| `breaking` | major | Breaking Changes | A change that can break a user's existing setup |
| `chore` | patch | Chores | Maintenance a user would notice, such as a new minimum runtime version |
| `docs` | patch | Documentation | Documentation that ships to users |

A project can rename headings and add types in `type_definitions` in
`.changelogs/config.yml`; `logcraft agents` prints this project's actual
table. Omit `--bump` to use the type's default. Pass a higher `--bump` when
the change is bigger than its type suggests. `logcraft check` fails an entry
whose bump is lower than its type's default.

## Create the entry

Run `logcraft gen` with `--title` and `--type`:

```sh
logcraft gen --title "<what-changed-for-users>" --type feat
```

logcraft prints the path of the file it wrote:

```text
Created .changelogs/20261207140124-123-add-dark-mode-to-the-dashboard.yml
```

Write the title for the people who use the project, not for the people who
read the code: "Add dark mode to the dashboard", not "Refactor theme
provider". The title is rendered verbatim in `CHANGELOG.md`.

logcraft fills in the rest:

| Field | Where it comes from | Override |
| --- | --- | --- |
| `bump` | The type's default | `--bump patch\|minor\|major` |
| `issue_ref` | The branch name: `feat/123-…` gives `#123`, `fix/GH-456-…` gives `#456`, `feat/PROJ-101-…` gives `PROJ-101` | `--issue "#123"` or `--issue PROJ-101` |
| `author` | `default_author` in config, then `GIT_AUTHOR_NAME`, then `git config user.name` | `--author "<name>"` |

With no author found, the entry is written without one, unless the project
sets `require_author: true` (see the next section).

## Fix a `gen` error

`logcraft gen` without a terminal exits 2, writes nothing, and names every
missing flag in one message. Re-run with the flags it names.

| Error | Cause | Fix |
| --- | --- | --- |
| `Error: missing --title, --type (stdin is not a terminal, so logcraft cannot prompt). Re-run with --title "<TITLE>" --type feat\|fix\|breaking\|chore\|docs.` | Both required flags missing | Pass `--title` and `--type` |
| `Error: missing --type (stdin is not a terminal, so logcraft cannot prompt). Re-run with --type feat\|fix\|breaking\|chore\|docs.` | `--type` missing | Pass `--type` |
| `Error: missing --bump (stdin is not a terminal, so logcraft cannot prompt). Re-run with --bump patch\|minor\|major.` | A custom type with no default bump | Pass `--bump` |
| `Error: missing --author (stdin is not a terminal, so logcraft cannot prompt). Re-run with --author "<NAME>".` | `require_author: true` and no name in config or git | Pass `--author` |

## Commit the entry before you run `check --base`

The new `.changelogs/*.yml` file must be committed on the branch before
`logcraft check --base` can see it. `check --base` compares commits
(`<base>...HEAD`), not the working tree. An uncommitted entry reports
`"status": "missing"`, and the `remedy` suggests `logcraft gen` again.

:::caution[Important]
If `check` reports `missing` and you already ran `gen`, do
not run `gen` again: that creates a second entry. Commit the file you have
with `git add .changelogs && git commit`, then re-run `check`.
:::

Commit the entry in the same pull request as the change it describes.

## Confirm with `logcraft check`

Run `logcraft check` against the pull request's base branch:

```sh
logcraft check --base origin/main --format json
```

A release-ready change exits 0 and prints:

```json
{
  "ok": true,
  "entries": [],
  "entry_required": {
    "base": "main",
    "status": "satisfied",
    "matched_paths": [],
    "skipped_by": null
  },
  "remedy": null
}
```

This output comes from a local repository checked with `--base main`, so `base` reads `main`. With `--base origin/main` it reads `origin/main`.

Read the result by exit code first, then by field:

| Exit code | Meaning | What to do |
| --- | --- | --- |
| 0 | Release-ready | Nothing |
| 1 | A rule failed | Fix what `entries[].problems` and `entry_required` report |
| 2 | Could not check; stdout is empty | Read stderr; fix the environment (see below) |

`entry_required.status` is one of `not_required`, `satisfied`, `skipped`, or
`missing`. `entries` lists only files with problems. Field names and `code`
values are a stable contract; `message` text is not.

## Fix a `check` failure

`logcraft check` exit 1 lists each problem with a `code`:

| `code` | Meaning | Fix |
| --- | --- | --- |
| `missing` (in `entry_required.status`) | A required path changed and no entry was added in the range | Run `gen` if you have not; commit the entry |
| `unparseable` | The file is not a valid entry (bad YAML, or missing `title`, `type`, or `bump`) | Fix the YAML |
| `empty_title` | `title` is empty | Write a title |
| `unknown_type` | The type is not built-in and not in `type_definitions`; matching is exact | Use a listed type |
| `bump_below_default` | `bump` is lower than the type's default | Raise `bump` |
| `missing_author` | `require_author: true` and no `author` | Add `author` |
| `misnamed_config` | `.changelogs/config.yaml` exists; logcraft reads only `config.yml` | Rename it to `config.yml` |

Example failure, for an entry with an empty title and a misspelt type:

```json
{
  "file": ".changelogs/bad-one.yml",
  "problems": [
    { "code": "empty_title", "message": "title is empty" },
    { "code": "unknown_type", "message": "unknown type `feet`; define it under `type_definitions` or use one of: feat, fix, breaking, chore, docs" }
  ]
}
```

## Fix a `check` that could not run

`logcraft check` exit 2 means it could not decide, and it never passes in that
case. stdout is empty and stderr names the reason:

| stderr | Cause | Fix |
| --- | --- | --- |
| `Error: cannot check: unknown base ref <ref>` | The base branch is not in the clone | `git fetch origin main` |
| ``Error: cannot check: cannot compare origin/main with HEAD: fatal: origin/main...HEAD: no merge base. This is a shallow clone: fetch the full history (in GitHub Actions, actions/checkout with `fetch-depth: 0`)`` | A shallow clone without the merge base | `git fetch --unshallow`, or `fetch-depth: 0` in CI |
| `Error: cannot check: not a git repository` | Not run inside the repository | Run from the repository root |
| `error: the following required arguments were not provided: --base <REF>` | `--allow-missing` without `--base` | Add `--base` |
| `Error: cannot check: invalid entry_required.paths pattern …` | An invalid, absolute, or `..` glob in `entry_required.paths` | Report it to a maintainer; do not edit the policy to pass |

`check --base` needs git 2.22 or later.

## Skip a change that needs no entry

To skip logcraft's entry requirement for a change users will not notice, add
`Changelog: skip` as the last paragraph of a commit message on the branch:

```sh
git commit -m "Rename internal helper" -m "Changelog: skip"
```

`logcraft check --base` then reports:

```console
$ logcraft check --base main
Entry requirement skipped (Changelog: skip trailer).
OK: 0 entries checked
```

The trailer must be the last paragraph; the same words in the middle of a
message do not count. Entries are still validated. Never use the trailer for a
change a user would notice.

## Read the pending release with `logcraft status`

`logcraft status --format json` shows what the next release contains, without
writing anything:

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

`bump` and `next_version` are `null` when nothing is pending.
`current_version` and `next_version` are `null` when the project configures
no version. `logcraft list --format json` returns every pending entry with
its `file`, `title`, `type`, `bump`, `heading`, `author`, and `issue_ref`.

## Rules for coding agents

- Never edit `CHANGELOG.md`. `logcraft bundle` writes it at release time.
- Never change the version in a version file by hand. `logcraft bundle` writes
  it.
- Never run `logcraft bundle` in a feature pull request. Bundling is a release
  step.
- Never edit or delete another change's entry file to make `check` pass.
- Never add `Changelog: skip` to a change a user would notice.
- Never edit `entry_required` in `.changelogs/config.yml` to make `check`
  pass.
- Always pass `--title` and `--type`; never rely on a prompt.

## Set up a repository for agents

This section is for the maintainer. `logcraft agents` prints the project's
changelog rules as Markdown, built from `.changelogs/config.yml`: the types
and bumps, the required paths, the changelog file, and the version files.
Append it to the file your agents read:

```sh
logcraft agents >> AGENTS.md
```

If the repository runs logcraft through another command, say so with
`--command`, and set the base branch with `--base`:

```sh
logcraft agents --command "cargo run --" --base origin/develop
```

`logcraft agents` writes only to stdout and never edits a file. Re-run it
after you change `.changelogs/config.yml`, and replace the old section. Its
full output for a typical project is in
[the AGENTS.md snippet](../../reference/cli/agents/#output).

To get logcraft into an agent's sandbox:

- **JS/TS projects**: add `logcraft-cli` as a devDependency (`pnpm add -D logcraft-cli`, or the equivalent with npm, Yarn, or Bun) and generate the instructions with `pnpm exec logcraft agents --command "pnpm exec logcraft"`. It has no install script, so it works when dependency install scripts are blocked.
- **Rust projects and other sandboxes**: run `cargo binstall logcraft` where Cargo is available (downloads the release archive instead of compiling), or download the static Linux archive; see [Install logcraft](../../install/).

The PyPI package `logcraft-cli` ([#61](https://github.com/mekanics/logcraft/issues/61)) is planned and not available yet. The packages named `logcraft` on npm and PyPI are not this tool.
