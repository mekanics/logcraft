# ADR-001: File-per-entry changelog fragments

**Date**: 2026-08-22 (retroactive — decision made in `f6720e0`, the initial implementation)
**Status**: Accepted
**Deciders**: Project maintainer
**Amended by**: [ADR-016](./ADR-016-entry-files-fail-closed-and-yaml-is-an-entry-extension.md) — a malformed entry file now fails the
command instead of being skipped

## Context

A shared `CHANGELOG.md` conflicts by construction. Every pull request appends a
line to the same region of the same file, so any two concurrent PRs produce a
textual conflict that a human resolves by hand — and resolves again after each
rebase. The conflict carries no information: both lines are wanted, in either
order. The cost is pure friction, and it scales with the number of contributors.

The related problem is version selection. Deciding "is this release 1.3.0 or
2.0.0" at release time means re-reading the diff of everything merged since the
last tag, long after the authors who knew the answer moved on.

Constraint: whatever replaces direct editing must be cheaper for a contributor
than editing the file was, or it will be skipped.

## Options Considered

### Option 1: Keep editing `CHANGELOG.md`, reduce conflicts with a merge driver

- Pros: no new tool, no new format; the changelog stays readable in the repo at
  all times.
- Cons: a custom git merge driver must be installed by every contributor and by
  CI, and it silently does nothing for anyone who skipped setup. Does not
  address version selection at all.

### Option 2: Derive the changelog from commit messages (conventional commits)

- Pros: zero extra files; the changelog is a pure function of history. Well
  trodden — `git-cliff`, `semantic-release`, `standard-version`.
- Cons: conflates two audiences. Commit messages are written for reviewers and
  bisecting; changelog lines are written for users. Squash-merge policies and
  rebase rewrites make history an unstable source. Fixing a bad changelog line
  after merge means rewriting history.

### Option 3: One YAML fragment file per change, assembled at release

- Pros: two changes can never touch the same file, so conflicts are structurally
  impossible rather than merely rarer. The entry is written deliberately, for
  users. Each entry declares its own semver bump, so the release bump is a
  `max()` over entries instead of a judgement call. The entry is reviewable in
  the same PR as the change. Proven by `towncrier` and `changesets`.
- Cons: a second artifact to write and review; contributors must install the
  tool; a forgotten entry is invisible until release.

## Decision

**Chosen**: Option 3 — one YAML fragment file per change.

Structural conflict-freedom is the point of the product, and only Option 3
delivers it without depending on per-machine setup. Deriving from commits
(Option 2) would make the changelog a byproduct of a message written for a
different audience, and unstable under the squash and rebase workflows the tool
must live with. Per-entry bump declarations fall out of the same choice: the
person who wrote the change is the person who knows whether it breaks anything,
and they record it while they still know.

## Consequences

### Positive

- Concurrent PRs never conflict on changelog content; the filename carries a
  timestamp, the issue reference, and a title slug, so collisions require the
  same second, the same issue, and the same title.
- The next version is computable at any moment (`logcraft version`), not just
  at release, which makes it usable in CI.
- Entries are reviewable alongside the change that motivated them.
- The changelog section is generated in one deterministic pass, so its format
  is uniform across releases.

### Negative / Trade-offs

- Contributors must install logcraft and remember to run `gen`. Nothing in the
  tool enforces that an entry exists — a CI check is the repository's job.
- The pending changelog is not readable as prose; `logcraft list` and
  `logcraft status` exist to compensate.
- The repository carries a directory of small files between releases.

## Implementation Notes

- An entry is exactly five fields: `title`, `type`, `bump`, `author`,
  `issue_ref`. Adding a sixth needs a strong argument — the format's cheapness
  is the reason it gets used.
- Filenames are `<YYYYMMDDHHMMSS>-<issue>-<slug>.yml`, slug capped at 40
  characters. The timestamp prefix also gives entries a stable chronological
  sort within a section.
- `resolve_bump` is `max()` over entries, relying on `BumpLevel`'s derived
  `Ord` (`Patch < Minor < Major`). Do not reorder those variants.
- A malformed entry file is skipped with a warning, never fatal. One bad file
  must not block a release.
