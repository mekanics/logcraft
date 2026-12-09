---
title: Supported version files
description: 'logcraft reads and writes the version in package.json, Cargo.toml, Cargo.lock, pyproject.toml, and MSBuild files; anything else is an error.'
type: reference
sidebar:
  label: Supported version files
  order: 12
next:
  link: ../config/
  label: Configuration
---

logcraft reads and writes the version in `package.json`, `Cargo.toml`, `Cargo.lock`, `pyproject.toml`, and MSBuild project and props files; anything else is an error.

List the files under `version_files` in `.changelogs/config.yml`. For how to set them up for each language, see [Write the version into your manifests](../../guides/version-files/).

## Supported files

logcraft recognises a version file by its file name, in any directory:

| File name | Version field | Notes |
| --- | --- | --- |
| `package.json` | The top-level `version` key | |
| `Cargo.toml` | `package.version`, `workspace.package.version`, or both | When both are literal versions, they must agree, and both are written. A root `[package]` with `version.workspace = true` releases `workspace.package.version`. A member whose version is inherited is rejected |
| `Cargo.lock` | The `[[package]]` entries, without a `source`, of the crates the `Cargo.toml` next to it releases, and the `"name version"` references to them | Needs that `Cargo.toml`. The crates are the root crate, if it has a `[package]`, and every workspace member that inherits the workspace version. Every other line stays as it is. Lockfile versions 1 to 4 |
| `pyproject.toml` | `project.version` (PEP 621) and `tool.poetry.version` | When both are present, they must agree, and both are written |
| `*.csproj`, `*.fsproj`, `*.vbproj` | `<Version>` and `<VersionPrefix>` | When both are present, they must agree, and both are written |
| `Directory.Build.props` | `<Version>` and `<VersionPrefix>` | As for the project files |

The first file in `version_files` supplies the current version. `bundle` writes the next version into every listed file.

