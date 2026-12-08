# ADR-011: Versions are X.Y.Z, plus an MSBuild-only build component

**Date**: 2026-08-25
**Status**: Amended by [ADR-021](./ADR-021-prerelease-versions.md)
**Deciders**: Project maintainer

## Context

`Version` parsed exactly three numeric fields. That bound only the auto-bump
path: `logcraft bundle <VERSION>` took an unvalidated `String` and wrote it
into the changelog and every version file. `bundle banana` succeeded.
`bundle 1.2.0-beta.1` succeeded. The tool could not *compute* a prerelease,
but it would *ship* one.

Adding MSBuild version files (see [ADR-012](./ADR-012-msbuild-version-files.md))
forced the question. MSBuild's format is `major.minor.patch[.build]`, so a
`.csproj` at `1.0.0.0` would be refused by a three-part parser — the feature
dying on its only target repo. And MSBuild's `VersionSuffix` is a prerelease
split across two elements: refusing it in the adapter while the explicit path
still accepted `1.2.0-beta.1` would punish one file shape for a limit the
other escaped.

Widening `Version` globally to four parts would let a `Cargo.toml` at
`1.0.0.0` be bumped to `1.1.0.0`, which Cargo rejects. Today that errors;
a global widening would convert a loud refusal into a broken manifest.

logcraft is at `0.1.0` and has no `0.x` special-casing: a `breaking` entry
resolves to a major bump and would ship `1.0.0`. Recording this CLI break as
`feat` (→ `0.2.0`) is a known informality, not a product decision to add
pre-1.0 semver rules.

## Options Considered

### Option 1: Keep three-part parse; refuse four-part and prerelease only in the MSBuild adapter

- Pros: smallest `Version` change; existing adapters untouched.
- Cons: the explicit path still writes `banana`; a `<Version>1.0.0.0</Version>`
  project is refused; `VersionSuffix` refusal is an adapter special case, not
  a global rule.

### Option 2: Validate every path; optional fourth component permitted per format

- Pros: one version model on every path; `bundle banana` and
  `bundle 1.2.0-beta.1` become errors; MSBuild four-part versions work;
  Cargo/npm/pyproject stay three-part; `VersionSuffix` inherits the global
  no-prerelease rule.
- Cons: breaking CLI change for anyone who passed a non-version as
  `bundle <VERSION>`; `VersionFiles` now owns syntax, not just location.

### Option 3: Accept four-part versions globally; still validate the explicit path

- Pros: simpler parser, no per-format flag.
- Cons: logcraft would write `1.1.0.0` into a `Cargo.toml`. Cargo rejects that
  as invalid semver.

## Decision

**Chosen**: Option 2 — validate every path; four-part is per-format.

`Version` gains `build: Option<u64>`. Three segments always parse; four
parse only when every listed format permits a build component (MSBuild
yes, Cargo / npm / pyproject no). An empty `version_files` list forbids
four-part, matching today's `current_version` behaviour. A bump resets
`build` to `0` when present (`1.2.3.7` + patch → `1.2.4.0`), mirroring the
existing cascade that zeroes everything below the bumped level.

`Version::parse` is `pub(crate)`. The public route is
`VersionFiles::parse_version`, which ANDs `permits_build_component` across
the listed set so a mixed `.csproj` + `Cargo.toml` listing cannot smuggle a
four-part value into Cargo.

The explicit `bundle <VERSION>` path goes through the same parse. That is
a breaking CLI change, recorded as `feat` rather than `breaking` so this
repo ships `0.2.0` instead of `1.0.0`.

Prerelease *generation* (auto-bumping `1.3.0-beta.1`) stays out: it would
change what a bump means, and no user is asking.

## Consequences

### Positive

- After `bundle`, every listed file carries a version logcraft can actually
  represent — or nothing was written.
- `logcraft bundle banana` is no longer a way to corrupt a manifest.
- Four-part MSBuild versions round-trip; three-part ecosystems cannot be
  written into an invalid shape.

### Negative / Trade-offs

- `bundle 1.2.0-beta.1` now fails. Anyone who scripted a prerelease through
  the explicit path must bump `semver.rs` first.
- A mixed listing of MSBuild and Cargo files refuses four-part versions even
  when only the `.csproj` needs them. That is the cost of one version for
  the whole set.
- Pre-1.0 major-as-`breaking` remains informal.

## Implementation Notes

- `allows_build_component` is `!files.is_empty() && files.iter().all(...)`.
  A bare `.all()` is `true` on an empty set and would silently start
  accepting four-part `current_version` values.
- `status` stays tolerant of an unparseable current version (prints a line,
  exit 0). `bundle` and `version` do not.
- Display emits `1.2.3` or `1.2.3.0`; the changelog heading follows.
