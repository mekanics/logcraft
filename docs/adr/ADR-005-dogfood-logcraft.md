# ADR-005: logcraft dogfoods itself

**Date**: 2026-08-22 (retroactive — already practiced in `CONTRIBUTING.md` and this repository's `.changelogs/`)
**Status**: Proposed
**Deciders**: Project maintainer

## Context

logcraft exists to make changelog contribution conflict-free. The first repository that has to live with that workflow is this one. If maintainers keep editing `CHANGELOG.md` by hand while asking every adopting project to run `logcraft gen`, two things happen: the claimed workflow is never exercised under real contribution, and format or config changes can ship without anyone noticing they broke a live project.

This repository already has a `.changelogs/` directory, a `config.yml`, pending entries, and contributor instructions that forbid editing `CHANGELOG.md` directly. The question is whether that is a convenience or a binding constraint on how the product itself is developed.

## Options Considered

### Option 1: Edit `CHANGELOG.md` by hand in this repository

- Pros: no bootstrap problem — a changelog line does not require a working `logcraft` binary. Fine for a one-maintainer tree.
- Cons: this repo never runs the contributor path it documents. Layout, config, and UX bugs surface first in other people's projects. The PRD's "entry creation is cheaper than editing CHANGELOG.md" claim is untested here.

### Option 2: Use a different changelog tool here (`towncrier`, `changesets`, `git-cliff`)

- Pros: a mature tool, no chicken-and-egg while logcraft itself is unfinished.
- Cons: this repo would not be a logcraft project. Format constraints, config defaults, and release UX would be inferred rather than felt. Adopters would notice that the authors did not use their own tool.

### Option 3: This repository is a logcraft project

- Pros: every format, config, and CLI change is validated against a real `.changelogs/` before it ships. Layout (ADR-002) and version-source (ADR-004) decisions already came from this path. `CONTRIBUTING.md` and the on-disk config are a worked example, not a second story. Breaking the entry or config format is immediately visible here.
- Cons: writing an entry requires a binary (`cargo install --path .` or `cargo run -- gen`). A broken `gen` or `bundle` can stall this repo's own release. The on-disk format cannot change in a way that this repository's existing entries and config fail to load.

## Decision

**Chosen**: Option 3 — logcraft uses logcraft to write its own changelog.

A changelog tool that is not used by its authors will not stay honest about contribution cost. Option 1 would make this repo a special case of the exact problem the product exists to remove. Option 2 would exercise a different tool's constraints. Dogfooding is how ADR-002 and ADR-004 were discovered; keeping it binding is how similar mistakes stay visible.

The bootstrap cost is accepted: contributors install from the working tree. That is cheaper than maintaining a parallel changelog practice, and it is the same install an adopter would do from source.

## Consequences

### Positive

- Format and config changes have an in-tree customer. If `load_entries` or `load_config` cannot read this repository, the change is not done.
- Contributor docs (`CONTRIBUTING.md`) describe the same commands an adopting project runs.
- `.changelogs/config.yml` in this repo is both the project's config and a canonical example of a real setup (`version_files: [Cargo.toml]`).
- UX friction — extra prompts, a confusing heading, a layout that clutters the root — is felt here first, which is how ADR-002 and ADR-004 landed.

### Negative / Trade-offs

- A contributor cannot record a changelog line without a working binary. `cargo install --path .` (or `cargo run --`) is a prerequisite, documented in `CONTRIBUTING.md`.
- The on-disk entry and config formats are frozen in practice until a migration that this repo can survive. Breaking changes need a loader that still reads the files already in `.changelogs/`.
- Direct edits to `CHANGELOG.md` are out of bounds for recording a change; they remain valid only as the output of `logcraft bundle`.

## Implementation Notes

- Changelog contribution in this repository is `logcraft gen`, never a hand-edit of `CHANGELOG.md`. Release is `logcraft bundle`. Preview is `logcraft status` / `logcraft version`.
- `CONTRIBUTING.md` is the contributor-facing statement of this decision. Do not reintroduce "edit CHANGELOG.md" instructions there.
- Any change to the entry schema, filename scheme, or `config.yml` shape must keep this repository's `.changelogs/` loading and bundling. That is the compatibility test; fixtures that do not look like this repo are not a substitute.
- This ADR does not change product scope. logcraft still does not perform releases (no tagging, no publishing, no push). Writing the next version into listed version files, including this repo's `Cargo.toml`, was added later by [ADR-008](./ADR-008-bidirectional-version-files.md); dogfooding covers that too.
