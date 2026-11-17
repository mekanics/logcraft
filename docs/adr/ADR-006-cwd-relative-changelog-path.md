# ADR-006: The repo's changelog file is a CWD-relative config path

**Date**: 2026-08-22
**Status**: Accepted
**Deciders**: Project maintainer

## Context

`logcraft bundle` prepends the rendered release section to a hardcoded
`CHANGELOG.md` at the process CWD. The [entry directory](../glossary.md) is
already a project convention (`unreleased_dir`). A one-changelog-file repo
whose canonical file is nested or renamed cannot adopt logcraft without
moving that file.

CEO review (`changelog-path` / Hold Scope) locked the product: one optional
path naming **the repo's one changelog file**, not a workspace of packages,
not a CLI override, not a GitHub-discoverable stub. This ADR records how
that path is interpreted so a later review does not re-open the rejected
shapes.

## Options Considered

### Option 1: CWD-relative `changelog_path`, default `CHANGELOG.md`

- Pros: mirrors `unreleased_dir` and `version_files`; omitting the key is
  today's behaviour; a blocked adopter sets one YAML field.
- Cons: running from a subdirectory writes a different file than running
  from the repo root; no git-root discovery.

### Option 2: CLI flag `logcraft bundle --changelog PATH`

- Pros: CI can override without editing config.
- Cons: the path is a project convention, not a per-run choice; every
  invocation must remember the flag; does not unblock adoption.

### Option 3: Split `changelog_dir` + `filename` (towncrier-style)

- Pros: two knobs match some existing tools.
- Cons: two fields for one file; the desperate case is one relative path.

### Option 4: Allow absolute paths and `..`

- Pros: same as `unreleased_dir` today (no validation).
- Cons: `bundle` _writes_ the project's canonical file; `/tmp/x` or
  `../../secret` is a footgun, not a convention. The PRD constraint is that
  all paths resolve relative to CWD.

### Option 5: `packages:` list / git-root workspace versioning

- Pros: matches the workspace-maintainer 10-star persona.
- Cons: a different product; the repo that anchored that persona already
  uses changesets; PRD non-goal held closed this sprint.

## Decision

**Chosen**: Option 1 — CWD-relative `changelog_path`, default `CHANGELOG.md`.

`Config::changelog_path()` is the **interface**: an unset key (or YAML
`null`) means `CHANGELOG.md`. If set, trim, then reject empty, absolute, or
any `..` component with `ChangelogError::InvalidChangelogPath`.
Markdown `bundle` prepends at that path (creating parent directories if
missing) and prints the path it wrote. `--format json` still writes nothing.
No CLI flag. No `init` prompt. `init` does not emit the key. This
repository's config stays unset.

`unreleased_dir` does **not** gain the same confinement this sprint.

Document the field as **the repo's changelog**. A later N-package rewrite is
an accepted cost, not a secret shape of this field.

## Consequences

### Positive

- A one-file repo can keep `docs/history.md` (or any CWD-relative path) and
  still `bundle`.
- Existing configs keep loading; default preserves Keep-a-Changelog layout.
- Escape attempts fail with a clear error instead of a silent write.

### Negative / Trade-offs

- `foo/../CHANGELOG.md` is rejected even when it would normalise inside CWD.
- Absolute paths and `..` remain legal for `unreleased_dir` until someone
  asks.
- Workspace versioning is not designed for; `changelog_path` is a singleton.

## Implementation Notes

- Validation lives on `Config`, not in `prepend_to_changelog`, so dry-run
  and JSON `bundle` fail fast on a bad path before any write.
- Parent-directory creation lives in `prepend_to_changelog` — that is the
  write **seam**.
- See the `changelog-path` eng review for the test matrix.
