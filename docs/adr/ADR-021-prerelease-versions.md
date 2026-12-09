# ADR-021: Prerelease versions are read, graduated, and computed with `--pre`

**Date**: 2026-12-08
**Status**: Accepted
**Deciders**: Project maintainer
**Amends**: [ADR-011](./ADR-011-versions-are-x-y-z-plus-msbuild-build.md)

## Context

[ADR-011](./ADR-011-versions-are-x-y-z-plus-msbuild-build.md) made a version `X.Y.Z`, or `X.Y.Z.B` when every listed file is MSBuild. A prerelease such as `1.0.0-rc.1` was an error on every path. It kept prerelease generation out because "no user is asking".

Users now ask. A project that ships release candidates has a version file at `1.0.0-rc.1`. logcraft refused to read it, so `version`, `bundle` and `status` all failed on that project. Such a project also needs to cut the next rc and, later, the final release, with a changelog that lists every change since the last stable release.

Epic #135 covers this. Its decisions were made with the maintainer on 2026-12-08. The work is split into three child issues: #136 (read and graduate), #137 (`--pre` and prerelease bundling), and #138 (PEP 440 and MSBuild suffix mappings).

This ADR also corrects one stale line in ADR-011. ADR-011 says "`status` stays tolerant of an unparseable current version (exit 0)". That is no longer true: `status` has failed closed since #108.

## Options Considered

### D1: how much prerelease support

1. **Full prerelease mode.** logcraft reads a prerelease, accepts an explicit one, and computes the next one with `--pre <ID>`. Chosen.
2. **Read and graduate only.** Rejected. A project could not cut an rc with logcraft.
3. **Explicit prereleases only.** Rejected. The user would compute every rc number by hand.

### D2: an automatic bump from a prerelease

1. **Graduate like npm.** An automatic bump from a prerelease releases its base when the bump fits: `1.0.0-rc.1` + any bump → `1.0.0`; `1.2.3-rc.1` + minor → `1.3.0`. Chosen.
2. **Drop the suffix and then bump.** Rejected. `1.0.0-rc.1` + minor would give `1.1.0` and skip the release the rc was a candidate for.
3. **Refuse an automatic bump.** Rejected. Every final release would need an explicit version.

### D3: what an rc bundle does with its entries

1. **Roll up into the final release.** An rc bundle writes its own CHANGELOG section and keeps its entries. The final release section lists every change since the last stable release. Chosen.
2. **Consume entries per rc.** Rejected. The final release section would list only the changes made after the last rc.
3. **An rc writes version files only.** Rejected. An rc would have no CHANGELOG section.

### D4: where carried entries live

1. **Carried entries move to `.changelogs/prerelease/`**, unchanged. Chosen. Today's code already skips subdirectories, so a carried entry is not pending.
2. **Stamp a field on each entry.** Rejected. It changes the entry format and every reader of it.
3. **One shared state file.** Rejected. Parallel branches would conflict on it.

### D5: prereleases in `pyproject.toml`

1. **Write canonical PEP 440** (`1.0.0rc1`). Only `alpha`, `beta` and `rc` are allowed when a pyproject file is listed. Chosen.
2. **Write the semver string as is.** Rejected. PEP 440 normalises `1.0.0-rc.1` to `1.0.0rc1`, so the file would not match the version Python tools report.

### D6: MSBuild `<VersionPrefix>` projects

1. **Give them a `<VersionSuffix>`**, created or removed as needed. Chosen.
2. **Refuse `<VersionPrefix>` projects.** Rejected. Those projects could not release a prerelease with logcraft.

## Decision

### Version model (#136)

- The accepted form is `[v]X.Y.Z[.B][-<pre>]`. `<pre>` is dot-separated identifiers matching `[0-9A-Za-z-]+`. A numeric identifier with a leading zero is rejected (semver §9). The four-part `.B` rule of ADR-011 is unchanged.
- Build metadata (`+sha.abc`) stays rejected, with the message `{input}: build metadata (+…) is not supported`.
- Ordering follows semver §11:
  - numeric components first, then the MSBuild build component, then the prerelease;
  - a stable version sorts above any prerelease of the same base;
  - numeric identifiers sort below alphanumeric ones, and alphanumeric ones compare by ASCII, so `RC` < `rc`;
  - with an equal prefix, the longer identifier set sorts higher.
  - Example: `1.0.0-alpha < 1.0.0-alpha.1 < 1.0.0-beta < 1.0.0-rc.1 < 1.0.0`.
- **Graduate rule.** A bump on a prerelease removes the prerelease and keeps the base when every component below the bump level is zero. The build component counts as below patch. Otherwise it bumps as before. The result is always stable.

  | Current | Bump | Next |
  | --- | --- | --- |
  | `1.0.0-rc.1` | major, minor or patch | `1.0.0` |
  | `1.2.0-rc.1` | major | `2.0.0` |
  | `1.2.3-rc.1` | minor | `1.3.0` |
  | `1.0.1.0-rc.1` | patch | `1.0.1.0` |
  | `1.0.1.3-rc.1` | patch | `1.0.2.0` |

