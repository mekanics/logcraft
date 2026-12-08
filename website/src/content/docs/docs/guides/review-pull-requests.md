---
title: Review entries in pull requests
description: 'Let CI check that an entry is present and valid, and review only whether its title says what changed for users and its type and bump are right.'
type: how-to
sidebar:
  label: Review entries in pull requests
  order: 6
next:
  link: ../enforce-in-ci/
  label: Require entries in CI and git hooks
---

Let CI decide whether an entry is present and valid, and spend review on two questions only: does the title say what changed for users, and are the type and bump right?

An entry is one small YAML file in the diff, so you can review it on a phone. logcraft never rewrites its wording: what you approve is what `CHANGELOG.md` gets.

## What CI already checked

When `logcraft check --base origin/main` passes in CI, these are already true, and you do not need to check them by hand:

- A change to a path in `entry_required.paths` added an entry, or a commit carries a `Changelog: skip` trailer, or the job ran with `--allow-missing`.
- Every pending entry parses as YAML with `title`, `type`, and `bump`.
- Every title is non-empty.
- Every type is built in or defined under `type_definitions`.
- No bump is lower than its type's default.
- Every entry has an author, when the project sets `require_author: true`.

To set the check up, see [Require entries in CI and git hooks](../enforce-in-ci/).

## What only you can judge

`logcraft check` cannot read intent. Three things are left to the reviewer.

### The wording

The title should say what changed for the people who use the project, not restate the commit. "Fix the login redirect loop after a session expires" tells a user something; "Refactor session middleware" does not. See [Write a good entry](../write-an-entry/).

### The type and bump

Is this `fix` really `breaking`? `logcraft check` rejects a bump below the type's default, but it cannot know that a change breaks existing setups. A breaking change filed as a `fix` with `bump: patch` passes `check` and ships as a patch release.

### A skip

Does the change behind a `Changelog: skip` trailer, or a `skip-changelog` label, really need no entry? A skipped change that users notice never reaches the changelog.

## Ask for a change

Comment on the line of the entry file, as on any other line of code. The author edits the entry in the same pull request:

```diff
+title: Require Node.js 20 or newer
+type: breaking
+bump: major
+author: coding-agent
+issue_ref: PROJ-101
```

An entry is plain YAML, so you can also suggest the new line with your code host's suggestion feature.

## Preview the release

On `main`, `logcraft bundle --dry-run` prints the release section the pending entries produce, with the next version, and writes nothing:

```sh
logcraft bundle --dry-run
```

Read it before a release to catch a title or a section that reads wrong next to the others. See [Cut a release](../cut-a-release/).
