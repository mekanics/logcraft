# ADR-004: Project manifest is the version source of truth

**Date**: 2026-08-22 (retroactive — decision made in `1dac335`)
**Status**: Superseded by [ADR-008](./ADR-008-bidirectional-version-files.md)
**Deciders**: Project maintainer

## Context

Computing the next version needs a current version to bump. Two sources were
available: a `current_version` field in `.changelogs/config.yml`, and the
project's own manifest (`Cargo.toml`, `package.json`) named in `version_files`.

Holding both is a duplication with a guaranteed drift direction. A release
pipeline bumps the manifest — that is what `cargo publish` and `npm publish`
read — and nothing bumps the config. After one release the config is stale, and
a stale `current_version` produces a wrong next version silently, with no error
to notice.

The tool also has to work in projects with no recognised manifest at all, so
the manifest cannot be the only source.

## Options Considered

### Option 1: `current_version` in config as the sole source

- Pros: no manifest parsing; works identically in any language ecosystem.
- Cons: requires a write to the config on every release, which logcraft
  deliberately does not do (releasing is out of scope per the PRD). Guaranteed
  to go stale.

### Option 2: Manifest first, config as fallback

- Pros: the manifest is already maintained by the release process, so the
  source of truth is the file that is actually kept correct. The config field
  survives for projects with no supported manifest.
- Cons: two code paths; parsing per manifest format; a project that lists a
  manifest _and_ sets `current_version` gets the manifest, which may surprise
  someone who set the config value expecting it to win.

### Option 3: Read the latest git tag

- Pros: no file parsing; tags are the canonical release marker in most
  workflows.
- Cons: makes `git` a hard dependency for a core operation, when everywhere
  else it is optional and degrades gracefully. Tag naming conventions vary, and
  shallow CI clones frequently have no tags.

## Decision

**Chosen**: Option 2 — `version_files` first, `current_version` as fallback.

The manifest is bumped by the release process regardless of logcraft, so it is
the only source that stays correct without logcraft writing to it — which keeps
the tool read-only with respect to versioning, as the PRD requires. The config
field is retained, not removed, so projects without a supported manifest still
work. Git tags are rejected because they would promote an optional dependency
into a required one.

This repository [dogfoods](./ADR-005-dogfood-logcraft.md) the decision: `1dac335` removed `current_version` from
its own `.changelogs/config.yml`, leaving `version_files: [Cargo.toml]`.

## Consequences

### Positive

- No duplicated version state to keep in sync; the manifest is authoritative.
- logcraft never writes a version anywhere, keeping "perform releases" cleanly
  out of scope.
- Projects with no recognised manifest still work via `current_version`.
- `logcraft version` reflects reality immediately after a manifest bump, with
  no config edit.

### Negative / Trade-offs

- `current_version` is silently ignored whenever a listed manifest yields a
  version. The precedence is documented but not surfaced at runtime.
- Manifest support is a closed set: `Cargo.toml` and `package.json`. Any other
  ecosystem must fall back to `current_version`.
- `Cargo.toml` detection is a line regex anchored to `^version\s*=`, so it
  matches the first such line in the file. In a workspace manifest where
  `[workspace.package]` precedes `[package]`, that can be the wrong one.

## Implementation Notes

- The precedence chain is
  `detect_version_from_files(config.version_files)` → `config.current_version`
  → error. It is duplicated in `bundle`, `status`, and `version`; changing it
  means changing all three.
- `version_files` is ordered — the first file that yields a version wins;
  unreadable or unparseable files are skipped, not fatal.
- `Version::parse` tolerates a leading `v` and requires exactly three numeric
  components; anything else is `InvalidVersion`.
- `status` degrades to printing the bump level alone when no version is found;
  `version` and `bundle` treat it as an error, because their output is
  meaningless without one.
