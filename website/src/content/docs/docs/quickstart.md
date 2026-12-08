---
title: Quickstart
description: 'Set up logcraft in a practice repository, watch check fail a change without an entry, add one, and bundle your first release.'
type: tutorial
sidebar:
  label: Quickstart
  order: 3
next:
  link: ../guides/add-to-an-existing-project/
  label: Add logcraft to an existing project
---

In this tutorial you set up logcraft in a practice repository, make a change,
watch `logcraft check` fail because the change has no entry, add the entry,
and bundle a release that writes `CHANGELOG.md` and bumps the version in
`package.json`. Everything happens in a new directory that you can delete
afterwards.

## Before you start

You need:

- logcraft on your `PATH`. Run `logcraft --version`; it prints
  `logcraft {version}`. If not, see [Install logcraft](../install/).
- git 2.28 or newer, with a name and email configured. If `git config
  user.name` prints nothing, set them for the practice repository after
  step 1 with `git config user.name "<your-name>"` and
  `git config user.email "<your-email>"`.

You do not need Node.js. The practice project has a `package.json` only so
logcraft has a version to bump.

## 1. Create a practice repository

Create a directory with a git repository, a `package.json` at version
`0.1.0`, and one source file:

```sh
mkdir logcraft-quickstart && cd logcraft-quickstart
git init -b main
printf '{\n  "name": "greeter",\n  "version": "0.1.0"\n}\n' > package.json
mkdir src
echo 'export const greet = () => "Hello";' > src/index.js
git add . && git commit -m "Initial commit"
```

## 2. Set up logcraft

Run `logcraft init` in the repository root:

```console
$ logcraft init
Created .changelogs/
Created .changelogs/config.yml
Next: run `logcraft agents` and paste its output into AGENTS.md so coding agents follow this project's changelog rules.
```

`.changelogs/` is the entry directory: every pending entry lives there, next
to the configuration. The hint about `logcraft agents` is for projects with
coding agents; you can skip it for now.

## 3. Tell logcraft about your project

Open `.changelogs/config.yml`. Keep its first line, the
`# yaml-language-server` comment that lets your editor validate the file, and
replace everything after it with:

```yaml
version_files: [package.json]
entry_required:
  paths: ['src/**']
```

`version_files` tells logcraft where your version lives: it reads `0.1.0`
from `package.json` and will write the next version back. `entry_required`
says that any change under `src/` needs an entry.

Commit the setup:

```sh
git add . && git commit -m "Set up logcraft"
```

## 4. Make a change without an entry

Create a branch and change the code. The branch name starts with `feat/1-`,
so logcraft will link the entry to issue `#1`:

```sh
git switch -c feat/1-greet-by-name
echo 'export const greet = (name) => `Hello, ${name}`;' > src/index.js
git commit -am "Greet users by name"
```

Now run the check that CI would run on this branch:

```console
$ logcraft check --base main
These changes need a changelog entry and none was added:
  src/index.js
Add one with: logcraft gen --title "<what changed for users>" --type <feat|fix|breaking|chore|docs>
Or add a `Changelog: skip` trailer to a commit in the range.
FAILED: 1 problem(s)
Error: check failed: 1 problem(s)
```

The check fails with exit code 1. It lists the file that needs an entry and
prints the command that adds one.

## 5. Add an entry

Describe the change for the people who use the project, and give it a type:

```console
$ logcraft gen --title "Greet users by name" --type feat
Created .changelogs/<timestamp>-1-greet-users-by-name.yml
```

`<timestamp>` is the time you ran the command, such as `20261207140529`. Look
at the file:

```console
$ cat .changelogs/*-greet-users-by-name.yml
# yaml-language-server: $schema=https://raw.githubusercontent.com/mekanics/logcraft/v{version}/schemas/entry.schema.json
title: Greet users by name
type: feat
bump: minor
author: Dana Reyes
issue_ref: '#1'
```

You typed two values. logcraft filled in the other three: `bump: minor`
because `feat` defaults to a minor bump, `author` from `git config
user.name` (your name appears where this page shows `Dana Reyes`), and
`issue_ref` from the branch name.

## 6. Check again

Commit the entry on the same branch, as you would in a pull request, and run
the check:

```sh
git add .changelogs && git commit -m "Add changelog entry"
```

```console
$ logcraft check --base main
Entry requirement satisfied.
OK: 1 entries checked
```

The check passes with exit code 0.

## 7. See what the next release will be

```console
$ logcraft status
Unreleased entries: 1
  feat: 1
Next version: 0.2.0 (minor bump)
```

One `feat` entry means a minor bump: `0.1.0` becomes `0.2.0`.

## 8. Preview the release

Merge the branch, then preview the release with `--dry-run`, which writes
nothing:

```sh
git switch main && git merge --no-ff feat/1-greet-by-name -m "Merge greet-by-name"
```

```console
$ logcraft bundle --dry-run
# Changelog

## [0.2.0] - 2026-12-07

### Features
- Greet users by name (#1) (Dana Reyes)

[dry-run] Would update package.json to 0.2.0

[dry-run] Would delete 1 entry file(s):
  .changelogs/<timestamp>-1-greet-users-by-name.yml

[dry-run] No files were changed.
```

The date is today's date in your time zone.

## 9. Bundle the release

```console
$ logcraft bundle
Updated CHANGELOG.md
Updated package.json
Deleted 1 entry file(s) from .changelogs/
```

Look at the result:

```console
$ cat CHANGELOG.md
# Changelog

## [0.2.0] - 2026-12-07

### Features
- Greet users by name (#1) (Dana Reyes)
$ cat package.json
{
  "name": "greeter",
  "version": "0.2.0"
}
```

`bundle` created `CHANGELOG.md` with a `# Changelog` heading, added the
release section, set the version in `package.json`, and deleted the entry.
It did not commit, tag, or push: those steps are yours. Run `git status` to
see the three changes it left for you to commit.

## What you did

- Each change carries its own entry file, so parallel branches never edit the
  same file.
- `logcraft check` decided from your config that the change needed an entry,
  and failed until it had one.
- `logcraft bundle` computed the version from the entries and wrote the
  changelog and the manifest in one step.

## Next steps

- [Add logcraft to an existing project](../guides/add-to-an-existing-project/): keep your current `CHANGELOG.md` and history.
- [Require entries in CI and git hooks](../guides/enforce-in-ci/): run the same check on every pull request.
- [Use logcraft from a coding agent](../guides/coding-agents/): give your agents the same workflow without prompts.

To remove the practice repository, delete the `logcraft-quickstart`
directory.
