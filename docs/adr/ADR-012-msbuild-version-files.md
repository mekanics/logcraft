# ADR-012: MSBuild project files are a version-file format

**Date**: 2026-08-25
**Status**: Accepted
**Deciders**: Project maintainer
**Amends**: [ADR-009](./ADR-009-table-addressed-version-fields.md)
**Depends on**: [ADR-011](./ADR-011-versions-are-x-y-z-plus-msbuild-build.md)

## Context

ADR-008 made `version_files` a bidirectional exact set. ADR-009 made each
format one file under `src/version_file/`, dispatched by a `Format` enum
keyed on an exact filename: `Cargo.toml`, `package.json`, `pyproject.toml`.

A .NET project lists nothing in that catalog, so `bundle` refuses the file
and the maintainer is back to the hand-edit ADR-008 exists to kill. .NET
also has no canonical version property (`Version`, `VersionPrefix`,
`VersionSuffix`, `PackageVersion`, …), and its files are XML with
conditional `PropertyGroup`s — none of which the TOML/JSON adapters cover.

The catalog's filename key also cannot admit `App.csproj`: the name is not
the format.

## Options Considered

### Option 1: `.csproj` only, `<Version>` only, hand-rolled XML scan

- Pros: smallest arm.
- Cons: the target project's property was unverified; `.fsproj` / `.vbproj` /
  `Directory.Build.props` are the same XML; a byte scan of XML is far
  riskier than JSON's depth counter.

### Option 2: One MSBuild arm; `Version`/`VersionPrefix`; `roxmltree` + byte splice

- Pros: one parse path for the whole MSBuild family; extension dispatch
  admits `*.csproj` without opening the catalog to plugins; `roxmltree` has
  zero transitive crates and `node.range()`, so the write is the same
  technique as `package_json.rs`; property rules refuse what logcraft cannot
  represent (see ADR-011).
- Cons: first extension-keyed entry; one new dependency (`memchr` transitively);
  `VersionSuffix` and conditional `<Version>` need explicit policy.

### Option 3: Shell out to `dotnet` / MSBuild to evaluate the real version

- Pros: would honour conditions, `$(Property)` references, and derived
  properties.
- Cons: a toolchain becomes a runtime dependency of a static binary. Same
  trap ADR-008 recorded for `npm version` / `cargo set-version`.

## Decision

**Chosen**: Option 2 — one MSBuild format, surgical XML edit.

Dispatch is filename first, then lowercase extension:

| Admitted                           | Keyed by  |
| ---------------------------------- | --------- |
| `Directory.Build.props`            | filename  |
| `*.csproj`, `*.fsproj`, `*.vbproj` | extension |

`.csprojj` and `Directory.Build.targets` stay rejected. The closed-set
discipline governs _formats_ (parse strategies), not file extensions: all
four names are one format.

The adapter reads and writes whichever of `<Version>` or `<VersionPrefix>`
is present. Both present must agree, and a write updates both — the same
rule ADR-009 set for `project.version` versus `tool.poetry.version`.
`PackageVersion`, `AssemblyVersion`, `FileVersion`, and
`InformationalVersion` are never written; MSBuild derives them. A file
that has only `<PackageVersion>` gets a teaching error naming it and
pointing at `<Version>`.

`<VersionSuffix>` in a `PropertyGroup` is a hard error: that is ADR-011's
no-prerelease rule, inherited rather than defined here.

A `PropertyGroup` (or ancestor, or the element itself) with a `Condition`
that also sets a version is recorded and warned on stderr; the
unconditional element is still written. Conditional groups with no version
are ignored. Only-conditional versions, two unconditional elements of the
same tag, empty or self-closing `<Version>`, and invalid XML are errors.

Only property elements inside a `PropertyGroup` are considered. A
`PackageReference` child `<Version>` is NuGet metadata, not the project's
version — scanning every `Version` in the document would recreate ADR-009's
first-match defect.

`roxmltree` locates the text node; the write replaces only those bytes, in
descending span order so a two-element splice cannot invalidate offsets.
BOM, CRLF, comments, and attributes survive by construction. The crate
pulls in `memchr` and nothing else — no XML-editing stack.

`extract` prints the conditional-version warning; `splice` does not.
ADR-009 has `splice` re-derive the field `extract` read, so a warning
inside the shared `locate` would fire twice per bundle.

## Consequences

### Positive

- A .NET project can list its `.csproj` (or a shared `Directory.Build.props`)
  and get the same forgotten-bump protection as Cargo.
- Four-part versions (`1.0.0.0`) round-trip under ADR-011's per-format gate.
- The catalog still grows by one file plus one enum arm.

### Negative / Trade-offs

- logcraft does not evaluate MSBuild conditions or `$(Property)` references.
  A true condition that overrides `<Version>` ships a different number than
  the changelog heading; the warning names that case rather than blocking.
- This repo cannot dogfood the arm (ADR-005). Tests against committed
  fixtures are the substitute.
- Extension matching is case-insensitive; exact filenames stay case-sensitive.

## Implementation Notes

- `Format::from_path` replaces `from_filename`. Unknown paths error as
  "not a known version file"; existing assertions key off the file name and
  the phrase `version file`.
- `Format::permits_build_component` is true only for `MsBuild`.
- Local tag names are compared, so the legacy
  `xmlns="…/msbuild/2003"` namespace behaves like SDK-style.
- `locate` returns `shadowed_by: Vec<String>` so the conditional-version
  rule is unit-tested on a return value, not on stderr.
- Version-like elements are admitted only when they have a `PropertyGroup`
  ancestor, so a `PackageReference` child `<Version>` cannot be read or written
  as the project's.
