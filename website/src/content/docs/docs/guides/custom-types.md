---
title: Customize entry types and headings
description: 'Add a type_definitions block in .changelogs/config.yml to rename a heading, change a default bump, reorder sections, or add a type such as security.'
type: how-to
sidebar:
  label: Customize entry types and headings
  order: 9
next:
  link: ../../reference/config/
  label: Configuration
---

Add a block under `type_definitions` in `.changelogs/config.yml` to rename a section heading, change a type's default bump, reorder sections, or add a type such as `security`.

Each block is keyed by the type name and takes three optional keys: `heading`, `bump`, and `order`. Set only what should differ from the defaults.

## Rename a section heading

Set `heading` to change the section title a type renders under. The built-in heading for `fix` is "Fixes"; to call it "Bug Fixes":

```yaml
type_definitions:
  fix:
    heading: Bug Fixes
```

The next release then has a `### Bug Fixes` section for `fix` entries. Released sections in `CHANGELOG.md` keep the heading they were written with.

## Add a custom type

Any type name other than the five built-in types (`feat`, `fix`, `breaking`, `chore`, `docs`) is a custom type. Give it a type definition:

```yaml
type_definitions:
  security:
    heading: Security
    bump: patch
    order: 0
```

An entry of type `security` then renders under `### Security`, before every other section, and defaults to a patch bump. With this config, which also renames the `fix` heading:

```yaml
current_version: '1.4.0'
type_definitions:
  security:
    heading: Security
    bump: patch
    order: 0
  fix:
    heading: Bug Fixes
```

a project with a `security`, a `fix`, and a `perf` entry previews this release:

```console
$ logcraft bundle --dry-run
# Changelog

## [1.4.1] - 2026-12-07

### Security
- Rotate session keys (Dana Reyes)

### Bug Fixes
- Fix the login redirect loop after a session expires (Dana Reyes)

### perf
- Speed up export


[dry-run] Would delete 3 entry file(s):
  .changelogs/20261207143305-fix-the-login-redirect-loop-after-a-sess.yml
  .changelogs/20261207143305-rotate-session-keys.yml
  .changelogs/perf.yml

[dry-run] No files were changed.
```

The `perf` entry in this example has no type definition. It still renders, under its raw type name and after every configured section, but `logcraft check` fails it:

```text
.changelogs/perf.yml: unknown type `perf`; define it under `type_definitions` or use one of: feat, fix, breaking, chore, docs, security
```

An empty block is enough to make a custom type known to `check`:

```yaml
type_definitions:
  security: {}
```

With an empty block, the heading is the type name (`### security`) and the section sorts last.

### Custom types without a default bump

A custom type with no `bump` has no default. `logcraft gen` without a terminal then needs `--bump`, and names it:

```console
$ logcraft gen --title "Rotate keys again" --type security
Error: missing --bump (stdin is not a terminal, so logcraft cannot prompt). Re-run with --bump patch|minor|major.
```

`logcraft check` accepts any bump for such a type.

### Type names are matched exactly in entry files

In an entry file, the type must match the type definition's key exactly: `type: Feat` is an unknown type, not `feat`. `logcraft gen --type` lowercases what you pass, so `--type Feat` writes `type: feat`.

## Change the order of sections

Set `order` to move a section. Lower numbers come first. The built-in types use 0 (`breaking`), 1 (`feat`), 2 (`fix`), 3 (`chore`), and 4 (`docs`); a custom type without `order` uses 99 and sorts last:

```yaml
type_definitions:
  feat:
    order: 0
  breaking:
    order: 1
```

## Change a default bump

Set `bump` to change the bump level a type defaults to. Before 1.0, some projects release breaking changes as minor versions:

```yaml
type_definitions:
  breaking:
    bump: minor
```

`logcraft gen --type breaking` then writes `bump: minor`, and `logcraft check` accepts `minor` or `major` for a `breaking` entry.

## Set the order of the `gen` prompt

At a terminal, `logcraft gen` offers the types in a picker. With `type_definitions` set, it offers exactly the keys of `type_definitions`, in the order they are written, so list every type you want offered. Without it, it offers the five built-in types. The built-in types stay valid with `--type` either way.

## Every pending entry renders

There is no setting that hides a type from the changelog. Every pending entry renders under its section. Entries you do not want in the changelog should not be created: see [Skip the entry requirement for a change](../skip-a-change/).
