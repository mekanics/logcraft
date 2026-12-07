---
title: Monorepos and workspaces
description: 'One .changelogs/ directory produces one version and one changelog file; independent per-package versioning is not supported, and #68 tracks it.'
type: explanation
sidebar:
  label: Monorepos and workspaces
  order: 4
next:
  link: ../../guides/version-files/
  label: Write the version into your manifests
---

One `.changelogs/` directory produces one version and one changelog file; logcraft does not yet version several packages independently from one command, and [#68](https://github.com/mekanics/logcraft/issues/68) tracks whether it will.

This page says what works in a monorepo today, and what does not.

## What works today

### One changelog in a subdirectory

A repository with one released package whose changelog lives below the root can point logcraft at it. Set `changelog_path` in `.changelogs/config.yml`, relative to the repository root:

```yaml
changelog_path: apps/web/CHANGELOG.md
version_files: [apps/web/package.json]
```

logcraft then runs from the root, and contributors never type the path. See [Configuration](../../reference/config/#changelog_path).

### One version for a Cargo workspace

A Cargo workspace whose crates share one version can release it from the root: list the root `Cargo.toml`. logcraft reads and writes `package.version`, or `workspace.package.version` when that is the only version in the root manifest. Members that set `version.workspace = true` take the new version from the root; logcraft does not write them. A member `Cargo.toml` whose version is inherited is rejected if you list it in `version_files`.

logcraft 0.2.0 does not write `Cargo.lock`. Refresh it with Cargo after `bundle`, for example with `cargo update -p <crate> --offline`, or a build with `--locked` fails.

:::note[Next release]
The next release lists `Cargo.lock` in `version_files` ([#70](https://github.com/mekanics/logcraft/issues/70)), and `bundle` then updates the lock entries of the root crate and every member that inherits the workspace version. A root `Cargo.toml` with both a literal `package.version` and a `workspace.package.version` must keep them equal, and `bundle` writes both. See [Write the version into your manifests](../../guides/version-files/#rust).
:::

### One logcraft project per package

Every path logcraft reads resolves from the current directory, so each package directory can hold its own `.changelogs/`, `config.yml`, changelog file, and version file. You then run logcraft from each package directory:

```sh
cd packages/api && logcraft bundle
cd ../web && logcraft bundle
```

This works, and each package gets its own version and changelog. It is one command per package at release time, and `logcraft check --base` has to run in each package directory too, because `entry_required.paths` and the entry it looks for are relative to where it runs.

## What does not work

- **One command that versions each package independently.** There is no root `bundle` that releases `packages/api` at `2.1.0` and `packages/web` at `0.4.3` in one run.
- **One entry that names several packages.** An entry belongs to the `.changelogs/` directory it is in. A change that affects two packages needs an entry in each.

If your monorepo needs either today, [Why logcraft](../../../why/) compares tools that version packages independently, such as changesets and changie.

## Follow the decision

Independent per-package versioning is a non-goal in logcraft's product requirements, under review. [#68](https://github.com/mekanics/logcraft/issues/68) decides between documenting per-package configs, documenting lockstep versioning, or new work. There is no date. Comment on the issue with your repository's layout if you need this.
