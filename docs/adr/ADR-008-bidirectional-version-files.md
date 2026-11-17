# ADR-008: Version files are a bidirectional exact set

**Date**: 2026-08-22
**Status**: Accepted
**Deciders**: Project maintainer
**Supersedes**: [ADR-004](./ADR-004-version-source-precedence.md)
**Amended by**: [ADR-009](./ADR-009-table-addressed-version-fields.md) — how a
version field is located, and the crates allowed to do it;
[ADR-012](./ADR-012-msbuild-version-files.md) — MSBuild project files as a
fourth format

## Context

ADR-004 made the project manifest the read source of truth and forbade
logcraft from writing a version, so that "performing a release" stayed out
of scope. The forgotten bump is that decision's consequence: `bundle`
writes a changelog heading `cargo`/`npm` publish never reads.

CEO review (`version-file-adapters` / Selective Expansion) amended the
non-goal: rewrite the version field in listed manifests is in; tagging,
publishing, pushing, and dependency ranges stay out. `version_files` also
stops being an ordered search list that skips failures. This ADR records
how read, write, and the optional git commit work so later reviews do not
re-open native tools, skip-unknown, or "bundle also tags."

## Options Considered

### Option 1: Keep ADR-004 — read-only manifests, skip failures

- Pros: no write surface; no format-preservation problem; git stays
  optional everywhere.
- Cons: the human remains the sync between changelog and publish-input.
  That is the forgotten bump.

### Option 2: Surgical write of listed manifests; exact set; optional commit

- Pros: changelog heading and publish-input are the same commit; no
  `npm version` / `cargo set-version` toolchain; empty `version_files` is
  the no-write opt-out; `commit: false` by default does not surprise.
- Cons: public write behaviour; `version_files` listing unknown or missing
  files becomes an error on `bundle`, `version`, and `status`; format
  preservation is now our problem.

### Option 3: Shell out to native version tools

- Pros: each ecosystem's canonical writer.
- Cons: `npm version` tags and commits; `cargo set-version` needs
  cargo-edit; logcraft would require those toolchains. Rejected at office
  hours: native tools are the trap.

## Decision

**Chosen**: Option 2 — surgical write, exact set, optional commit.

Read precedence from ADR-004 stands: a non-empty `version_files` list is
the source of truth; `current_version` is fallback only when the list is
empty. What changes: every listed path must be a known filename
(`Cargo.toml`, `package.json`, and `pyproject.toml` per
[ADR-009](./ADR-009-table-addressed-version-fields.md); MSBuild project and
props files per
[ADR-012](./ADR-012-msbuild-version-files.md)), CWD-relative (same confinement as
`changelog_path`), present, and parseable. The first file's version is the
current version used to compute the next; markdown `bundle` then writes
that next version into **every** listed file. Disagreeing manifests are
overwritten, not policed.

Write is the inverse of read: replace the same field the read located, without
rewriting the rest of the file.
[ADR-009](./ADR-009-table-addressed-version-fields.md) amends how that field is
located — by table path via `toml_edit` rather than by first regex match — and
lifts this ADR's original ban on a TOML editing crate.

`commit` defaults false. When true, markdown `bundle` (not dry-run, not
JSON) stages only files it touched and creates one git commit. Git missing,
CWD not the work tree root, or dirty paths bundle will not touch: hard
error. No tag, no push.

## Consequences

### Positive

- The file publish reads matches the changelog heading after `bundle`.
- Exact-set failures are loud on preview commands, not only at release.
- Git remains optional for `gen` and for any project that omits `commit`.

### Negative / Trade-offs

- Listing both `Cargo.toml` and `package.json` in a single-ecosystem repo
  is now an error. The README example must list only the files the project
  has.
- First `version =` line in a Cargo workspace manifest can still be
  `[workspace.package]`. The write uses the same line the read uses. Resolved by
  [ADR-009](./ADR-009-table-addressed-version-fields.md), which addresses
  `package.version` and `workspace.package.version` explicitly.
- `commit: true` makes git fatal for that project's `bundle` only.

## Implementation Notes

- Validate every listed file (and, if `commit`, git readiness) before
  mutating the changelog or any manifest.
- `--format json` and `--dry-run` write nothing, including version files.
  Dry-run prints the writes (and a would-commit line when `commit` is true).
- `init` does not emit `commit` or auto-detect manifests.
- This repository keeps `version_files: [Cargo.toml]` and does **not** set
  `commit: true` in this sprint (CEO sequencing step 2).
