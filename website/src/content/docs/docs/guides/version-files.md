---
title: Write the version into your manifests
description: 'List your manifests under version_files; the first supplies the current version, and logcraft bundle writes the next version into all of them.'
type: how-to
sidebar:
  label: Write the version into your manifests
  order: 8
next:
  link: ../../reference/version-files/
  label: Supported version files
---

List your manifests under `version_files` in `.changelogs/config.yml`; the first one supplies the current version, and `bundle` writes the next version into all of them.

`logcraft status` and `logcraft version` read the version files and never write them. Only `logcraft bundle` writes, and `bundle --dry-run` and `bundle --format json` write nothing.

## List your version files

`version_files` is the exact set of files logcraft may read and write. List only files this project has:

```yaml
version_files: [package.json]
```

Every path is relative to the repository root. Each listed file must exist and be a supported version file, or `bundle`, `version`, and `status` exit 1 and name the file. The first file supplies the current version; `bundle` writes the next version into every file in the list.

logcraft finds the version by its position in the file, not by searching for a pattern, so a dependency's version is never mistaken for the project's own. Formatting, comments, and key order survive the write. `bundle` prints one line per file it updates:

```console
$ logcraft bundle
Updated CHANGELOG.md
Updated package.json
Deleted 1 entry file(s) from .changelogs/
```

## Node.js

List `package.json`. logcraft reads and writes its top-level `version` key:

```yaml
version_files: [package.json]
```

## Rust

List the root `Cargo.toml`, and `Cargo.lock` after it so the lock stays in step:

```yaml
version_files: [Cargo.toml, Cargo.lock]
```

logcraft reads and writes the version a root `Cargo.toml` releases:

- `package.version` for a single crate.
- `workspace.package.version` for a workspace root, including a virtual one with no `[package]`, and a root `[package]` with `version.workspace = true`.
- Both, when the file has a literal `package.version` and a literal `workspace.package.version`. They must agree; if they differ, logcraft names both values and writes nothing.

`Cargo.lock` is read with the `Cargo.toml` next to it, which decides the crates that change: the root crate, if the file has a `[package]`, and every workspace member that inherits the workspace version. `bundle` updates only those crates' entries in the lock and the references to them, so a build with `--locked` passes after `bundle`:

```console
$ logcraft bundle
Updated CHANGELOG.md
Updated Cargo.toml
Updated Cargo.lock
Deleted 1 entry file(s) from .changelogs/
```

A registry or git crate with the same name is never changed, and every other line of the lock stays as it is. Lockfile versions 1 to 4 work. A lock that has no entry for a crate it should change fails with `no [[package]] entry for <name> without a source; run cargo generate-lockfile`.

A member crate whose version is inherited (`version.workspace = true`) is rejected if you list it, because the version lives in the root:

```text
Error: Invalid version file: crates/core/Cargo.toml: package.version is inherited from the workspace (version.workspace = true); list the workspace root's Cargo.toml instead
```

Members that inherit the version are not written by logcraft: Cargo reads their version from the root. Members with their own literal version are left as they are; versioning workspace packages independently is not supported ([#68](https://github.com/mekanics/logcraft/issues/68)). See [ADR-018: `Cargo.lock` is a version file, and a root `Cargo.toml` releases one version](https://github.com/mekanics/logcraft/blob/main/docs/adr/ADR-018-cargo-lock-and-workspace-versions.md).

## Python

List `pyproject.toml`. logcraft reads and writes `project.version` (PEP 621) and `tool.poetry.version`. When both are present, they must agree, and `bundle` writes both:

```yaml
version_files: [pyproject.toml]
```

A project whose build backend owns the version, with `dynamic = ["version"]`, is rejected:

```text
Error: Invalid version file: pyproject.toml: project.version is dynamic; the build backend owns it
```

Use `current_version` for such a project; see [Something else](#something-else).

A prerelease current version must use the semver form, `1.0.0-rc.1`. The PEP 440 form, `1.0.0rc1`, is an error until [#138](https://github.com/mekanics/logcraft/issues/138):

```text
Error: Invalid version string: 1.0.0rc1
```

## .NET

List the MSBuild file that holds the version: a `*.csproj`, `*.fsproj`, or `*.vbproj` project, or `Directory.Build.props`. logcraft reads and writes `<Version>` and `<VersionPrefix>`; when both are present, they must agree, and `bundle` writes both:

```yaml
version_files: [src/App/App.csproj]
```

MSBuild files accept a four-part version, `X.Y.Z.B`. A bump resets the parts after the one it raises: with `<Version>1.2.3.4</Version>`, a minor bump gives `1.3.0.0`. `logcraft bundle 2.0.0.7` sets the fourth part explicitly. A four-part version is accepted only when every listed version file is an MSBuild file.

logcraft does not read `<VersionSuffix>` yet ([#138](https://github.com/mekanics/logcraft/issues/138)). A file that sets it is rejected:

```text
Error: Invalid version file: App.csproj: VersionSuffix is present; prerelease versions are not supported
```

## Something else

For a project with no supported manifest, leave `version_files` empty and set `current_version`:

```yaml
current_version: '1.1.0'
```

logcraft computes the next version from `current_version` and writes no manifest. `bundle` does not change `current_version` either: after each release, set it to the version you released, or the next `bundle` computes from the old value. When `version_files` lists a file, `current_version` is ignored.

## What logcraft refuses to guess

logcraft rejects a version file it cannot read with certainty, rather than guess. Each case exits 1 and writes nothing:

| Case | Error |
| --- | --- |
| A listed file does not exist | `Invalid version file: package.json: file not found` |
| An unsupported file | `Invalid version file: setup.py: not a known version file` |
| A file listed twice | `Invalid version file: package.json: listed more than once` |
| A path with `..` | `Invalid version file: ../package.json: ../package.json must not contain '..'` |
| A member `Cargo.toml` whose version is inherited | `Invalid version file: crates/core/Cargo.toml: package.version is inherited from the workspace (version.workspace = true); list the workspace root's Cargo.toml instead` |
| A root `Cargo.toml` whose two versions disagree | `Invalid version file: Cargo.toml: package.version is 1.0.0 but workspace.package.version is 2.0.0; set [package] version.workspace = true to release the workspace version, or remove [workspace.package] version if no member inherits it` |
| A `Cargo.lock` with no `Cargo.toml` next to it | `Invalid version file: Cargo.lock: Cargo.lock needs the Cargo.toml next to it, which was not found` |
| A `pyproject.toml` with `dynamic = ["version"]` | `Invalid version file: pyproject.toml: project.version is dynamic; the build backend owns it` |
| A `pyproject.toml` whose two versions disagree | `Invalid version file: pyproject.toml: project.version is 1.0.0 but tool.poetry.version is 1.1.0` |
| An MSBuild file with `<VersionSuffix>`, until [#138](https://github.com/mekanics/logcraft/issues/138) | `Invalid version file: App.csproj: VersionSuffix is present; prerelease versions are not supported` |
| An MSBuild file whose `<Version>` and `<VersionPrefix>` disagree | `Invalid version file: App.csproj: Version is 1.0.0 but VersionPrefix is 1.1.0` |
| An MSBuild file that sets `<PackageVersion>` | `Invalid version file: App.csproj: PackageVersion is set; declare Version instead` |

Every message starts with `Error: ` on stderr. The full list is in [Supported version files](../../reference/version-files/#rejected-on-purpose).
