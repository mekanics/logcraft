# 6. Reusable snippets

[Back to the index](../content-book.md)

Blocks that appear on more than one page. Build them as shared partials so a
change lands everywhere at once. Each snippet lists where it is used and what
it must stay in sync with.

---

## 6.1 Install

**Used on**: Home (crates.io and Linux), `/docs/install` (all), `/docs/guides/coding-agents` (link).
**Sync with**: `README.md` (Installation); the latest GitHub Release asset
names; `docs/releasing.md` (What a release contains, Publishing to
crates.io); `Cargo.toml` `rust-version` and `[package.metadata.binstall]`.

### crates.io

With a Rust toolchain. `cargo install` compiles logcraft and needs Rust 1.98
or newer; `cargo binstall` downloads the release archive for the platform
instead:

```sh
cargo install logcraft --locked
# or, prebuilt:
cargo binstall logcraft
```

`--locked` builds with the dependency versions the release was tested with.

### npm

Needs Node 18 or newer for the small launcher script; `logcraft` itself is a
native binary installed automatically from an optional `@logcraft-cli/*`
platform package (static musl on Linux), with no install scripts:

```sh
pnpm add -D logcraft-cli          # or: npm install -D logcraft-cli / yarn add -D logcraft-cli / bun add -d logcraft-cli
pnpm exec logcraft --version      # run the installed binary inside the project
npx logcraft-cli --version        # one-shot, no install: also pnpm dlx logcraft-cli, yarn dlx logcraft-cli, bunx logcraft-cli
```

Prereleases publish under `next` (`pnpm add -D logcraft-cli@next`); `latest`
never points at a prerelease. Yarn 4.18 refuses by default a version published
less than a day ago; set `npmMinimalAgeGate` to `0` (or wait a day) to install
a release on its first day. The package named `logcraft` on npm is not this
tool. Do not run `npx logcraft` outside a project that has `logcraft-cli`
installed.

### Release archives

Archive names carry no version. `releases/latest/download/<name>` serves the
latest release; for a pinned version use
`releases/download/v<version>/<name>`.

### Linux

Static build (musl), for any distribution, containers, and agent sandboxes.
Replace `x86_64` with `aarch64` on ARM64:

```sh
curl -fsSLO https://github.com/mekanics/logcraft/releases/latest/download/logcraft-x86_64-unknown-linux-musl.tar.gz
curl -fsSLO https://github.com/mekanics/logcraft/releases/latest/download/logcraft-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum -c logcraft-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf logcraft-x86_64-unknown-linux-musl.tar.gz
sudo mv logcraft-x86_64-unknown-linux-musl/logcraft /usr/local/bin/
```

`sha256sum -c` prints `logcraft-x86_64-unknown-linux-musl.tar.gz: OK`.
The gnu builds (`logcraft-<arch>-unknown-linux-gnu.tar.gz`) need glibc 2.28
or newer: RHEL 8, Rocky 8, Ubuntu 20.04, or later.

### macOS

Apple silicon. Replace `aarch64` with `x86_64` on an Intel Mac:

```sh
curl -fsSLO https://github.com/mekanics/logcraft/releases/latest/download/logcraft-aarch64-apple-darwin.tar.gz
curl -fsSLO https://github.com/mekanics/logcraft/releases/latest/download/logcraft-aarch64-apple-darwin.tar.gz.sha256
shasum -a 256 -c logcraft-aarch64-apple-darwin.tar.gz.sha256
tar -xzf logcraft-aarch64-apple-darwin.tar.gz
sudo mv logcraft-aarch64-apple-darwin/logcraft /usr/local/bin/
```

### Windows

PowerShell, x86_64. Replace `x86_64` with `aarch64` on ARM64. The zip holds
`logcraft.exe` at its top level:

```powershell
$target = "x86_64-pc-windows-msvc"
$base = "https://github.com/mekanics/logcraft/releases/latest/download"
Invoke-WebRequest "$base/logcraft-$target.zip" -OutFile "logcraft-$target.zip"
Invoke-WebRequest "$base/logcraft-$target.zip.sha256" -OutFile "logcraft-$target.zip.sha256"
$expected = (Get-Content "logcraft-$target.zip.sha256").Split(" ")[0]
(Get-FileHash "logcraft-$target.zip" -Algorithm SHA256).Hash -eq $expected
Expand-Archive "logcraft-$target.zip" -DestinationPath "$env:LOCALAPPDATA\logcraft"
```

The hash line prints `True`. Add `%LOCALAPPDATA%\logcraft` to your `PATH`.

> **Note** — The ARM64 Windows build is compiled but not run in release
> verification, because no ARM64 Windows runner is available.

### From the repository

