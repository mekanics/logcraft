# ADR-009: Version fields are addressed by table, not by first match

**Date**: 2026-08-22
**Status**: Accepted
**Deciders**: Project maintainer
**Amends**: [ADR-008](./ADR-008-bidirectional-version-files.md)
**Amended by**: [ADR-012](./ADR-012-msbuild-version-files.md) — MSBuild
project files as a fourth format, dispatched by filename or extension
**Amended by**: [ADR-018](./ADR-018-cargo-lock-and-workspace-versions.md) — Cargo.lock and a root
Cargo.toml's two version fields

## Context

ADR-008 made listed manifests bidirectional and closed the question of
_whether_ logcraft writes a version. It also ruled out new TOML and JSONC
crates, so both adapters located the version by taking the **first** regex
match: `(?m)^version\s*=\s*"([^"]+)"` in `Cargo.toml`, and the first
`"version":` in `package.json`.

That works on conventional files and silently misreads unconventional ones.
Nothing requires `[package]` to be the first table in a Cargo manifest, so a
`[dependencies.regex]` block above it makes the first `version =` a dependency
requirement — read as the package's version, and then overwritten with the
release version. ADR-008 already recorded the sibling case (a workspace root's
first `version =` may be `[workspace.package]`) as accepted breakage.

Adding `pyproject.toml` as the third format forced the question. A Python
project may declare its version at `project.version` (PEP-621) or
`tool.poetry.version`, or both, and a `dynamic = ["version"]` project declares
it in neither. First-match cannot distinguish these, and picking the wrong one
corrupts a manifest rather than failing.

## Options Considered

### Option 1: Keep regex, anchor each pattern to its table

- Pros: no new dependency; ADR-008 stands unamended.
- Cons: a regex that tracks TOML table context is a partial TOML parser with
  none of the guarantees. Comment and quoting edge cases stay ours. Poetry and
  PEP-621 in one file need two anchored patterns plus an agreement check, which
  is where the approach stops paying.

### Option 2: Parse TOML with `toml_edit`, address fields by path

- Pros: `project.version` and `package.version` are addressed, not guessed;
  `toml_edit` is format-preserving by design, so comments, key order, and
  whitespace survive a write; it is the crate `cargo` itself uses to edit
  manifests, and the crate `knope` uses for the same job.
- Cons: one new dependency (plus `toml_datetime`, `toml_parser`,
  `toml_writer`, `winnow`). Amends ADR-008's no-new-crates line. A bare
  top-level `version = "..."` in a `Cargo.toml` with no `[package]` table is no
  longer accepted — correctly, since that is not a manifest logcraft can
  publish from.

### Option 3: `toml_edit` for TOML and a JSONC crate for `package.json`

- Pros: symmetric; removes first-match from both ecosystems.
- Cons: a second editing dependency for one field. `package.json` has exactly
  one ambiguity worth removing — a nested `version` appearing before the
  top-level one — and a depth-aware scan of ~40 lines closes it without a crate.

## Decision

**Chosen**: Option 2 for TOML, with a depth-aware byte scan for JSON.

`Cargo.toml` reads `package.version`, falling back to
`workspace.package.version` when a manifest carries only the latter. A
non-string value (`version.workspace = true`) is a hard error naming
workspace inheritance rather than a silent read of the wrong number.

`pyproject.toml` reads `project.version` and `tool.poetry.version`. When both
are present they must be equal — a package has one version — and a write
updates both. `dynamic = ["version"]` is a hard error, because the build
backend owns that value.

`package.json` keeps `serde_json` for validation and splices bytes, but locates
the `"version"` key at object depth 1, so a dependency's pinned version can
never be read or written as the package's own.

Each format is one file under `src/version_file/`, dispatched by a `Format`
enum in `mod.rs`. The set is closed and compiled in — no downstream crate adds
a format — so an exhaustive `match` is the right dispatch: it makes the
compiler name every site a new format must satisfy. Trait objects were
rejected for buying openness this module does not want.

## Consequences

### Positive

- A version field is now identified by where it lives, so an unconventional
  manifest fails loudly instead of being corrupted.
- Comments and formatting survive a bump, including a trailing comment on the
  version line itself.
- `pyproject.toml`'s two declarations can no longer drift apart through
  logcraft.
- A new format is one new file plus one enum arm, with the compiler enforcing
  the rest.

### Negative / Trade-offs

- Five new transitive dependencies for what was one regex.
- A `Cargo.toml` without `[package]` or `[workspace.package]` is now an error
  where the old regex would have found a bare `version` key.
- The version is parsed twice per file — once on `open`, once on `write` —
  because the snapshot holds bytes rather than a parsed document. Irrelevant at
  a handful of files per release, and it keeps the snapshot format-agnostic.

## Implementation Notes

- `toml_field.rs` holds the three helpers both TOML adapters share: `parse`,
  `read`, and a `replace` that preserves the value's `Decor`.
- Adapters come in paired `extract` + `splice`; `splice` re-derives the same
  field `extract` read, so the two cannot disagree about which field is the
  version.
- `pyproject.toml` validates before writing either declaration, so a
  disagreeing file is never left half-written.