- In #136, an explicit `bundle X.Y.Z-…` exited 1 and wrote nothing; #137 shipped prerelease bundling, so explicit prereleases are now accepted.
- Until #138, `1.0.0rc1` in `pyproject.toml` stays an error; `1.0.0-rc.1` parses. MSBuild `<Version>1.0.0-rc.1</Version>` reads; `<VersionSuffix>` stays refused. Writing a prerelease to `pyproject.toml` or an MSBuild file exits 1 with `{path}: prerelease versions are not supported in this format yet`.

### `--pre` (#137)

- `--pre <ID>` takes an `ID` matching `^[A-Za-z][0-9A-Za-z-]*$`; anything else exits 2. `--pre` together with an explicit `VERSION` exits 2.
- Let `C` be the current version and `L` the highest bump over pending plus carried entries, and let `T = C.bump(L)`.
  - Plain `bundle` and `version` give `T`.
  - With `--pre ID`: `k = n + 1` when `C` has the same base as `T` and `C`'s prerelease is `[ID, n]`; otherwise `k = 1`. The next version is `T-ID.k`. If that is not greater than `C`, exit 1.
- Carried entries plus a stable current version is an error for every command that computes a version. An explicit `bundle X.Y.Z` is the escape hatch: a final release rolls up carried plus pending entries.
- Bundling has three release kinds:
  - a prerelease lists the pending entries and moves them to `.changelogs/prerelease/`;
  - a final release with carried entries lists carried plus pending entries and deletes both;
  - a final release without carried entries behaves as before.
- `--keep` keeps every listed entry unreleased, so the next `bundle` releases it again. A prerelease with `--keep` moves nothing. A final release with `--keep` moves each carried entry back to `.changelogs/`, byte-identical, and removes `.changelogs/prerelease/` once empty; a pending entry of the same name refuses the bundle, naming both paths. Amended 2026-12-09: a final `--keep` used to leave carried entries in place on a stable version, so `status`, `version` and every computed `bundle` (plain or `--pre`) failed; only an explicit `bundle X.Y.Z`, or moving the entries back by hand, released them.
- Every check runs before any file is written.
- With an empty `version_files`, a prerelease bundle is allowed. The user updates `current_version` in `.changelogs/config.yml` by hand, as for stable releases. `bundle` prints `Set current_version: "<v>" in .changelogs/config.yml`, and the carried-entries error names `current_version`.

### PEP 440 and MSBuild mappings (#138)

- `pyproject.toml` is written in canonical PEP 440: `alpha.N` → `aN`, `beta.N` → `bN`, `rc.N` → `rcN`. Reading also accepts `alpha`, `beta`, `c`, `pre` and `preview`, the separators `.`, `-` and `_`, and a missing `N`, read as 0. `.devN` and `.postN` stay errors. CHANGELOG headings keep the semver form.
- A `<VersionPrefix>` MSBuild project gets the base in `<VersionPrefix>` and the identifiers in a `<VersionSuffix>` on the next line. A final release removes the suffix. A `<Version>` project gets the full string. A conditional `<VersionSuffix>`, or one anywhere else, is an error.
- **Version files must agree.** Every listed file is read through its format and the parsed versions are compared, so `1.0.0b2` equals `1.0.0-beta.2`. A mismatch exits 1 and names both files. An explicit `bundle X.Y.Z` is exempt. This amends [ADR-004](./ADR-004-version-source-precedence.md) and [ADR-008](./ADR-008-bidirectional-version-files.md) ("the first file wins") when #138 lands; those ADRs are updated in #138.

### Correction to ADR-011

`status` does not tolerate an unparseable current version. It has failed closed since #108. ADR-011's implementation note saying otherwise is stale.

### Out of scope

- build metadata;
- PEP 440 `.devN` and `.postN`;
- special rules for `0.x` versions;
- choosing a prerelease channel from the git branch;
- folding rc sections into the final one in an existing `CHANGELOG.md`;
- comparing an explicit version with the current one;
- prereleases in logcraft's own release pipeline.

## Consequences

### Positive

- A project whose version file holds `1.0.0-rc.1` now works with `version`, `bundle` and `status`.
- An automatic bump from an rc releases the version the rc was a candidate for.
- The final release section lists every change since the last stable release, including the ones already shown in rc sections.
- Carried entries keep the entry format unchanged, so `gen` and the entry schema need no change. `check` validates carried entries using the same rules as pending entries.

### Negative / Trade-offs

- A change appears twice in `CHANGELOG.md`: once in its rc section and again in the final release section. Folding rc sections is out of scope.
- `.changelogs/prerelease/` is a new directory users can see and must commit.
- Carried entries plus a stable current version is an error. A user who changes the version by hand after an rc must bundle the final release with an explicit version.
- A pyproject project can only use the `alpha`, `beta` and `rc` channels.
- Until #138, writing a prerelease to `pyproject.toml` or an MSBuild file is not supported yet.

## Implementation Notes

- **#136** (shipped) implements the version model: parsing, ordering, graduation, and the initial refusal of an explicit prerelease in `bundle`. `Version` gains `pre: Vec<PreId>`; `Version::bump` graduates.
- **#137** (shipped) implements `--pre`, carried entries in `.changelogs/prerelease/`, the three release kinds, and the empty-`version_files` path.
- **#138** implements the PEP 440 and MSBuild `<VersionSuffix>` mappings, the check that version files agree, and the amendments to ADR-004 and ADR-008.
