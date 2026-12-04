# ADR-015: JSON Schemas are the documented contract for entry files and `config.yml`

**Date**: 2026-12-04
**Status**: Accepted
**Deciders**: Project maintainer

## Context

The shape of an entry file and of `config.yml` was documented in prose and enforced only at runtime. An editor cannot validate a hand-written entry from prose, and a coding agent that writes one has nothing machine-readable to check against ([ADR-013](./ADR-013-agents-are-first-class-users.md)). At runtime unknown keys are silently ignored, so a typo such as `entry_requried:` disables a rule without a message (#110).

Two questions follow. What do the schemas say about keys the runtime ignores? And how does a file find its schema, when logcraft must not touch the network?

## Options Considered

### Modeline URL

#### Option 1: The tag of the writing binary

`# yaml-language-server: $schema=https://raw.githubusercontent.com/mekanics/logcraft/v<version>/schemas/<entry|config>.schema.json`, where `<version>` is `CARGO_PKG_VERSION` of the binary that wrote the file.

- Pros: the schema is the one that binary wrote against. The URL is stable once the tag exists.
- Cons: it does not resolve until that tag is published (see Consequences).

#### Option 2: The `main` branch URL

- Pros: always resolves.
- Cons: not tied to the writing version. A later schema change reaches files written by an older binary.

#### Option 3: No modeline

- Pros: nothing to break.
- Cons: the user must wire the schema in by hand in every editor.

### Strictness

#### Option 1: Strict, with deprecated legacy keys

`additionalProperties: false` everywhere. The removed keys `unreleased_dir` and `type_definitions.*.omit` stay in the schema, marked `deprecated`, so old configs remain valid.

- Pros: an editor flags a typo as it is typed. The schema documents the real contract.
- Cons: the schema is stricter than the runtime, so a file can be flagged and still load.

#### Option 2: Mirror the runtime and accept unknown keys

- Pros: schema and runtime agree.
- Cons: hides the typos the schema exists to catch.

## Decision

**Chosen**: Option 1 for the modeline URL and Option 1 for strictness.

### What ships

- `schemas/entry.schema.json` and `schemas/config.schema.json`, generated from `Entry` and `Config` by `schemars` and checked in. Run `make schemas` to regenerate them.
- `logcraft gen` and `logcraft init` write a first line `# yaml-language-server: $schema=<url>` to the entry and to `config.yml`. The URL is the writing binary's tag, `v{CARGO_PKG_VERSION}`.
- A file without the line loads exactly as before. Runtime parsing is unchanged, and unknown keys are still ignored (#110).
- logcraft never fetches the schema. It has no network access (ADR-013).

### Decisions recorded

1. **Modeline URL.** It uses `v{CARGO_PKG_VERSION}`. Rejected: the `main` branch URL, and no modeline.
2. **Strictness.** The schemas are strict with deprecated legacy keys. Runtime is unchanged. Rejected: mirroring the runtime's acceptance of unknown keys.
3. **Dev-dependencies.** `schemars` and `jsonschema` are dev-dependencies. The shipped binary gains nothing.
4. **No version in the schemas.** They carry no version string and no versioned `$id`. `bundle` bumps `Cargo.toml`, so a version in the schemas would fail the drift test on every release.
5. **Accepted risk.** Release tags must be `v{Cargo.toml version}` and must contain `schemas/`. The release pipeline (#47) has to keep that.

### Schema-valid is not check-valid

A schema cannot see `type_definitions`, so some rules stay in `logcraft check` ([ADR-014](./ADR-014-logcraft-check.md)): an unknown custom type, and a `bump` below the type's default. An entry can pass the schema and still fail `check`.

## Consequences

### Positive

- An editor with the YAML language server validates and completes entries and `config.yml` with no setup.
- An agent can validate a hand-written entry against a file in the repository.
- A change to `Entry` or `Config` that is not reflected in `schemas/` fails a test.
- The shipped binary is unchanged in size and dependencies.

### Negative / Trade-offs

- A modeline URL resolves once the tag for the writing binary's version exists. A released binary always points at an existing tag. A file written by an unreleased build points at a tag that may never exist, for example a source build at 0.1.0 while the next release is 0.2.0: editors then show "unable to load schema". The files still load in logcraft. Pending entries are deleted at `bundle`, but a `config.yml` written by such a build keeps the URL, so update the version in its first line by hand.
- If a release tag does not follow `v{Cargo.toml version}` or omits `schemas/`, every file written by that binary points at a missing schema (decision 5).
- The schemas reject keys the runtime accepts. A file can be flagged in the editor and still work.
- The modeline URL pattern and the file names are one-way doors: they are written into adopting repositories.

## Implementation Notes

- `src/schema.rs` holds the two URL constants and `header_line`. The generation and drift tests sit beside them under `#[cfg(test)]`.
- `LOGCRAFT_BLESS_SCHEMAS=1 cargo test schema::` rewrites the files. `make schemas` runs it.
- The same change adds `logcraft agents`, which prints this project's changelog instructions as Markdown for `AGENTS.md`, `CLAUDE.md`, or a Cursor rule (#102). It reads only `.changelogs/config.yml` and its flags, writes only to stdout, and never reads stdin. `logcraft init` prints a hint that names it. This repository's `AGENTS.md` block is its output, and a test keeps the two in sync.
- Out of scope: failing on unknown keys at runtime (#110), and the release pipeline that publishes the tag (#47).
