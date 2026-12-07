# ADR-016: An entry file that cannot be read fails the command, and `.yaml` is an entry extension

**Date**: 2026-12-07
**Status**: Accepted
**Deciders**: Project maintainer
**Amends**: [ADR-001](./ADR-001-file-per-entry-changelog-fragments.md), [ADR-014](./ADR-014-logcraft-check.md), [ADR-010](./ADR-010-every-pending-entry-renders.md)

## Context

`bundle`, `version`, `status` and `list` loaded entries with `load_entries`. It printed `Warning: skipping …` for an unparseable entry and carried on. `bundle` then released without that entry and left the file in `.changelogs/`. The entry stayed pending, and was skipped again at every release. [ADR-014](./ADR-014-logcraft-check.md) made `check` strict and left this open (#109). [ADR-001](./ADR-001-file-per-entry-changelog-fragments.md) chose the warning on purpose: "A malformed entry file is skipped with a warning, never fatal. One bad file must not block a release."

A dropped entry changes the release. A `breaking` entry that fails to parse hides a major bump. `version` and `status` reported a bump computed without it.

The same loader skipped `.yaml` files silently, and `check` reported them as `wrong_extension`. No ADR argued for `.yml` only. The extension came from the names `gen` writes. ADR-014 turned that habit into a problem instead of questioning it. A contributor who writes `fix-login.yaml` by hand gets an entry that is never released.

## Options Considered

### Option 1: Fail `bundle` only

- Pros: smallest change. `bundle` is the command that loses the entry.
- Cons: `version` and `status` still report a bump computed without the bad entry. A dropped `breaking` entry hides a major bump. `status` and `version` are what CI and agents read before they release.

### Option 2: Fail `bundle`, `version` and `status`; keep `list` as a warning

- Pros: `list` stays usable while an entry is broken.
- Cons: two loading paths, one that fails and one that warns. `list` would show a partial set of entries, with the bad file named only on stderr, while `status` and `bundle` refuse the same input.

### Option 3: All four commands fail

- Pros: one loading path. No command shows or computes anything from a partial set of entries.
- Cons: a broken entry blocks `list` until the file is fixed or deleted.

### `.yaml` files: flag or accept

- Flag them and fail closed: keeps the rule that `.yml` is the only extension, and blocks every release that has one.
- Accept them as entries: matches what a contributor expects from a YAML file. The only `.yaml` file that is not an entry is `config.yaml`.

## Decision

**Chosen**: Option 3, and `.yaml` is an entry extension, the same as `.yml`.

### Unreadable entry files fail the command

[ADR-001](./ADR-001-file-per-entry-changelog-fragments.md) held that one bad file must not block a release. That no longer holds. A skipped entry is left out of the release and stays pending forever, and a dropped `breaking` entry hides the major bump. A release that blocks on a bad file is the lesser harm.

`bundle`, `version`, `status` and `list` exit 1 when any entry file cannot be read. The commands fail when an entry file cannot be read (an unparseable `.yml` or `.yaml` file), or when `.changelogs/config.yaml` exists.

- Stdout is empty, in both formats.
- Nothing is written: no changelog file, no version file, no deleted entry, no git commit.
- Stderr names every bad file with the reason text `check` uses, then says to fix or delete the file and run the command again, and that `logcraft check` lists every problem.

The error is `ChangelogError::UnreadableEntries`. The commands report it before any other work on entries or version files. `load_entries` no longer warns and skips: it returns the entries or this error.

### `.yaml` is an entry extension

- Entry files may end in `.yml` or `.yaml`. `gen` still writes `.yml`.
- In `check --base`, an added `.yaml` file satisfies the entry requirement.
- `entry::is_entry_file_name` is the one definition of an entry file: not hidden, not `config.yml` or `config.yaml`, and ending in `.yml` or `.yaml`. `scan_entries` and the entry requirement both use it.
- A `.changelogs/config.yaml` is a problem. logcraft reads only `config.yml`, so the whole config is being ignored. It fails closed like an unparseable entry.

### The JSON contract

The `check` problem code `wrong_extension` is removed. `misnamed_config` replaces it and applies to `config.yaml` only. The codes are now `unparseable`, `misnamed_config`, `empty_title`, `missing_author`, `unknown_type`, `bump_below_default`. Nothing has been released, and the README says the contract may be corrected before the first release. After the first release, this change would be `breaking`.

## Consequences

### Positive

- A broken entry can no longer be left out of a release. It stops the release until someone fixes or deletes it.
- `version` and `status` never report a bump that is computed from a partial set.
- A hand-written `.yaml` entry is released like any other.
- One loading path, and one definition of an entry file.
- A misnamed `config.yaml` no longer ignores the config without a word.

### Negative / Trade-offs

- A single broken entry blocks `bundle`, `version`, `status` and `list` until it is fixed or deleted. `check` lists every problem, and the error text names the files.
- A repository that holds a malformed `.yaml` file now fails where it was skipped before.
- Two extensions mean two names for the same entry. `gen` writes `.yml`, so a repository stays consistent unless a contributor writes `.yaml` by hand.
- ADR-010's rule that every pending entry renders now also covers a file that cannot be read: the command stops instead of rendering a subset.

## Implementation Notes

- `entry::scan_entries` returns every candidate file as `Scanned::Entry`, `Scanned::Unparseable`, or `Scanned::MisnamedConfig`. `load_entries` is built on it and returns `ChangelogError::UnreadableEntries` with every bad file, so the error lists all of them.
- `status` loads entries before it opens version files, so all four commands report unreadable entry files before a version-file error.
- Checked against the built binary with one `.yaml` entry with no `bump` and one broken `.yml` entry. `list` printed nothing on stdout and exited 1:

  ```
  Error: 2 entry files cannot be read:
    .changelogs/a.yaml: not a valid entry: missing field `bump`
    .changelogs/b.yml: not a valid entry: title: invalid type: sequence, expected a string at line 1 column 8
  Fix or delete them, then run this again. `logcraft check` lists every problem.
  ```

  With a valid `.yaml` entry (`title`, `type` and `bump` set) `list` shows it and exits 0. With `.changelogs/config.yaml` added, the list gains this line, and `check --format json` reports `"code": "misnamed_config"` for it:

  ```
    .changelogs/config.yaml: logcraft reads .changelogs/config.yml, so this file is ignored; rename it to config.yml
  ```

  With one bad file the text reads `Error: 1 entry file cannot be read:` and ends `Fix or delete it, then run this again.`
- Out of scope: renaming `config.yaml` for the user, a `--skip-unreadable` flag, and writing `.yaml` from `gen`.
