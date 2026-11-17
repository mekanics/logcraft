# ADR-002: Flat `.changelogs/` directory, entries deleted on bundle

**Date**: 2026-08-22 (retroactive — decision made in `96bae20`, refined in `1dac335`)
**Status**: Accepted
**Deciders**: Project maintainer

## Context

The initial layout followed `towncrier`'s shape: configuration at the project
root, pending entries in `changelogs/unreleased/`, and bundled entries moved to
`changelogs/released/<version>/`. Three directories and a config file, all
visible at the root of an adopting repository.

Two problems surfaced while [dogfooding](./ADR-005-dogfood-logcraft.md). First, the archive under
`released/<version>/` was never read again — not by the tool, not by a human.
It duplicated information already in `CHANGELOG.md` and in git history, and it
grew without bound. Second, the layout put a `changelogs/` directory in the
root listing of every adopting project, next to `src/` and `README.md`, for
something that is release plumbing.

## Options Considered

### Option 1: Keep `unreleased/` + `released/<version>/`

- Pros: bundled entries remain inspectable in their original structured form;
  the split makes "pending" versus "shipped" obvious from the tree.
- Cons: the archive is write-only in practice. It duplicates the changelog,
  grows forever, and adds a config knob (`released_dir`) that must be
  documented and tested for something nobody reads.

### Option 2: Flat `.changelogs/` holding both config and entries; delete on bundle

- Pros: one dotted directory instead of a visible tree; config sits next to the
  entries it governs; deletion is honest about the fact that `CHANGELOG.md` and
  git history are the real record. Removes `released_dir` from the config
  surface entirely.
- Cons: entries and config share a namespace, so loading must filter. Deletion
  is irreversible within the working tree — recovery means `git checkout`.

### Option 3: Flat directory, but archive into a single append-only file

- Pros: keeps structured history without unbounded directory growth.
- Cons: reintroduces a shared append-only file — precisely the artifact
  [ADR-001](./ADR-001-file-per-entry-changelog-fragments.md) exists to remove.
  Rebundling would conflict.

## Decision

**Chosen**: Option 2 — a flat `.changelogs/` directory; entries are deleted
when bundled.

The archive earned no reader, and `CHANGELOG.md` plus git history already
answer every question it could. Option 3 is disqualified on principle: it would
put back a shared mutable file. Colocating config with entries costs one filter
in `load_entries` and buys a single, self-contained, unobtrusive directory.

The follow-up in `1dac335` applied the same reasoning to `current_version`,
removing it from this repository's own config in favour of detection from
`Cargo.toml` — see
[ADR-004](./ADR-004-version-source-precedence.md).

## Consequences

### Positive

- One directory (`.changelogs/`), dotted, out of the way in a root listing.
- `released_dir` is gone from `Config`, and with it its documentation and tests.
- Bundling is a single irreversible-but-recoverable step; `--keep` and
  `--dry-run` cover the cases where that is not wanted.
- Config lives beside the entries it governs, so the whole feature is one
  directory to copy, inspect, or delete.

### Negative / Trade-offs

- Entry loading must exclude `config.yml` and dotfiles, an implicit coupling
  between two modules that a directory split would have made explicit.
- A bundle without `--keep` destroys the entry files. Recovery is `git checkout`,
  which assumes they were committed.
- No structured record of which entries composed a past release beyond the
  rendered markdown.

## Implementation Notes

- The entry directory is `CHANGELOGS_DIR` (`.changelogs`). It is not
  configurable.
- `load_entries` must skip filenames starting with `.` and the literal
  `config.yml`, and accept only `.yml`. Any new sidecar file in `.changelogs/`
  needs to be added to that filter.
- Deletion happens only after the changelog file has been written successfully.
