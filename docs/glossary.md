# logcraft — Glossary

> Definitions of the domain, technical, and product terms used across the
> logcraft documentation, CLI output, and code. When in doubt, link to this file
> rather than redefine a term in place.
>
> Tag legend: **(config)** a key in `.changelogs/config.yml` · **(CLI)** a
> command or flag · **(code)** a type or function name that carries the concept.

## A — C

**Agent instructions** _(CLI: `logcraft agents`)_ — this project's changelog
rules as Markdown, printed to stdout for `AGENTS.md`, `CLAUDE.md`, or a Cursor
rule. Generated from `.changelogs/config.yml` and the `--command` and `--base`
flags; it never edits a file and never reads stdin. See
[ADR-015](./adr/ADR-015-json-schemas-are-the-documented-contract.md) and
[ADR-013](./adr/ADR-013-agents-are-first-class-users.md).

**Author** — the name recorded on an entry and rendered in parentheses after the
title. Optional. Resolved in order: `--author`, [default_author](#d--f),
`GIT_AUTHOR_NAME`, the effective `git config user.name`, then a prompt. A blank
value is never written. Required only when [`require_author`](#m--r) is true.

**Built-in type** — one of the five [entry types](#d--f) logcraft knows without
configuration: `breaking`, `feat`, `fix`, `chore`, `docs`. Each carries a
default heading, order, and bump level that [type definitions](#s--z) may
override. See [ADR-003](./adr/ADR-003-type-definitions-map-for-entry-types.md).

**Bump level** _(code: `BumpLevel`)_ — the semver increment an entry claims:
`patch`, `minor`, or `major`. Declared per entry, not per release. Ordered
`patch < minor < major`, which is what makes [bump resolution](#d--f) a `max()`.

**Build component** _(code: `Version.build`)_ — the optional fourth numeric
field of a version (`1.2.3.4`). Permitted only when every listed
[version file](#s--z) is an MSBuild project or props file. A bump resets it
to `0`. Cargo, npm, and Python manifests stay three-part. See
[ADR-011](./adr/ADR-011-versions-are-x-y-z-plus-msbuild-build.md).

**Bundle** _(CLI: `logcraft bundle`)_ — the release operation: read every
[pending entry](#m--r) (and any [carried entries](#a--c) for a final release),
determine the [next version](#m--r), render a CHANGELOG section,
[prepend](#m--r) it after the [file heading](#d--f) of the
[changelog file](#a--c), write that version into every [version file](#s--z),
and, unless `--keep` is passed, either move pending entries into
`.changelogs/prerelease/` (for a [prerelease](#m--r)) or delete the bundled
entries and remove `.changelogs/prerelease/` if empty (for a final release).
With `--keep`, a final release moves carried entries back to `.changelogs/`.
The verb and the noun (the rendered section) are used interchangeably. See
[ADR-008](./adr/ADR-008-bidirectional-version-files.md) and
[ADR-021](./adr/ADR-021-prerelease-versions.md).

**Carried entry** _(code: `PRERELEASE_DIR`)_ — an [entry](#d--f) already
shipped in a [prerelease](#m--r). It waits in `.changelogs/prerelease/` for
the final release, which lists carried plus [pending entries](#m--r) and,
unless `--keep` is passed, deletes both and removes `.changelogs/prerelease/`
if empty. With `--keep`, it moves them back to `.changelogs/` as pending
entries. See [ADR-021](./adr/ADR-021-prerelease-versions.md).

**Changelog file** _(config: `changelog_path`)_ — the repo's one canonical
changelog. Omit the key (or set `null`) to use `CHANGELOG.md` at the process
CWD. If set, a CWD-relative path; empty, absolute, and `..` values are
invalid. Markdown [bundle](#a--c) [prepends](#m--r) here. See
[ADR-006](./adr/ADR-006-cwd-relative-changelog-path.md).

**Changelog: skip trailer** — the git [commit trailer](https://git-scm.com/docs/git-interpret-trailers)
`Changelog: skip`. On any commit in the range `check --base` compares, it skips
the [entry requirement](#d--f). git parses it, so the key is case-insensitive
and the line must be in the trailer block, not the middle of the message. The
value is compared case-insensitively. Renovate sets it through `commitBody`.
See [ADR-014](./adr/ADR-014-logcraft-check.md).

**Check** _(CLI: `logcraft check`)_ — validates every [pending entry](#m--r)
and [carried entry](#a--c), and with `--base`, the [entry requirement](#d--f). Exit 0 when release-ready,
1 when a rule fails, 2 when it could not check. Fails closed: it never passes
when it cannot compute the diff. `--allow-missing` skips only the entry
requirement. See [ADR-014](./adr/ADR-014-logcraft-check.md).

**Commit** _(config: `commit`)_ — when true, markdown [bundle](#a--c) creates
one git commit of the files it touched (changelog, [version files](#s--z),
moved or deleted entries). Default false; omit the key. No tag, no push. Requires
running from the work tree root. See
[ADR-008](./adr/ADR-008-bidirectional-version-files.md).

**Current version** _(config: `current_version`)_ — the version the next release
is computed from. Fallback only: used when [version files](#s--z) is empty.
See [ADR-008](./adr/ADR-008-bidirectional-version-files.md).

**Custom type** _(code: `EntryType::Custom`)_ — an [entry type](#d--f) that is
not one of the five built-ins, e.g. `security` or `perf`. Any unrecognised type
string parses as one. Without a matching [type definition](#s--z) it renders
under its raw name and sorts last, and `logcraft check` fails the entry as an
unknown type. See
[ADR-003](./adr/ADR-003-type-definitions-map-for-entry-types.md).

## D — F

**`default_author`** _(config)_ — a name used for every entry in the project,
skipping git detection and the prompt. Useful for bots. A blank value counts
as unset.

**Dogfooding** — this repository is a logcraft project: changelog lines are
written with `logcraft gen` and released with `logcraft bundle`, never by
editing `CHANGELOG.md` by hand. Format and config changes must keep this
repo's `.changelogs/` working. See
[ADR-005](./adr/ADR-005-dogfood-logcraft.md).

**Dry run** _(CLI: `--dry-run`)_ — bundle in preview mode: print the rendered
section (prefixed with `# Changelog` when that [file heading](#d--f) would be
injected), the [version file](#s--z) writes, a would-commit line when
[commit](#a--c) is true, and the files that would be moved or deleted. Writes
nothing. The guaranteed no-write path.

**Entry** _(code: `Entry`)_ — one changelog-worthy change, stored as a single
YAML file in the [entry directory](#d--f), named `.yml` or `.yaml`. Five
fields: `title`, `type`, `bump`, `author`, `issue_ref`. The unit that makes
changelog contribution conflict-free. `gen` writes `.yml`. An entry file that
cannot be read fails `bundle`, `version`, `status` and `list`. See
[ADR-001](./adr/ADR-001-file-per-entry-changelog-fragments.md) and
[ADR-016](./adr/ADR-016-entry-files-fail-closed-and-yaml-is-an-entry-extension.md).

**Entry directory** _(code: `CHANGELOGS_DIR`)_ — where entry files live,
`.changelogs/`. Holds the entry files (`.yml` or `.yaml`). Also holds
`config.yml`, which entry loading excludes; a `config.yaml` is flagged:
logcraft never reads a `config.yaml` as config, so `check` reports it as
`misnamed_config` and `bundle`, `version`, `status` and `list` fail on it.
Not configurable. See
[ADR-002](./adr/ADR-002-flat-changelogs-directory.md) and
[ADR-016](./adr/ADR-016-entry-files-fail-closed-and-yaml-is-an-entry-extension.md).

**Entry requirement** _(CLI: `check --base`)_ — the rule that a change touching
`entry_required.paths` must add an entry. Its status is `not_required`,
`satisfied` (an entry file was added in the range), `skipped` (by the
[`Changelog: skip` trailer](#a--c) or `--allow-missing`), or `missing`. Only an
added `.changelogs/<name>.yml` or `.yaml` satisfies it. See
[ADR-014](./adr/ADR-014-logcraft-check.md) and
[ADR-016](./adr/ADR-016-entry-files-fail-closed-and-yaml-is-an-entry-extension.md).

**`entry_required`** _(config)_ — `entry_required.paths`, a list of CWD-relative
globs naming the changes that need an entry. `*` stays within one directory,
`**` crosses directories, and paths under `.changelogs/` never match. Absent or
empty means never required. See [ADR-014](./adr/ADR-014-logcraft-check.md).

**Entry schema** _(files: `schemas/entry.schema.json`,
`schemas/config.schema.json`)_ — the JSON Schemas for an [entry](#d--f) file
and for `config.yml`, generated from the Rust types and checked in. `gen` and
`init` link a file to its schema with a first-line modeline,
`# yaml-language-server: $schema=<url>`, at the tag of the writing binary. The
schemas are strict; a schema-valid entry can still fail [check](#a--c). See
[ADR-015](./adr/ADR-015-json-schemas-are-the-documented-contract.md).

**Entry type** _(code: `EntryType`)_ — the category of a change (`feat`, `fix`,
`security`, …). Determines the CHANGELOG [heading](#g--l), the section
[order](#m--r), and the default [bump level](#a--c). An open set — see
[custom type](#a--c).

**File heading** _(code: `FILE_HEADING`)_ — the `# Changelog` line at the top of
the [changelog file](#a--c), or a custom ATX H1 already there. Not a config
key. Markdown [bundle](#a--c) injects `# Changelog` when the file is new or has
no opening H1; it never duplicates the H1 and never rewrites a custom one.
Keep a Changelog preamble between the H1 and the first `##` is left in place.
See [ADR-007](./adr/ADR-007-changelog-file-heading.md).

**Fragment** — synonym for [entry](#d--f), used when discussing the general
technique (as in `towncrier`'s "news fragments"). Prefer _entry_ in logcraft
docs and output.

## G — L

**Graduate** _(code: `Version::bump`)_ — what an automatic bump does to a
[prerelease](#m--r) current version: it removes the prerelease and keeps the
base version when every component below the [bump level](#a--c) is zero. The
[build component](#a--c) counts as below patch. Otherwise the bump applies as
for a stable version. `1.0.0-rc.1` + any bump → `1.0.0`; `1.2.0-rc.1` + major
→ `2.0.0`; `1.2.3-rc.1` + minor → `1.3.0`. See
[ADR-021](./adr/ADR-021-prerelease-versions.md).

**Grouping** _(code: `group_entries`)_ — collecting pending entries by [entry
type](#d--f) into CHANGELOG sections, then sorting those sections by resolved
[order](#m--r).

**Heading** _(config: `type_definitions.<type>.heading`)_ — the `### …` title of
a CHANGELOG [section](#s--z), e.g. "Bug Fixes" for `fix`. Resolved from the
type definition, then the [built-in type](#a--c) default, then the raw type
name. Distinct from the [file heading](#d--f) (`# Changelog`).

**Issue reference** _(code: `issue_ref`)_ — the ticket a change belongs to,
rendered after the title. Auto-detected from the current git branch
(`feat/123-…` → `#123`, `fix/GH-456-…` → `#456`, `feat/PROJ-101-…` →
`PROJ-101`) and overridable with `--issue`. Optional.

**Launcher** _(file: `npm/launcher/logcraft.js`)_ — the JavaScript file the
[npm package](#m--r) (`logcraft-cli`) installs as `logcraft` (and
`logcraft-cli`). It finds the binary in the installed
[platform package](#m--r) (or at `LOGCRAFT_BINARY`) and runs it, forwarding
arguments, stdin, stdout, stderr, and the exit code; exits 127 when it cannot
find or start the binary. See
[ADR-022](./adr/ADR-022-npm-distribution-with-platform-packages.md).

## M — R

**Next version** _(CLI: `logcraft version`; code: `NextRelease`)_ — the
[current version](#a--c) incremented by the resolved [bump level](#a--c) over
pending plus [carried entries](#a--c).
`next_release` returns the current version, the bump, and the next version.
The bump is absent when nothing is pending or carried, and the next version is present
only when both the current version and the bump are. Computable at any time,
not just at release, which is what makes it usable in CI. Three numeric parts
(`X.Y.Z`) unless every listed [version file](#s--z) is MSBuild, in which case
a [build component](#a--c) is preserved. A [prerelease](#m--r) current
version [graduates](#g--l) on a plain bump; `--pre <ID>` computes the next
prerelease `T-ID.k`. Explicit `bundle <VERSION>` is validated the same
way and accepts a prerelease such as `1.0.0-rc.1`; a non-version or build
metadata (`+…`) is an error. See
[ADR-011](./adr/ADR-011-versions-are-x-y-z-plus-msbuild-build.md) and
[ADR-021](./adr/ADR-021-prerelease-versions.md).

**npm package** _(package: `logcraft-cli`)_ — the main npm package users
install (`logcraft-cli`, never the unrelated `logcraft` package on npm). It
installs the [launcher](#g--l) as `logcraft` (and `logcraft-cli`) and lists the
six [platform packages](#m--r) as `optionalDependencies`, with no install
script. See
[ADR-022](./adr/ADR-022-npm-distribution-with-platform-packages.md).

**Order** _(config: `type_definitions.<type>.order`)_ — the position of a type's
section within a release; lower sorts first. Defaults to the built-in order, or
99 for unconfigured [custom types](#a--c).

**Output format** _(CLI: `--format`)_ — `text` (human output; for `bundle`, the
markdown section) or `json` (the stdout contract in
[ADR-013](./adr/ADR-013-agents-are-first-class-users.md) rule 2). `markdown` is
an alias of `text`. `list`, `status`, `version`, `check`, and `bundle` share it. An
unknown value exits 2 and names the accepted values.

**Pending entry** — an [entry](#d--f) directly in `.changelogs/`, not shipped
in any release. Distinct from a [carried entry](#a--c) in
`.changelogs/prerelease/`. Called "unreleased" in CLI output.

**Platform package** _(scope: `@logcraft-cli/*`)_ — one of the six npm packages
(`@logcraft-cli/darwin-arm64`, `@logcraft-cli/darwin-x64`,
`@logcraft-cli/linux-arm64-musl`, `@logcraft-cli/linux-x64-musl`,
`@logcraft-cli/win32-arm64`, `@logcraft-cli/win32-x64`) holding the prebuilt
`logcraft` binary for one OS and CPU. Installed automatically as an optional
dependency of the [npm package](#m--r), never by hand. See
[ADR-022](./adr/ADR-022-npm-distribution-with-platform-packages.md).

**Prepend** — how bundling writes: the new release (`## [version] - date` and
its [sections](#s--z)) goes immediately after the [file heading](#d--f) (and
any preamble before the first `##`) of the [changelog file](#a--c); prior
releases follow unchanged and are never rewritten. See
[ADR-007](./adr/ADR-007-changelog-file-heading.md).

**Prerelease** _(code: `Version.pre`)_ — a version with a `-<identifiers>`
suffix, such as `1.0.0-rc.1`. It sorts below the stable version of the same
base. logcraft reads a prerelease current version, [graduates](#g--l) it on
an automatic bump, computes the next prerelease with `--pre <ID>`, and bundles
a prerelease by moving pending entries into `.changelogs/prerelease/` as
[carried entries](#a--c) until the final release rolls them up. Until #138,
pyproject needs the `1.0.0-rc.1` form for reading, MSBuild `<VersionSuffix>` is
refused, and writing a prerelease to `pyproject.toml` or an MSBuild file is not
supported yet. See [ADR-021](./adr/ADR-021-prerelease-versions.md).

**Bump resolution** _(code: `resolve_bump`)_ — deriving one release [bump
level](#a--c) from a set of entries by taking the maximum.

**Release archive** _(dist artifact)_ — the file a [release](./releasing.md)
publishes for one target: `logcraft-<target>.tar.gz`, or `.zip` for Windows.
The name has no version; the version is in the release URL. It holds the
`logcraft` binary (`logcraft.exe` on Windows), `README.md`, `LICENSE`, and `CHANGELOG.md`.
Each archive has a `.sha256` file, and `sha256.sum` covers the whole release. Every
archive is checked before the GitHub Release is created. See
[ADR-017](./adr/ADR-017-release-pipeline-with-dist.md).

**`require_author`** _(config)_ — when true, `gen` will not write an entry
without an [author](#a--c). At a terminal it asks until the answer is
non-blank. Without a terminal it exits 2 and names `--author`. Default false;
omit the key.

**Resolver** _(code: `resolve_heading`, `resolve_default_bump`, `resolve_order`)_ — a function implementing the fallback chain [type
definition](#s--z) → [built-in type](#a--c) → hardcoded default. Consumers must
go through a resolver rather than reading `type_definitions` directly. See
[ADR-003](./adr/ADR-003-type-definitions-map-for-entry-types.md).

## S — Z

**Section** — one `### Heading` block within a release, holding every entry of
one [entry type](#d--f). Not the [file heading](#d--f).

**Section heading** — synonym for [heading](#g--l). Use this when contrasting
with the [file heading](#d--f).

**Self-hosting** — synonym for [dogfooding](#d--f). Prefer _dogfooding_; this
entry exists so older docs that said "self-hosted" still resolve. See
[ADR-005](./adr/ADR-005-dogfood-logcraft.md).

**Slug** — the title-derived portion of an entry filename: lowercased,
non-alphanumerics collapsed to hyphens, capped at 40 characters.

**Type definition** _(config: `type_definitions`, code: `TypeDef`)_ — the
per-type configuration block holding [heading](#g--l), default [bump
level](#a--c), and [order](#m--r). All fields optional; the map is
order-preserving and its key order drives the `gen` prompt. The single
extension point for entry types — see
[ADR-003](./adr/ADR-003-type-definitions-map-for-entry-types.md).

**Version file** _(config: `version_files`, code: `VersionFiles`)_ — a project
manifest that carries the [current version](#a--c): `Cargo.toml`,
`Cargo.lock` (which needs the `Cargo.toml` next to it), `package.json`,
`pyproject.toml`, `*.csproj` / `*.fsproj` / `*.vbproj`, or
`Directory.Build.props`. An exact set: every listed path must be a known
filename or MSBuild extension, CWD-relative, present, and parseable. The first
file supplies the number used to compute the [next version](#m--r); markdown
[bundle](#a--c) writes that next version into every listed file. An empty list
falls back to [current version](#a--c) and is a no-write path. See
[ADR-008](./adr/ADR-008-bidirectional-version-files.md),
[ADR-012](./adr/ADR-012-msbuild-version-files.md), and
[ADR-018](./adr/ADR-018-cargo-lock-and-workspace-versions.md).

**Version field** — the exact location inside a [version file](#s--z) that
holds the version: `package.version` and `workspace.package.version` in
`Cargo.toml` (when both are literals they must agree), the `[[package]]`
entries of the released crates in `Cargo.lock`, the top-level `version` key in
`package.json`, `project.version` and `tool.poetry.version` in `pyproject.toml`,
`<Version>` and/or `<VersionPrefix>` in an MSBuild project or props file.
Addressed by position rather than matched by pattern, so a dependency's
pinned version is never read or written as the project's own. A member's
inherited version (`version.workspace = true`) is rejected in favour of
listing the workspace root, and a root that inherits releases the workspace
version. `dynamic` and `VersionSuffix` declarations are rejected. See
[ADR-009](./adr/ADR-009-table-addressed-version-fields.md),
[ADR-012](./adr/ADR-012-msbuild-version-files.md), and
[ADR-018](./adr/ADR-018-cargo-lock-and-workspace-versions.md).
