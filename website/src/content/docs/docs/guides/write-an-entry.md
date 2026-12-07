---
title: Write a good entry
description: 'Title the entry with what changed for users, pick the type that matches that effect, and keep the type''s default bump unless the change is bigger.'
type: how-to
sidebar:
  label: Write a good entry
  order: 3
next:
  link: ../review-pull-requests/
  label: Review entries in pull requests
---

Write the title as what changed for the people who use your project, pick the type that matches that effect, and let the bump default from the type unless the change is bigger.

## Decide whether the change needs an entry

A change needs an entry when someone using the published project would notice it. Dependency bumps, CI changes, refactors with no visible effect, internal docs, and tests-only changes usually need none.

`entry_required.paths` in `.changelogs/config.yml` decides which changes `logcraft check --base` requires an entry for. A change outside those paths can still need one if users would notice it. A change inside them that users would not notice can skip the requirement with a `Changelog: skip` trailer; see [Skip the entry requirement for a change](../skip-a-change/).

## Write the title for users

The title is the line that appears in `CHANGELOG.md`. logcraft renders it verbatim, Markdown included, so write it for the reader of the changelog.

### Describe the effect, not the code

Say what the user sees, not what you changed in the code:

| Write | Not |
| --- | --- |
| Fix the login redirect loop after a session expires | Refactor session middleware |
| Add dark mode to the dashboard | Add ThemeProvider and CSS variables |
| Require Node.js 20 or newer | Bump engines field |

### One change per entry

Two user-visible changes are two entries, even in one pull request. Run `logcraft gen` once for each. Each entry gets its own line, and each can have its own type and bump.

### Style

- Use the imperative ("Add", "Fix", "Require") or the past tense, and keep to one across the project.
- Leave off the trailing period.
- Keep it under about 100 characters. The `logcraft list` table shows the first 40 characters of a title longer than 43.

## Pick the type

The entry type decides the changelog section and the default bump level. logcraft has five built-in types:

| Type | Default bump | Section heading (built-in) | Use for |
| --- | --- | --- | --- |
| `feat` | minor | Features | New behaviour users can use |
| `fix` | patch | Fixes | Behaviour that was wrong and now is right |
| `breaking` | major | Breaking Changes | A change that can break a user's existing setup |
| `chore` | patch | Chores | Maintenance a user would notice, such as a new minimum runtime version |
| `docs` | patch | Documentation | Documentation that ships to users |

A project can rename these headings and add its own types, such as `security`, under `type_definitions`. A custom type needs a type definition, or `logcraft check` fails the entry as an unknown type. Run `logcraft agents` to print the types a project defines. See [Customize entry types and headings](../custom-types/).

## Pick the bump

Leave the bump level to the type: `logcraft gen` without `--bump` writes the type's default. Raise it when the change is bigger than its type suggests, for example a `fix` that changes behaviour some users rely on:

```sh
logcraft gen --title "Return 404 for an unknown user instead of an empty list" --type fix --bump minor
```

A bump below the type's default fails `logcraft check`. A `breaking` entry with `bump: patch` reports:

```text
.changelogs/bad-two.yml: bump `patch` is lower than the default `major` for type `breaking`
```

The release takes the highest bump level among all pending entries, so one `major` entry makes the release a major version.

## Issue reference and author

`logcraft gen` fills in the issue reference and the author for you:

- **Issue reference** (`issue_ref`): from the branch name. `feat/123-…` gives `#123`, `fix/GH-456-…` gives `#456`, and `feat/PROJ-101-…` gives `PROJ-101`. Override it with `--issue "#123"` or `--issue PROJ-101`.
- **Author** (`author`): from `default_author` in the config, then `GIT_AUTHOR_NAME`, then `git config user.name`. Override it with `--author "<name>"`.

Both appear in the changelog line after the title: `- Add dark mode to the dashboard (#123) (Dana Reyes)`. See [`logcraft gen`](../../reference/cli/gen/) for every detection rule.

## Edit an entry

An entry is a YAML file in `.changelogs/`. To change its title, type, or bump, edit the file in the same pull request, then run `logcraft check` to validate it:

```sh
logcraft check
```

Only a newly added entry file satisfies the entry requirement of `logcraft check --base`. Editing an entry that is already on the base branch does not count as adding one.
