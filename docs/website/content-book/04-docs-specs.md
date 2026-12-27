# 4. Docs page specs

[Back to the index](../content-book.md)

One spec per docs page. Two pages have full final copy in
[Docs: full copy](05-docs-full-copy.md): the Quickstart and the Coding agents
guide. The others are specified here closely enough that a writer, human or
agent, can produce the page without new decisions.

**Every docs page has:**

- `<title>`: `<H1> — logcraft docs`.
- Meta description: the **Lead** line of its spec, which is also the first
  paragraph of the page (answer first).
- A line under the H1: `Applies to logcraft <version>`, from the release tag.
- "Edit this page on GitHub" and "Copy page as Markdown" at the top right.
- The **Next** link from its spec at the bottom.

Field meanings: **Source of truth** is the file the page must agree with; a
page that disagrees with it is wrong, not the file. **Examples** are the
blocks the page must contain; captured output comes from the scripts in
[Maintenance](09-maintenance.md#94-captured-output).

---

## Get started

### `/docs`

- **H1**: What is logcraft?
- **Type**: Explanation (docs landing) · **Persona**: ALL
- **Lead**: logcraft is a command-line tool that keeps one small YAML entry per change in `.changelogs/` and turns the pending entries into a `CHANGELOG.md` section and the next semver version at release time.
- **Purpose**: orient a reader who arrived from search or an agent that fetched `/docs.md`, and route them.
- **Source of truth**: `docs/PRD.md` (Vision, Non-Goals), `README.md` intro.
- **Outline**:
  - H2 What logcraft does — the three verbs: write an entry (`gen`), check it (`check`), bundle it (`bundle`).
  - H2 Who it is for — four personas in one line each, each linking to its starting page (2.4 Persona paths).
  - H2 What it does not do — the PRD non-goals in plain words: no commit parsing, no entry writing, no tags/publish/push, no independent multi-package versions (#68), no rewriting older releases, no archive of bundled entries.
  - H2 Where to start — three cards: Quickstart, Coding agents guide, Add to an existing project.
- **Key points**: no LLM and no network at run time; single binary; config optional in full.
- **Examples**: the five-field entry YAML (from the Home page, without the modeline).
- **Next**: Install logcraft.

### `/docs/install`

- **H1**: Install logcraft
- **Type**: How-to · **Persona**: SOLO, AGENT
- **Lead**: Install logcraft from crates.io (`cargo install logcraft --locked` or `cargo binstall logcraft`), from npm (`pnpm add -D logcraft-cli` or `npx logcraft-cli`), or download the archive for your platform from the latest GitHub Release and put `logcraft` on your `PATH`.
- **Source of truth**: `README.md` (Installation), `docs/releasing.md` (What a release contains, target table, Publishing to crates.io, Publishing to npm), ADR-019 (crates.io trusted publishing), ADR-022 (npm distribution with platform packages), `Cargo.toml` (`rust-version`, `[package.metadata.binstall]`), the latest release assets.
- **Outline**:
  - H2 Install from crates.io — `cargo install logcraft --locked` (compiles; Rust 1.98 or newer); `cargo binstall logcraft` (downloads the release archive). Pinning a version.
  - H2 Install from npm — `pnpm add -D logcraft-cli` (and npm, Yarn, Bun equivalents), `pnpm exec logcraft --version`, `npx logcraft-cli --version` (and `pnpm dlx`, `yarn dlx`, `bunx`); six `@logcraft-cli/*` optional dependencies (static musl on Linux); no install scripts; needs Node 18+ for the launcher only; `pnpm add -D logcraft-cli@next` for prereleases (`latest` never points at a prerelease); Yarn 4.18 `npmMinimalAgeGate` note; caution that `logcraft` on npm is not this tool.
  - H2 Download a release archive
    - H3 Linux — musl (static, recommended for containers and sandboxes) and gnu (glibc 2.28 or newer: RHEL 8, Rocky 8, Ubuntu 20.04 or newer).
    - H3 macOS — Apple silicon and Intel.
    - H3 Windows — x86_64 and ARM64 `.zip`.
  - H2 Build from the repository — `cargo install --git`, Rust 1.98 or newer; builds `main`, which can hold unreleased changes.
  - H2 Check the installation — `logcraft --version` (or `pnpm exec logcraft --version` in a pnpm project) prints `logcraft {version}`.
  - H2 Install in CI — link to the CI snippet; pin a version, do not use `latest` in CI. With `logcraft-cli` as a devDependency, install from the lockfile including devDependencies and optional dependencies; no separate logcraft install is needed.
  - H2 Planned install channels — table, each row labelled Planned or Not planned yet, with its issue; then the warning about the `logcraft` packages on npm and PyPI.
- **Key points**:
  - The archive extracts to a directory `logcraft-<target>/` holding `logcraft` (`logcraft.exe`), `README.md`, `LICENSE`, `CHANGELOG.md`.
  - Archive names carry no version; the version is in the URL. `releases/latest/download/<name>` always serves the latest release.
  - Each archive has a `.sha256`; `sha256.sum` covers the release.
  - `aarch64-pc-windows-msvc` is built but not executed in release verification (no arm64 Windows runner). Say so.
  - Planned table, in the order the channels ship: the GitHub Action that runs `logcraft check` (#58); the PyPI package `logcraft-cli` (#61); shell and PowerShell installers (#46). Homebrew, apt and other OS package managers are Not planned yet (#46). No commands for planned channels.
  - The packages named `logcraft` on npm and PyPI are not this tool. Say so, and name `npx logcraft` and `uvx logcraft` as commands not to run.
- **Examples**: the install blocks in [Snippets 6.1](06-snippets.md#61-install); the target table:

  | Platform | Archive |
  | --- | --- |
  | Linux x86_64, static | `logcraft-x86_64-unknown-linux-musl.tar.gz` |
  | Linux ARM64, static | `logcraft-aarch64-unknown-linux-musl.tar.gz` |
  | Linux x86_64, glibc 2.28+ | `logcraft-x86_64-unknown-linux-gnu.tar.gz` |
  | Linux ARM64, glibc 2.28+ | `logcraft-aarch64-unknown-linux-gnu.tar.gz` |
  | macOS, Apple silicon | `logcraft-aarch64-apple-darwin.tar.gz` |
  | macOS, Intel | `logcraft-x86_64-apple-darwin.tar.gz` |
  | Windows x86_64 | `logcraft-x86_64-pc-windows-msvc.zip` |
  | Windows ARM64 | `logcraft-aarch64-pc-windows-msvc.zip` |

- **Next**: Quickstart.

### `/docs/quickstart`

Full copy in [5.1 Quickstart](05-docs-full-copy.md#51-quickstart).

---

## Guides

### `/docs/guides/coding-agents`

Full copy in [5.2 Coding agents guide](05-docs-full-copy.md#52-coding-agents-guide).

### `/docs/guides/add-to-an-existing-project`

- **H1**: Add logcraft to an existing project
- **Type**: How-to · **Persona**: SOLO, WS
- **Lead**: Run `logcraft init`, list your version file and the paths that need an entry in `.changelogs/config.yml`, remove the `## [Unreleased]` heading from your `CHANGELOG.md`, and add `logcraft check` to CI.
- **Source of truth**: `README.md` (Configuration), ADR-007 (file heading, preamble), ADR-006 (`changelog_path`), `src/commands/init.rs` output.
- **Outline**:
  - H2 Before you start — run from the repository root; logcraft resolves every path from the current directory.
  - H2 Create the entry directory — `logcraft init`; it never overwrites an existing config (show the `already exists, skipping` output).
  - H2 Point logcraft at your version — `version_files`, or `current_version` when no supported manifest exists.
  - H2 Point logcraft at your changelog file — default `CHANGELOG.md`; `changelog_path` for another CWD-relative path.
  - H2 Prepare your existing `CHANGELOG.md`
    - H3 Move unreleased lines into entries — one `logcraft gen` per line.
    - H3 Delete the `## [Unreleased]` heading — otherwise it sits below the first release logcraft writes.
    - H3 What logcraft keeps — the H1 (a custom one too) and any preamble before the first `##`; older releases are never rewritten.
  - H2 Require entries for code changes — `entry_required.paths`; link to the CI guide.
  - H2 Tell your agents — `logcraft agents >> AGENTS.md`.
  - H2 Check the setup — `logcraft status`, `logcraft bundle --dry-run`.
- **Key points**: `init` prints the `Next: run logcraft agents …` hint; a heading-less changelog gets `# Changelog` injected; existing section heading names (`### Added`) in old releases stay as they are; new releases use logcraft's headings unless you set `type_definitions.<type>.heading`.
- **Examples**: the captured before/after of a Keep a Changelog file with `## [Unreleased]` (from the migration capture), showing why the heading must go:

  ```markdown
  # Changelog

  All notable changes to this project will be documented in this file.

  ## [1.2.0] - 2026-12-07

  ### Features
  - Add CSV export (Dana)

  ## [Unreleased]

  ## [1.1.0] - 2026-10-01
  ```

- **Next**: Require entries in CI and git hooks.

### `/docs/guides/write-an-entry`

- **H1**: Write a good entry
- **Type**: How-to · **Persona**: AGENT, SOLO
- **Lead**: Write the title as what changed for the people who use your project, pick the type that matches that effect, and let the bump default from the type unless the change is bigger.
- **Source of truth**: `docs/personas.md` (reviewer frustrations), ADR-014 (`bump_below_default`), `logcraft agents` output.
- **Outline**:
  - H2 Decide whether the change needs an entry — would someone using the published project notice it? Dependency bumps, CI, refactors, internal docs, and tests-only changes usually need none.
  - H2 Write the title for users
    - H3 Describe the effect, not the code — "Fix the login redirect loop after a session expires", not "Refactor session middleware".
    - H3 One change per entry — two user-visible changes are two entries.
    - H3 Style — imperative or past tense, consistently; no trailing period; under about 100 characters (the `list` table shows 40).
  - H2 Pick the type — table of the five built-in types with bump and default heading.
  - H2 Pick the bump — default from the type; raise it when the change is bigger; `check` rejects a bump below the type's default.
  - H2 Issue reference and author — detected from branch and git; override with `--issue` and `--author`.
  - H2 Edit an entry — it is a YAML file; edit it in the same pull request; run `logcraft check`.
- **Key points**: the built-in `fix` heading is **Fixes** (this repository's config renames it "Bug Fixes"); a custom type needs a type definition; titles render verbatim in `CHANGELOG.md`, Markdown included.
- **Examples**: good/bad title pairs (three); the `bump_below_default` capture:

  ```text
  .changelogs/bad-two.yml: bump `patch` is lower than the default `major` for type `breaking`
  ```

- **Next**: Review entries in pull requests.

### `/docs/guides/enforce-in-ci`

- **H1**: Require entries in CI and git hooks
- **Type**: How-to · **Persona**: SOLO, REV
- **Lead**: Add `entry_required.paths` to `.changelogs/config.yml` and run `logcraft check --base origin/<base-branch>` on every pull request with full git history; it exits 1 when a matching change adds no entry.
- **Source of truth**: ADR-014; `.github/workflows/changelog.yml`; `lefthook.yml`; `README.md` (`logcraft check`).
- **Outline**:
  - H2 Choose the paths that need an entry — globs, CWD-relative; `*` stays in one directory, `**` crosses; `Cargo.toml` matches only the root file; `.changelogs/` never matches.
  - H2 Run `check` in GitHub Actions — the full workflow from [Snippets 6.4](06-snippets.md#64-github-actions-job).
    - H3 Fetch full history — `fetch-depth: 0`, or `check` exits 2 on a shallow clone.
    - H3 Let a label skip the requirement — map a `skip-changelog` label to `--allow-missing`; the `labeled`/`unlabeled` triggers re-run it.
  - H2 Run `check` before you push — lefthook `pre-push` example; any hook manager works.
  - H2 Read the result — exit codes 0/1/2 table; link to Exit codes.
  - H2 Other CI systems — the command is the same; the base must be a ref that exists in the clone.
- **Key points**:
  - With `--base`, git always runs, even without `entry_required`, so a misconfigured CI fails on day one.
  - `check` never passes when it cannot compute the diff.
  - Only an **added** `.changelogs/<name>.yml` or `.yaml` satisfies the requirement; editing an existing entry does not.
  - Needs git 2.22 or later.
  - A stale local `origin/main` in a pre-push hook can over-require; CI fetches fresh and is the gate.
  - Entries are validated with or without `--base`.
- **Examples**: the failing and passing `check --base main` captures; the JSON capture with `"status": "missing"`; the lefthook snippet:

  ```yaml
  pre-push:
    commands:
      changelog:
        run: logcraft check --base origin/main
  ```

- **Next**: Skip the entry requirement for a change.

### `/docs/guides/skip-a-change`

- **H1**: Skip the entry requirement for a change
- **Type**: How-to · **Persona**: AGENT, REV
- **Lead**: Add `Changelog: skip` as the last paragraph of a commit message in the pull request; `logcraft check --base` then reports the requirement as skipped, and still validates every entry.
- **Source of truth**: ADR-014 (trailer rules), glossary "Changelog: skip trailer", `renovate.json`.
- **Outline**:
  - H2 When to skip — the change is invisible to users of the published project. Never for a change a user would notice.
  - H2 Add the trailer — `git commit -m "<subject>" -m "Changelog: skip"`.
    - H3 Rules git applies — must be in the trailer block (last paragraph); key case-insensitive; value compared case-insensitively; anywhere in the message body it is prose and does not count.
  - H2 Skip from CI instead — `--allow-missing`, for a label a reviewer can add from a phone.
  - H2 Skip for bot pull requests — Renovate `commitBody: "Changelog: skip"`.
  - H2 What skipping does not skip — entry validation.
- **Key points**: a trailer on any commit in `<base>..HEAD` skips the requirement; if an entry was also added, the status is `satisfied`, not `skipped`; `--allow-missing` without `--base` is a usage error (exit 2).
- **Examples**: the captured skip output:

  ```console
  $ logcraft check --base main
  Entry requirement skipped (Changelog: skip trailer).
  OK: 0 entries checked
  ```

  and the JSON with `"skipped_by": "trailer"`; the Renovate fragment:

  ```json
  { "commitBody": "Changelog: skip" }
  ```

- **Next**: Review entries in pull requests.

### `/docs/guides/review-pull-requests`

- **H1**: Review entries in pull requests
- **Type**: How-to · **Persona**: REV
- **Lead**: Let CI decide whether an entry is present and valid, and spend review on two questions only: does the title say what changed for users, and are the type and bump right?
- **Source of truth**: `docs/personas.md` (reviewer), ADR-013, ADR-014.
- **Outline**:
  - H2 What CI already checked — presence for matching paths, parse, non-empty title, known type, bump not below the type default, author when required.
  - H2 What only you can judge
    - H3 The wording — user effect, not the commit restated.
    - H3 The type and bump — is this `fix` really `breaking`? `check` blocks a lower bump but cannot know the change is breaking.
    - H3 A skip — does the change behind a `Changelog: skip` trailer really need no entry?
  - H2 Ask for a change — comment on the YAML line; the author edits the entry in the same pull request.
  - H2 Preview the release — `logcraft bundle --dry-run` on `main` shows the section that will ship.
- **Key points**: the entry is a single file in the diff, reviewable on a phone; logcraft never rewrites the wording.
- **Examples**: a short entry diff as it appears in a pull request:

  ```diff
  +title: Require Node.js 20 or newer
  +type: breaking
  +bump: major
  +author: coding-agent
  +issue_ref: PROJ-101
  ```

- **Next**: Require entries in CI and git hooks.

### `/docs/guides/cut-a-release`

- **H1**: Cut a release
- **Type**: How-to · **Persona**: SOLO
- **Lead**: Run `logcraft bundle --dry-run` to preview, then `logcraft bundle` to prepend the section to `CHANGELOG.md`, write the version into your version files, and delete the bundled entries; tag and publish with your own tools.
- **Source of truth**: `README.md` (`bundle` flags, `commit`), SAD (bundle data flow), `docs/releasing.md` (as the worked example of this repo).
- **Outline**:
  - H2 Preview the next version — `logcraft status`, `logcraft version`.
  - H2 Preview the release — `bundle --dry-run`.
  - H2 Bundle — `bundle`; what it writes; output.
  - H2 Choose the version yourself — `bundle 1.0.0`; `X.Y.Z` only (plus MSBuild build number); a prerelease is an error and writes nothing.
  - H2 Commit the release — by hand, or `commit: true` for one commit `chore: release <version>` (needs the work-tree root and no unrelated changes in the files it touches).
  - H2 Keep the entry files — `--keep`.
  - H2 Get the release as JSON — `bundle --format json` writes nothing; use it to build release notes.
  - H2 Then tag and publish — outside logcraft. Link to this repo's `docs/releasing.md` as one example.
- **Key points**: `bundle` with no pending entries exits 1 (`No unreleased entries found in .changelogs`); an unreadable entry file stops `bundle` before any write; the date is local time.
- **Examples**: the `bundle --dry-run`, `bundle`, and resulting `CHANGELOG.md` captures from the 3-entry session; the prerelease error:

  ```text
  Error: Invalid version string: v1.0.0-rc.1: prerelease and build-metadata suffixes are not supported
  ```

  and the `commit: true` dry-run line `[dry-run] Would commit: chore: release 0.3.2`.
- **Next**: Write the version into your manifests.

### `/docs/guides/version-files`

- **H1**: Write the version into your manifests
- **Type**: How-to · **Persona**: SOLO, WS
- **Lead**: List your manifests under `version_files` in `.changelogs/config.yml`; the first one supplies the current version, and `bundle` writes the next version into all of them.
- **Source of truth**: ADR-008, ADR-009, ADR-011, ADR-012, ADR-018, `README.md` (version table).
- **Outline**:
  - H2 List your version files — exact set; every path must exist and be supported.
  - H2 Node.js — `package.json`.
  - H2 Rust — `version_files: [Cargo.toml, Cargo.lock]`. Which version a root `Cargo.toml` releases (`package.version`, `workspace.package.version`, or both, which must agree); which crates' `Cargo.lock` entries change; inheriting members are rejected when listed (ADR-018, #70).
  - H2 Python — `pyproject.toml`; `dynamic = ["version"]` is rejected.
  - H2 .NET — MSBuild files; four-part versions; `<VersionSuffix>` is rejected.
  - H2 Something else — `current_version` in config; logcraft writes no manifest.
  - H2 What logcraft refuses to guess — the rejection list, each with its error.
- **Key points**: the version is addressed by position, so a dependency's version is never touched; formatting and comments survive; `status` and `version` never write.
- **Examples**: one config per ecosystem; the captured `Updated package.json` line; the captured `Updated Cargo.lock` line; the error for a listed member that inherits its version: `Error: Invalid version file: crates/core/Cargo.toml: package.version is inherited from the workspace (version.workspace = true); list the workspace root's Cargo.toml instead`.
- **Next**: Supported version files (reference).

### `/docs/guides/custom-types`

- **H1**: Customize entry types and headings
- **Type**: How-to · **Persona**: SOLO
- **Lead**: Add a block under `type_definitions` in `.changelogs/config.yml` to rename a section heading, change a type's default bump, reorder sections, or add a type such as `security`.
- **Source of truth**: ADR-003, ADR-010, `README.md` (Entry types).
- **Outline**:
  - H2 Rename a section heading — `fix: { heading: "Bug Fixes" }`.
  - H2 Add a custom type — `security: { heading: Security, bump: patch, order: 0 }`; an empty block `security: {}` is enough to pass `check`.
  - H2 Change the order of sections — `order`, lower first; unconfigured custom types sort last (99).
  - H2 Change a default bump — e.g. `breaking.bump: minor` before 1.0.
  - H2 Set the order of the `gen` prompt — key order of `type_definitions`.
- **Key points**: matching is exact (`Feat` is unknown); a custom type with no `bump` makes `gen` without a terminal require `--bump` (show the captured error); every pending entry renders, there is no "hide this type".
- **Examples**: the captured `--bump` error; the `unknown type` check message; a dry-run showing a `### Security` section.
- **Next**: Configuration (reference).

### `/docs/guides/editor-validation`

- **H1**: Validate entries in your editor
- **Type**: How-to · **Persona**: SOLO, AGENT
- **Lead**: Files that `logcraft gen` and `logcraft init` write start with a `# yaml-language-server: $schema=…` line, so an editor with the YAML language server validates and completes them with no setup.
- **Source of truth**: ADR-015, `schemas/*.json`, `src/schema.rs`.
- **Outline**:
  - H2 How it works — the modeline; URL pinned to the tag of the logcraft that wrote the file.
  - H2 Add it to a hand-written file — copy the first line.
  - H2 Validate without an editor — any JSON Schema validator against `schemas/entry.schema.json`.
  - H2 Schema-valid is not check-valid — the schema cannot see `type_definitions`; run `logcraft check`.
  - H2 Unknown keys — the schema rejects them; the runtime ignores them (a typo loads silently, #110 Planned).
  - H2 Files written by a source build — may point at a tag that does not exist; editors show "unable to load schema"; fix the version in the first line.
- **Key points**: logcraft itself never fetches the schema; legacy keys `unreleased_dir` and `type_definitions.*.omit` are marked deprecated in the schema.
- **Examples**: the modeline, with the release version filled in at build time:

  ```yaml
  # yaml-language-server: $schema=https://raw.githubusercontent.com/mekanics/logcraft/v{version}/schemas/entry.schema.json
  ```

- **Next**: Entry file format.

---

## Reference

Reference pages are generated where marked. Generated parts are wrapped in
`<!-- generated:start name -->` / `<!-- generated:end -->` comments and never
hand-edited (see [Maintenance](09-maintenance.md)).

### `/docs/reference/cli`

- **H1**: CLI reference
- **Type**: Reference · **Persona**: ALL
- **Lead**: logcraft has eight commands: `init`, `gen`, `list`, `status`, `version`, `check`, `agents`, and `bundle`; every one runs without a terminal.
- **Source of truth**: `logcraft --help` (generated), SAD `main.rs` section.
- **Outline**:
  - H2 Commands — generated table from `logcraft --help`, each linking to its page.
  - H2 Global options — `-h, --help`, `-V, --version`.
  - H2 Conventions shared by every command
    - H3 Working directory — every path resolves from the current directory.
    - H3 No prompts without a terminal — only `gen` prompts, and only when stdin and stderr are terminals.
    - H3 Output formats — `--format text|json` on `list`, `status`, `version`, `check`, `bundle`; `markdown` is an alias of `text`; an unknown value exits 2.
    - H3 Exit codes — summary; link to Exit codes.
- **Examples**: the generated `--help` block.
- **Next**: `logcraft gen`.

### `/docs/reference/cli/<command>` (command pages)

Eight pages, one template. Generated: the usage line and options table, from
`logcraft <command> --help`. Hand-written: everything else.

**Template**:

- H1 `` `logcraft <command>` ``
- Lead: one sentence, from the `--help` about line, expanded.
- H2 Usage — generated block.
- H2 Options — generated table: flag, value, default, description.
- H2 What it does — numbered behaviour, from the SAD data flow.
- H2 Output — text and JSON examples (captured).
- H2 Exit codes — this command's codes and causes.
- H2 Examples — two to four captured invocations.
- H2 See also — related guides.

**Per-command content**:

| Command | Lead | Must cover | Captures to use |
| --- | --- | --- | --- |
| `init` | Creates `.changelogs/` and a default `config.yml`, and never overwrites an existing config. | Idempotent; writes the schema modeline; prints the `logcraft agents` hint; default config content. | First run and second run outputs; the generated `config.yml`. |
| `gen` | Writes one entry file to `.changelogs/` from flags, prompting only at a terminal. | Flags table; author resolution order (`--author` → `default_author` → `GIT_AUTHOR_NAME` → `git config user.name` → prompt); `require_author`; issue detection from branch (`<prefix>/123-…` → `#123`, `<prefix>/GH-123…` and `<prefix>/GL-123…` → `#123`, `<prefix>/PROJ-101…` → `PROJ-101`; first path segment only); `--bump` defaults from the type when `--title` and `--type` are given; filename `<timestamp>-<issue>-<slug>.yml`, slug capped at 40 characters; no-terminal errors. | `Created …` lines; the three missing-flag errors; `--author` error under `require_author`. |
| `list` | Prints every pending entry with its type, bump, heading, title, author, and issue reference. | Text columns (title truncated at 40 characters); JSON `{entries}`; fails on an unreadable entry file. | Text table; JSON; unreadable-entry error. |
| `status` | Summarises pending entries by type and shows the next version. | Text with and without pending entries; JSON `{pending, by_type, bump, current_version, next_version}`; `null` meanings; exits 0 with nothing pending. | 3-entry text and JSON; empty text and JSON. |
| `version` | Prints the next version and nothing else, for scripts and CI. | Exact output; exits 1 with nothing pending; JSON `{current_version, next_version, bump}`. | `2.0.0`; JSON; `Error: No unreleased entries found in .changelogs`. |
| `check` | Validates every pending entry and, with `--base`, requires an entry for changes to `entry_required.paths`. | Problem codes table; entry requirement statuses; exit codes 0/1/2; JSON shape; `--allow-missing` requires `--base`; git 2.22+. | All `check` captures in [Snippets 6.5](06-snippets.md#65-error-message-examples). |
| `agents` | Prints this project's changelog instructions as Markdown for `AGENTS.md`, `CLAUDE.md`, or a Cursor rule. | Built only from `config.yml` and flags; `--command` and `--base`; writes stdout only; never edits a file; output without `entry_required`. | Default output; `--command "cargo run --"` example. Do not use `npx logcraft` as an example: bare `npx logcraft` names an unrelated package on npm (use `pnpm exec logcraft` inside a project or `npx logcraft-cli` one-shot). |
| `bundle` | Prepends one release section to the changelog file, writes the next version into every version file, and deletes the bundled entries. | Version resolution; `[VERSION]` argument rules; `--dry-run`, `--keep`, `--format json` (writes nothing); `commit: true`; file heading injection; what is never rewritten. | Dry run; real run; JSON; prerelease error; no-entries error. |

### `/docs/reference/config`

- **H1**: Configuration
- **Type**: Reference · **Persona**: SOLO, WS
- **Lead**: logcraft reads `.changelogs/config.yml`; every key is optional, and an empty or missing file uses the defaults.
- **Source of truth**: `schemas/config.schema.json` (generated key table), `src/config.rs`, `README.md` (Configuration).
- **Outline**: H2 per key, in this order: `version_files`, `current_version`, `changelog_path`, `entry_required`, `type_definitions`, `default_author`, `require_author`, `commit`. Then H2 Deprecated keys (`unreleased_dir`, `type_definitions.*.omit`), H2 Full example, H2 `config.yaml` is not read.
- **Each key section**: type, default, one-sentence effect, rules, example.
- **Key points**: `config.yaml` is flagged (`misnamed_config`) and fails `bundle`, `version`, `status`, `list`; unknown keys are ignored at run time but rejected by the schema; paths are CWD-relative, no absolute paths, no `..`.
- **Examples**: this repository's own `.changelogs/config.yml` as the full example (dogfooding).
- **Next**: Entry file format.

### `/docs/reference/entry-file`

- **H1**: Entry file format
- **Type**: Reference · **Persona**: AGENT
- **Lead**: An entry is a YAML file in `.changelogs/` ending in `.yml` or `.yaml`, with `title`, `type`, and `bump` required and `author` and `issue_ref` optional.
- **Source of truth**: `schemas/entry.schema.json` (generated table), `src/entry.rs`, ADR-016.
- **Outline**: H2 Fields (generated table), H2 File names (`gen` naming; any name works if hand-written; hidden files and `config.yml`/`config.yaml` are not entries), H2 How an entry renders (`- <title> (<issue_ref>) (<author>)`, parts omitted when absent), H2 Validation (link to `check` problem codes), H2 Unreadable files fail the command.
- **Examples**: a minimal hand-written entry (three keys); a full `gen` entry with modeline; its rendered line.
- **Next**: JSON output.

### `/docs/reference/version-files`

- **H1**: Supported version files
- **Type**: Reference · **Persona**: SOLO, WS
- **Lead**: logcraft reads and writes the version in `package.json`, `Cargo.toml`, `Cargo.lock`, `pyproject.toml`, and MSBuild project and props files; anything else is an error.
- **Source of truth**: `src/version_file/`, ADR-008/009/011/012/018, `README.md` version table.
- **Outline**: H2 Supported files (table: path pattern, field, notes), H2 Version format (`X.Y.Z`; `X.Y.Z.B` only when every file is MSBuild; one leading `v` accepted on input), H2 Rejected on purpose (table: case, error), H2 What is preserved.
- **Next**: Configuration.

### `/docs/reference/json-output`

- **H1**: JSON output
- **Type**: Reference · **Persona**: AGENT
- **Lead**: `list`, `status`, `version`, `check`, and `bundle` print one JSON object with `--format json`, or nothing when the command fails; field names are a stable contract.
- **Source of truth**: ADR-013 rule 2, ADR-014 JSON, `src/format.rs`, `README.md` (JSON output). Generated: example payloads from captures.
- **Outline**: H2 The contract (stdout is one object or empty; errors on stderr; `check` prints its report on exit 1; adding a field is compatible, renaming/removing/changing a type is `breaking`), H2 The entry object (`file`, `title`, `type`, `bump`, `heading`, `author`, `issue_ref`; `author` and `issue_ref` always present, string or `null`), H2 per command with shape table and captured example, H2 `null` versus error (the `status` rules).
- **Next**: Exit codes and errors.

### `/docs/reference/exit-codes`

- **H1**: Exit codes and errors
- **Type**: Reference · **Persona**: AGENT
- **Lead**: Every command exits 0 on success, 1 on an error you fix in the repository, and 2 on a usage error or a missing flag; `check` also uses 2 when it could not check.
- **Source of truth**: `src/error.rs` (`exit_code`), SAD `main.rs`, ADR-014 exit codes, `npm/launcher/logcraft.js`, ADR-022.
- **Outline**: H2 Summary table (including row for 127 from the npm launcher), H2 `check` exit codes (0/1/2 with causes), H2 Missing flags (exit 2, message format), H2 Common errors (table: message, cause, fix), H2 `check` problem codes (`unparseable`, `misnamed_config`, `empty_title`, `missing_author`, `unknown_type`, `bump_below_default`), H2 The npm launcher (exit 127 comes only from the npm launcher, never `logcraft` itself; 128 + signal number when killed by a signal, or 128 when Node cannot name the signal; the three `logcraft-cli:` stderr messages with control characters and line breaks escaped; `LOGCRAFT_BINARY` path override).
- **Examples**: every capture in [Snippets 6.5](06-snippets.md#65-error-message-examples).
- **Next**: Use logcraft from a coding agent.

### `/docs/reference/glossary`

- **H1**: Glossary
- **Type**: Reference · **Persona**: ALL
- **Lead**: Definitions of the terms used in logcraft's documentation and CLI output.
- **Source of truth**: `docs/glossary.md`, rendered. Generated. Each term is an H3 so it has an anchor; relative links to ADRs are rewritten to GitHub URLs.
- **Next**: How logcraft works.

---

## Concepts

### `/docs/concepts/how-it-works`

- **H1**: How logcraft works
- **Type**: Explanation · **Persona**: ALL
- **Lead**: Every change adds an entry file, so no two authors edit the same bytes; at release, logcraft takes the highest bump among the pending entries, renders one section, prepends it to the changelog, writes the version, and deletes the entries.
- **Source of truth**: SAD (Overview, Data Flow), ADR-001, ADR-002, ADR-007, ADR-008.
- **Outline**: H2 The entry directory, H2 Bump resolution (max of patch < minor < major), H2 Rendering (grouping, order, headings), H2 Prepending (file heading, preamble, older releases untouched), H2 Version files (read first, write all), H2 What is deleted and why (no archive; git history is the record), H2 What logcraft touches (write surface; no network; git as optional subprocess).
- **Examples**: a small diagram in text: `.changelogs/*.yml → bundle → CHANGELOG.md + package.json`; the 3-entry session showing `1.4.2 → 2.0.0`.
- **Next**: Why entries and not commit messages.

### `/docs/concepts/entries-not-commits`

- **H1**: Why entries and not commit messages
- **Type**: Explanation · **Persona**: SOLO, REV
- **Lead**: A commit message is written for the people who maintain the code; a changelog is written for the people who use it, so logcraft asks for a separate, deliberate entry instead of deriving one from commits.
- **Source of truth**: PRD Non-Goals, ADR-001, ADR-013 (Option 3 rejected).
- **Outline**: H2 Two audiences, H2 What squash and rebase do to commit-derived changelogs, H2 Why agent-written commits widen the gap, H2 Why logcraft does not write the entry (no LLM, no network; the author has the best context), H2 The cost: one more file per change, and how `check` keeps it from being forgotten.
- **Key points**: fair to Conventional Commits tools; link to `/why`.
- **Next**: Designed for callers without a terminal.

### `/docs/concepts/built-for-agents`

- **H1**: Designed for callers without a terminal
- **Type**: Explanation · **Persona**: AGENT, REV
- **Lead**: logcraft treats coding agents, CI, and scripts as first-class callers: no command waits for input without a terminal, read commands speak JSON, and the rule for which changes need an entry lives in config and is enforced by `check`.
- **Source of truth**: ADR-013, PRD Goals 5–6, `docs/personas.md` (coding agent).
- **Outline**: H2 Four rules every command follows (ADR-013 rules 1–3 plus committed docs), H2 Why not an MCP server (the CLI is the agent interface; a second surface would be a second contract), H2 Why policy is config and not prose, H2 What the reviewer still owns.
- **Next**: Use logcraft from a coding agent.

### `/docs/concepts/monorepos`

- **H1**: Monorepos and workspaces
- **Type**: Explanation · **Persona**: WS
- **Lead**: One `.changelogs/` directory produces one version and one changelog file; logcraft does not yet version several packages independently from one command, and [#68](https://github.com/mekanics/logcraft/issues/68) tracks whether it will.
- **Source of truth**: PRD (Non-Goals, Open Questions), `docs/personas.md` (workspace maintainer), ADR-006, ADR-018.
- **Outline**:
  - H2 What works today
    - H3 One changelog in a subdirectory — `changelog_path: apps/web/CHANGELOG.md`.
    - H3 One version for a Cargo workspace — list the root `Cargo.toml` and `Cargo.lock`; inheriting members follow the root, and their lock entries are updated (#70).
    - H3 One logcraft project per package — every path resolves from the current directory, so each package directory can hold its own `.changelogs/`; you run logcraft from each one. Say plainly this is N commands at release.
  - H2 What does not work — one root command that versions each package independently; one entry that names several packages.
  - H2 Follow the decision — #68; the PRD Open Question.
- **Key points**: no promises, no dates; link changesets and changie on `/why` for teams that need this today.
- **Next**: Write the version into your manifests.

### `/docs/concepts/decisions`

- **H1**: Design decisions
- **Type**: Explanation (index) · **Persona**: ALL
- **Lead**: Every design decision in logcraft is recorded as an ADR in the repository; this page lists them with one line each.
- **Source of truth**: `docs/adr/` (generated list: number, title, status, one-line summary from the ADR's Decision section).
- **Outline**: H2 Accepted decisions (table, links to GitHub), H2 Superseded (ADR-004 → ADR-008).
- **Next**: Back to the docs home.
