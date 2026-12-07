---
title: What is logcraft?
description: 'logcraft keeps one YAML entry per change in .changelogs/ and, at release, turns the pending entries into a CHANGELOG.md section and the next semver version.'
type: explanation
sidebar:
  label: What is logcraft?
  order: 1
next:
  link: install/
  label: Install logcraft
---

logcraft is a command-line tool that keeps one small YAML entry per change in `.changelogs/` and turns the pending entries into a `CHANGELOG.md` section and the next semver version at release time.

Because every change adds its own file, two branches never edit the same lines, so entries never conflict. logcraft is a single binary with no network access at run time and no LLM in it. Its configuration is optional in full: with no `.changelogs/config.yml`, every command uses the defaults.

An entry has five fields. `logcraft gen` writes it, and you can also write it by hand:

```yaml
# yaml-language-server: $schema=https://raw.githubusercontent.com/mekanics/logcraft/v{version}/schemas/entry.schema.json
title: Add dark mode to the dashboard
type: feat
bump: minor
author: Dana Reyes
issue_ref: '#123'
```

## What logcraft does

logcraft does three things, one command each:

1. **Write an entry.** `logcraft gen --title "<what-changed-for-users>" --type feat` writes one YAML file to `.changelogs/`. It fills in the bump level from the type, the issue reference from the branch name, and the author from git.
2. **Check it.** `logcraft check` validates every pending entry. With `--base origin/main`, it also fails a change to a path listed in `entry_required.paths` that adds no entry. Run it in CI, in a git hook, or from a coding agent.
3. **Bundle it.** `logcraft bundle` takes the highest bump level among the pending entries, prepends one release section to `CHANGELOG.md`, writes the next version into your version files, and deletes the bundled entries.

The other commands read state without writing: `list`, `status`, and `version`. `logcraft init` creates `.changelogs/`, and `logcraft agents` prints the project's changelog rules for `AGENTS.md`. The [CLI reference](reference/cli/) lists all eight.

## Who it is for

logcraft is written for four readers. Each has a page to start from:

- **A solo crate maintainer** who wants releases without hand-editing `CHANGELOG.md`: start with the [Quickstart](quickstart/).
- **A workspace maintainer** with several packages in one repository: read [Monorepos and workspaces](concepts/monorepos/) first, because one `.changelogs/` directory produces one version.
- **A coding agent working in a worktree** that must record its change without a terminal: read [Use logcraft from a coding agent](guides/coding-agents/).
- **A reviewer of agent pull requests** who wants CI to decide whether an entry is present: read [Review entries in pull requests](guides/review-pull-requests/).

## What logcraft does not do

logcraft leaves these jobs to other tools or to you, on purpose:

- **It does not parse commit messages.** An entry is written for the people who use the project, not derived from commits. See [Why entries and not commit messages](concepts/entries-not-commits/).
- **It does not write entries.** No LLM, no diff summary, no network access. The author of the change writes the title, and a reviewer approves it.
- **It does not tag, publish, or push.** `bundle` writes files in your working tree. You commit, tag, and publish with your own tools.
- **It does not version several packages independently.** One `.changelogs/` directory resolves to one version. [#68](https://github.com/mekanics/logcraft/issues/68) tracks whether that changes.
- **It does not rewrite older releases.** `bundle` prepends a new section after the file heading and leaves every older section as it is.
- **It does not archive bundled entries.** `bundle` deletes them. `CHANGELOG.md` and your git history are the record.

## Where to start

- [Quickstart](quickstart/): set up logcraft in a practice repository, watch `check` fail a change without an entry, and bundle a first release.
- [Use logcraft from a coding agent](guides/coding-agents/): the non-interactive commands an agent runs, and how to read their results.
- [Add logcraft to an existing project](guides/add-to-an-existing-project/): keep your current `CHANGELOG.md` and version, and add the check to CI.