See [ADR-018: `Cargo.lock` is a version file, and a root `Cargo.toml` releases one version](https://github.com/mekanics/logcraft/blob/main/docs/adr/ADR-018-cargo-lock-and-workspace-versions.md) for how `Cargo.lock` and Cargo workspaces are handled.

## Version format

A version is `X.Y.Z`: three numbers. One leading `v` is accepted on input, in a version file, in `current_version`, and in `bundle <VERSION>`; logcraft writes the version without it. Build metadata, a `+…` suffix, is an error in `bundle <VERSION>` and in the current version.

A fourth number, `X.Y.Z.B`, is accepted only when every file in `version_files` is an MSBuild file. A bump resets every number after the one it raises: from `1.2.3.4`, a minor bump gives `1.3.0.0`.

| Input | Result |
| --- | --- |
| `bundle 1.0.0` | Releases `1.0.0` |
| `bundle v3.0.0` | Releases `3.0.0` |
| `bundle 2.0.0.7`, with only MSBuild version files | Releases `2.0.0.7` |
| `bundle 1.2.3.4`, with `package.json` | `Error: Invalid version string: 1.2.3.4: four-part versions are only accepted in MSBuild version files` |
| `bundle 1.0.0-rc.1` | Releases `1.0.0-rc.1` and moves pending entries to `.changelogs/prerelease/` |
| `bundle 1.0.0+sha.1` | `Error: Invalid version string: 1.0.0+sha.1: build metadata (+…) is not supported` |
| `bundle banana` | `Error: Invalid version string: banana` |

### Prerelease current versions

The current version, from a version file or `current_version`, can be a prerelease in semver form, such as `1.0.0-rc.1`. `status`, `version`, and `bundle` read it.

An automatic bump graduates a prerelease: it drops the prerelease and keeps the base version when every number below the bump level is zero. Otherwise the bump applies as it would to the base version.

| Current version | Highest pending bump | Next version |
| --- | --- | --- |
| `1.0.0-rc.1` | any | `1.0.0` |
| `1.2.0-rc.1` | `minor` | `1.2.0` |
| `1.2.0-rc.1` | `major` | `2.0.0` |
| `1.2.3-rc.1` | `patch` | `1.2.3` |
| `1.2.3-rc.1` | `minor` | `1.3.0` |

To compute and release a prerelease, pass `--pre <ID>` to `version` or `bundle`, or pass an explicit prerelease such as `bundle 1.0.0-rc.1`. `<ID>` must start with a letter and use only letters, digits, and hyphens. Let `T` be the graduated base version from the highest bump across pending and carried entries: when the current version has base `T` and prerelease `ID.n`, `--pre <ID>` yields `T-ID.(n+1)`; otherwise it yields `T-ID.1`. If the result is not newer than the current version, logcraft exits 1.

| Current | Max bump | Command | Next |
| --- | --- | --- | --- |
| `0.9.0` | `minor` | `--pre rc` | `0.10.0-rc.1` |
| `0.10.0-rc.1` | `minor` | `--pre rc` | `0.10.0-rc.2` |
| `0.10.0-rc.2` | `major` | `--pre rc` | `1.0.0-rc.1` |
| `1.0.0-beta.3` | `major` | `--pre rc` | `1.0.0-rc.1` |
| `1.0.0-rc.1` | `major` | `--pre beta` | exit 1 |
| `1.0.0-alpha` | `major` | `--pre alpha` | `1.0.0-alpha.1` |
| `1.0.0-rc.2` | `major` | (none) | `1.0.0` |

A prerelease bundle lists pending entries only and, unless `--keep` is passed, moves them byte-identical into `.changelogs/prerelease/` (**carried** entries). The final `bundle` lists carried plus pending entries and, unless `--keep` is passed, deletes both and removes `.changelogs/prerelease/` if empty.

Until [#138](https://github.com/mekanics/logcraft/issues/138), a `pyproject.toml` that holds the current version must use the semver form `1.0.0-rc.1` (the PEP 440 form `1.0.0rc1` is an error), an MSBuild `<VersionSuffix>` is rejected, and writing a prerelease to `pyproject.toml` or an MSBuild file exits 1 (`<path>: prerelease versions are not supported in this format yet`).

## Rejected on purpose

logcraft does not guess. Each of these is an error, exits 1, and writes nothing. The errors fire when the files are opened, so `status`, `version`, and `bundle --dry-run` report them too.

| Case | Error |
| --- | --- |
| A listed file does not exist | `Invalid version file: package.json: file not found` |
| A file logcraft does not support | `Invalid version file: setup.py: not a known version file` |
| A path listed twice | `Invalid version file: package.json: listed more than once` |
| An absolute path, or a path with `..` | `Invalid version file: ../package.json: ../package.json must not contain '..'` |
| A member `Cargo.toml` whose version is inherited | `Invalid version file: crates/core/Cargo.toml: package.version is inherited from the workspace (version.workspace = true); list the workspace root's Cargo.toml instead` |
| A root `Cargo.toml` whose two versions disagree | `Invalid version file: Cargo.toml: package.version is 1.0.0 but workspace.package.version is 2.0.0; set [package] version.workspace = true to release the workspace version, or remove [workspace.package] version if no member inherits it` |
| A `Cargo.lock` with no `Cargo.toml` next to it | `Invalid version file: Cargo.lock: Cargo.lock needs the Cargo.toml next to it, which was not found` |
| A `Cargo.lock` with no entry for a crate it should change | `Invalid version file: Cargo.lock: no [[package]] entry for x without a source; run cargo generate-lockfile` |
| A `Cargo.toml` with no version | `Invalid version file: Cargo.toml: no package.version or workspace.package.version` |
| A `pyproject.toml` with `dynamic = ["version"]` | `Invalid version file: pyproject.toml: project.version is dynamic; the build backend owns it` |
| A `pyproject.toml` whose two versions disagree | `Invalid version file: pyproject.toml: project.version is 1.0.0 but tool.poetry.version is 1.1.0` |
| A `pyproject.toml` with no version | `Invalid version file: pyproject.toml: no project.version or tool.poetry.version` |
| A `pyproject.toml` current version in PEP 440 prerelease form, such as `1.0.0rc1`, until [#138](https://github.com/mekanics/logcraft/issues/138) | `Invalid version string: 1.0.0rc1` |
| Writing a prerelease to `pyproject.toml`, until [#138](https://github.com/mekanics/logcraft/issues/138) | `pyproject.toml: prerelease versions are not supported in this format yet` |
| An MSBuild file with `<VersionSuffix>`, until [#138](https://github.com/mekanics/logcraft/issues/138) | `Invalid version file: App.csproj: VersionSuffix is present; prerelease versions are not supported` |
| Writing a prerelease to an MSBuild file, until [#138](https://github.com/mekanics/logcraft/issues/138) | `App.csproj: prerelease versions are not supported in this format yet` |
| An MSBuild file whose `<Version>` and `<VersionPrefix>` disagree | `Invalid version file: App.csproj: Version is 1.0.0 but VersionPrefix is 1.1.0` |
| An MSBuild file that sets `<PackageVersion>` | `Invalid version file: App.csproj: PackageVersion is set; declare Version instead` |
| An MSBuild file whose version is only in a conditional `PropertyGroup` | `Invalid version file: App.csproj: Version is only declared in a conditional PropertyGroup` |
| An MSBuild file with no version | `Invalid version file: App.csproj: no Version or VersionPrefix` |
| A version field that is not `X.Y.Z`, such as `1.0` | `Invalid version string: 1.0` |

Every message is printed on stderr after `Error: `.

## What is preserved

logcraft changes only the version value. It finds the field by its position in the file's structure, not by searching for a pattern, so a dependency pinned to the same version is never changed. Comments, key order, indentation, and a trailing comment on the version line survive the write. Nothing else in the file is touched.

`status` and `version` read version files and never write them. `bundle --dry-run` and `bundle --format json` write nothing. See [ADR-009: Version fields are addressed by table, not by first match](https://github.com/mekanics/logcraft/blob/main/docs/adr/ADR-009-table-addressed-version-fields.md).