Builds `main`, which can hold unreleased changes. Needs Rust 1.98 or newer:

```sh
cargo install --git https://github.com/mekanics/logcraft --locked
```

### Check the installation

```console
$ logcraft --version
logcraft {version}
```

### Planned channels

[Render as a table on `/docs/install` only. No commands.]

| Channel | Status |
| --- | --- |
| GitHub Action that runs `logcraft check` | Planned ([#58](https://github.com/mekanics/logcraft/issues/58)) |
| PyPI package `logcraft-cli` | Planned ([#61](https://github.com/mekanics/logcraft/issues/61)) |
| Shell and PowerShell installers | Planned ([#46](https://github.com/mekanics/logcraft/issues/46)) |
| Homebrew, apt and other OS package managers | Not planned yet. Ask in [#46](https://github.com/mekanics/logcraft/issues/46) if you need one |

The packages named `logcraft` on npm and PyPI are not this tool. Do not run `npx logcraft` or `uvx logcraft`.

---

## 6.2 The 30-second demo

**Used on**: Home hero; README (optional); social cards as text.
**Sync with**: the `quickstart.sh` capture. Verbatim; one real session.

```console
$ logcraft check --base main
These changes need a changelog entry and none was added:
  src/index.js
Add one with: logcraft gen --title "<what changed for users>" --type <feat|fix|breaking|chore|docs>
Or add a `Changelog: skip` trailer to a commit in the range.
FAILED: 1 problem

$ logcraft gen --title "Greet users by name" --type feat
Created .changelogs/20261207140529-1-greet-users-by-name.yml

$ logcraft check --base main
Entry requirement satisfied.
OK: 1 entry checked

$ logcraft bundle
Updated CHANGELOG.md
Updated package.json
Deleted 1 entry file from .changelogs/
```

Between the second `check` and `bundle`, the session committed the entry and
merged the branch; those git commands are omitted from this block and shown
in the Quickstart. Caption when used alone: "Real output from logcraft
{version}."

The resulting `CHANGELOG.md`:

```markdown
# Changelog

## [0.2.0] - 2026-12-07

### Features
- Greet users by name (#1) (Dana Reyes)
```

---

## 6.3 AGENTS.md snippet

**Used on**: `/docs/reference/cli/agents` (Output), `/docs/guides/coding-agents` (link), `/docs/guides/add-to-an-existing-project`.
**Sync with**: the output of `logcraft agents` from the release binary, for
the demo config below. Generated; never hand-edited. If `agents` output
changes, re-capture.

The page introduces it with: "For a project with this
`.changelogs/config.yml`:"

```yaml
version_files: [package.json]
entry_required:
  paths: ['src/**', 'package.json']
```

"`logcraft agents` prints:"

````markdown
## Changelog entries

This project records each user-visible change as one YAML entry file in `.changelogs/`, managed with logcraft. At release time `logcraft bundle` turns the pending entries into `CHANGELOG.md`.

### When a change needs an entry

A change to any of these paths needs a new entry: `src/**`, `package.json`. `logcraft check --base origin/main` enforces it and fails when one is missing.

A change that needs no entry passes with a `Changelog: skip` trailer as the last paragraph of a commit message. Never add the trailer to a change a user would notice.

### Create an entry

```sh
logcraft gen --title "<what changed for users>" --type <feat|fix|breaking|chore|docs>
```

Without a terminal, `gen` never prompts: it exits 2 and names every missing flag. `--issue` takes a reference such as `"#93"` or `PROJ-101`; when omitted, it is detected from a branch named like `fix/93-...`. The author defaults to `GIT_AUTHOR_NAME`, then `git config user.name`; with neither, the entry has no author.

| Type | Default bump | Heading |
| --- | --- | --- |
| `feat` | minor | Features |
| `fix` | patch | Fixes |
| `breaking` | major | Breaking Changes |
| `chore` | patch | Chores |
| `docs` | patch | Documentation |

### Rules

- Never edit `CHANGELOG.md` directly. `logcraft bundle` writes it at release time.
- Never change the version in `package.json` by hand. `logcraft bundle` writes it at release time.
- Commit the new `.changelogs/*.yml` file in the same pull request as the change.

### Confirm

```sh
logcraft status --format json
logcraft check --base origin/main
```

`check` exits 0 when release-ready, 1 when an entry is invalid or a required entry is missing (the output names the files and the `gen` command), and 2 when it could not check, for example a missing base or a shallow clone.
````

Without `entry_required` in the config, the "When a change needs an entry"
section reads instead:

```markdown
This project does not configure `entry_required`, so nothing enforces it. Add an entry for every change a user would notice.
```

---

## 6.4 GitHub Actions job

**Used on**: `/docs/guides/enforce-in-ci`, Home (link only).
**Sync with**: this repository's `.github/workflows/changelog.yml` (same
triggers, label logic, and `fetch-depth: 0`); the install snippet (6.1); the
latest release version. The install steps were run on 2026-12-07 with
`RUNNER_TEMP` and `GITHUB_PATH` set by hand; the workflow as a whole has not
run on GitHub. Run it once in a test repository before publishing.

Copy to `.github/workflows/changelog.yml`:

```yaml
name: Changelog

on:
  pull_request:
    types: [opened, synchronize, reopened, labeled, unlabeled]

permissions:
  contents: read

jobs:
  changelog:
    name: Changelog
    runs-on: ubuntu-latest
    env:
      LOGCRAFT_VERSION: {version}
    steps:
      - uses: actions/checkout@v7
        with:
          fetch-depth: 0

      - name: Install logcraft
        run: |
          target=x86_64-unknown-linux-musl
          base="https://github.com/mekanics/logcraft/releases/download/v${LOGCRAFT_VERSION}"
          cd "$RUNNER_TEMP"
          curl -fsSLO "$base/logcraft-$target.tar.gz"
          curl -fsSLO "$base/logcraft-$target.tar.gz.sha256"
          sha256sum -c "logcraft-$target.tar.gz.sha256"
          tar -xzf "logcraft-$target.tar.gz"
          echo "$RUNNER_TEMP/logcraft-$target" >> "$GITHUB_PATH"

      - name: Check changelog entry
        env:
          BASE_REF: ${{ github.base_ref }}
          SKIP_CHANGELOG: ${{ contains(github.event.pull_request.labels.*.name, 'skip-changelog') }}
        run: |
          args=(--base "origin/${BASE_REF}")
          if [ "${SKIP_CHANGELOG}" = "true" ]; then
            args+=(--allow-missing)
          fi
          logcraft check "${args[@]}"
```

Copy that explains it on the page:

- `fetch-depth: 0` fetches full history, so `origin/<base>` and the merge base
  exist. Without it, `check` exits 2 on a shallow clone.
- The version is pinned. Update `LOGCRAFT_VERSION` when you upgrade.
- The `skip-changelog` label is a convention of this workflow, not a logcraft
  feature: the job maps it to `--allow-missing`, which skips the entry
  requirement and still validates every entry. The `labeled` and `unlabeled`
  triggers re-run the job when the label changes.

> **Planned (#58)** — A ready-made GitHub Action. Until it ships, use the job
> above.

---

## 6.5 Error message examples

**Used on**: `/docs/reference/exit-codes`, command reference pages, the
Coding agents guide, Home (one example).
**Sync with**: release binary output. Captured with stdin not a terminal.
Each block shows the command, the output (stdout and stderr together), and
the exit code as a comment line the copy button ignores.

### `gen` without a terminal

```console
$ logcraft gen
Error: missing --title, --type (stdin is not a terminal, so logcraft cannot prompt). Re-run with --title "<TITLE>" --type feat|fix|breaking|chore|docs.
# exit 2
```

```console
$ logcraft gen --title "Add CSV export"
Error: missing --type (stdin is not a terminal, so logcraft cannot prompt). Re-run with --type feat|fix|breaking|chore|docs.
# exit 2
```

A custom type with no default bump:

```console
$ logcraft gen --type security --title "Rotate session keys"
Error: missing --bump (stdin is not a terminal, so logcraft cannot prompt). Re-run with --bump patch|minor|major.
# exit 2
```

With `require_author: true` and no name in config or git:

```console
$ logcraft gen --title "Rotate session keys" --type security
Error: missing --author (stdin is not a terminal, so logcraft cannot prompt). Re-run with --author "<NAME>".
# exit 2
```

### `check` finds invalid entries

```console
$ logcraft check
.changelogs/bad-one.yml: title is empty
.changelogs/bad-one.yml: unknown type `feet`; define it under `type_definitions` or use one of: feat, fix, breaking, chore, docs
.changelogs/bad-three.yaml: not a valid entry: title: invalid type: sequence, expected a string at line 1 column 8
.changelogs/bad-two.yml: bump `patch` is lower than the default `major` for type `breaking`
.changelogs/config.yaml: logcraft reads .changelogs/config.yml, so this file is ignored; rename it to config.yml
FAILED: 5 problems
# exit 1
```

The files behind it, for the page that explains each problem:

```yaml
# .changelogs/bad-one.yml
title: ""
type: feet
bump: patch
```

```yaml
# .changelogs/bad-two.yml
title: Drop the v1 API
type: breaking
bump: patch
```

```yaml
# .changelogs/bad-three.yaml
title: [unclosed
```

`.changelogs/config.yaml` is an empty file.

### `check --format json` with problems

```json
{
  "ok": false,
  "entries": [
    {
      "file": ".changelogs/bad-one.yml",
      "problems": [
        {
          "code": "empty_title",
          "message": "title is empty"
        },
        {
          "code": "unknown_type",
          "message": "unknown type `feet`; define it under `type_definitions` or use one of: feat, fix, breaking, chore, docs"
        }
      ]
    },
    {
      "file": ".changelogs/bad-three.yaml",
      "problems": [
        {
          "code": "unparseable",
          "message": "not a valid entry: title: invalid type: sequence, expected a string at line 1 column 8"
        }
      ]
    },
    {
      "file": ".changelogs/bad-two.yml",
      "problems": [
        {
          "code": "bump_below_default",
          "message": "bump `patch` is lower than the default `major` for type `breaking`"
        }
      ]
    },
    {
      "file": ".changelogs/config.yaml",
      "problems": [
        {
          "code": "misnamed_config",
          "message": "logcraft reads .changelogs/config.yml, so this file is ignored; rename it to config.yml"
        }
      ]
    }
  ],
  "entry_required": null,
  "remedy": null
}
```

stderr adds `Error: check failed: 5 problems`; exit 1.

### `check --base` with a missing entry (JSON)

```json
{
  "ok": false,
  "entries": [],
  "entry_required": {
    "base": "main",
    "status": "missing",
    "matched_paths": [
      "src/index.ts"
    ],
    "skipped_by": null
  },
  "remedy": "logcraft gen --title \"<what changed for users>\" --type <feat|fix|breaking|chore|docs>"
}
```

### `check` could not check (exit 2)

```console
$ logcraft check --base does-not-exist
Error: cannot check: unknown base ref does-not-exist
# exit 2
```

```console
$ logcraft check --base origin/main
Error: cannot check: cannot compare origin/main with HEAD: fatal: origin/main...HEAD: no merge base. This is a shallow clone: fetch the full history (in GitHub Actions, actions/checkout with `fetch-depth: 0`)
# exit 2
```

```console
$ logcraft check
Error: cannot check: invalid entry_required.paths pattern `/abs/**`: /abs/** is not a CWD-relative path
# exit 2
```

```console
$ logcraft check --allow-missing
error: the following required arguments were not provided:
  --base <REF>

Usage: logcraft check --base <REF> --allow-missing

For more information, try '--help'.
# exit 2
```

### Other commands

An entry file that cannot be read stops `list`, `status`, `version`, and
`bundle`:

```console
$ logcraft list
Error: 2 entry files cannot be read:
  .changelogs/bad-three.yaml: not a valid entry: title: invalid type: sequence, expected a string at line 1 column 8
  .changelogs/config.yaml: logcraft reads .changelogs/config.yml, so this file is ignored; rename it to config.yml
Fix or delete them, then run this again. `logcraft check` lists every problem.
# exit 1
```

```console
$ logcraft version
Error: No unreleased entries found in .changelogs
# exit 1
```

```console
$ logcraft bundle v1.0.0-rc.1
Error: Invalid version string: v1.0.0-rc.1: prerelease and build-metadata suffixes are not supported
# exit 1
```

```console
$ logcraft list --format yaml
error: invalid value 'yaml' for '--format <FORMAT>'
  [possible values: text, json]

For more information, try '--help'.
# exit 2
```

---

## 6.6 The entry file

**Used on**: Home (How it works), `/docs`, `/docs/reference/entry-file`.
**Sync with**: `schemas/entry.schema.json`; `gen` output.

As `gen` writes it:

```yaml
# yaml-language-server: $schema=https://raw.githubusercontent.com/mekanics/logcraft/v{version}/schemas/entry.schema.json
title: Add dark mode to the dashboard
type: feat
bump: minor
author: Dana Reyes
issue_ref: '#123'
```

Minimal, hand-written (valid; `author` and `issue_ref` are optional):

```yaml
title: Add dark mode to the dashboard
type: feat
bump: minor
```

How it renders in `CHANGELOG.md`, under `### Features`:

```markdown
- Add dark mode to the dashboard (#123) (Dana Reyes)
```

---

## 6.7 The minimal config

**Used on**: Home (How it works), Quickstart, Add to an existing project.
**Sync with**: `schemas/config.schema.json`.

```yaml
version_files: [package.json]
entry_required:
  paths: ['src/**', 'package.json']
```

What `logcraft init` writes:

```yaml
# yaml-language-server: $schema=https://raw.githubusercontent.com/mekanics/logcraft/v{version}/schemas/config.schema.json
default_author: null
current_version: null
version_files: []
type_definitions: {}
```
