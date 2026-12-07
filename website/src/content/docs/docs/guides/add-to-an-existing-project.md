---
title: Add logcraft to an existing project
description: 'Run logcraft init, set version_files and entry_required.paths, delete the ## [Unreleased] heading from CHANGELOG.md, and run logcraft check in CI.'
type: how-to
sidebar:
  label: Add logcraft to an existing project
  order: 2
next:
  link: ../enforce-in-ci/
  label: Require entries in CI and git hooks
---

Run `logcraft init`, list your version file and the paths that need an entry in `.changelogs/config.yml`, remove the `## [Unreleased]` heading from your `CHANGELOG.md`, and add `logcraft check` to CI.

Your existing changelog file and its history stay as they are. logcraft only ever prepends a new release section.

## Before you start

Run every logcraft command from the repository root. logcraft resolves every path from the current directory: `.changelogs/`, the changelog file, the version files, and the globs in `entry_required.paths`. A command run from a subdirectory looks for `.changelogs/` in that subdirectory.

## Create the entry directory

Run `logcraft init` in the repository root:

```console
$ logcraft init
Created .changelogs/
Created .changelogs/config.yml
Next: run `logcraft agents` and paste its output into AGENTS.md so coding agents follow this project's changelog rules.
```

`logcraft init` never overwrites an existing config. Run it a second time and it leaves `config.yml` alone:

```console
$ logcraft init
Warning: .changelogs/config.yml already exists, skipping.
Next: run `logcraft agents` and paste its output into AGENTS.md so coding agents follow this project's changelog rules.
```

The config it writes holds the defaults, after a first line that links the file to its JSON Schema:

```yaml
# yaml-language-server: $schema=https://raw.githubusercontent.com/mekanics/logcraft/v{version}/schemas/config.schema.json
default_author: null
current_version: null
version_files: []
type_definitions: {}
```

## Point logcraft at your version

List the manifest that holds your version under `version_files` in `.changelogs/config.yml`. logcraft reads the current version from the first file and `bundle` writes the next version into every listed file:

```yaml
version_files: [package.json]
```

logcraft reads `package.json`, `Cargo.toml`, `Cargo.lock`, `pyproject.toml`, and MSBuild files (`*.csproj`, `*.fsproj`, `*.vbproj`, `Directory.Build.props`). Every listed path must exist; a missing or unsupported file is an error. See [Write the version into your manifests](../version-files/).

If your project has no supported manifest, set `current_version` instead. logcraft then computes the next version from it and writes no manifest:

```yaml
current_version: '1.1.0'
```

`bundle` does not change `current_version`. After each release, set it to the version you released, or the next `bundle` computes from the old value.

## Point logcraft at your changelog file

logcraft writes `CHANGELOG.md` in the repository root by default. If your changelog file lives elsewhere, set `changelog_path` to its path, relative to the repository root:

```yaml
changelog_path: docs/CHANGES.md
```

The path must be relative: an empty value, an absolute path, or a path with `..` is an error. `bundle` creates missing parent directories.

## Prepare your existing `CHANGELOG.md`

An existing changelog file in the Keep a Changelog style needs one change before the first `bundle`: its `## [Unreleased]` section has to go.

### Move unreleased lines into entries

For each line under `## [Unreleased]`, create one entry, so the next release still contains it:

```sh
logcraft gen --title "<what-changed-for-users>" --type <feat|fix|breaking|chore|docs>
```

### Delete the `## [Unreleased]` heading

Delete the `## [Unreleased]` heading and its now-empty section. logcraft prepends each release directly after the file heading and any text before the first `##` heading. A leftover `## [Unreleased]` stays where it is, so it ends up below the first release logcraft writes:

```markdown
# Changelog

All notable changes to this project will be documented in this file.

## [1.2.0] - 2026-12-07

### Features
- Add CSV export (Dana)

## [Unreleased]

## [1.1.0] - 2026-10-01
```

### What logcraft keeps

- **The file heading.** A changelog file that opens with a level-1 heading keeps it, including a custom one such as `# Release history of acme`. A file without one gets `# Changelog` added at the top.
- **The preamble.** Any text between the file heading and the first `##` heading stays above the new release.
- **Older releases.** logcraft never rewrites a released section. Their section headings, such as `### Added`, stay as they are. New releases use logcraft's headings (`### Features`, `### Fixes`, and so on) unless you set `type_definitions.<type>.heading`; see [Customize entry types and headings](../custom-types/).

## Require entries for code changes

List the paths whose changes need an entry under `entry_required.paths`:

```yaml
version_files: [package.json]
entry_required:
  paths: ['src/**', 'package.json']
```

`logcraft check --base origin/main` then fails a branch that changes a matching path and adds no entry. Run it on every pull request; [Require entries in CI and git hooks](../enforce-in-ci/) has the GitHub Actions job and a git hook.

## Tell your agents

If coding agents work in the repository, append the project's changelog rules to `AGENTS.md`:

```sh
logcraft agents >> AGENTS.md
```

`logcraft agents` builds the rules from `.changelogs/config.yml` and prints them; it never edits a file. Re-run it after you change the config, and replace the old section. See [`logcraft agents`](../../reference/cli/agents/).

## Check the setup

Run `logcraft status` to confirm logcraft reads your version, and `logcraft bundle --dry-run` once you have an entry to preview the first release. Neither writes anything:

```sh
logcraft status
logcraft bundle --dry-run
```

`logcraft status` prints the pending entries by type and the next version. An error that names a version file, such as `Error: Invalid version file: package.json: file not found`, means the path in `version_files` is wrong.
