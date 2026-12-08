---
# Why logcraft. Copy: docs/website/content-book/03-marketing-pages.md, 3.2. Paste, never paraphrase.
# Competitor facts were checked on 2026-12-07 (content book 10.2). Re-check every row before each edit.
title: Why logcraft — vs changesets, release-please, and more
description: How logcraft compares with changesets, release-please, git-cliff, towncrier, and changie, and when each of them is the better choice.
h1: Why logcraft
lede: |
  logcraft is for repositories where many authors, people and coding agents,
  change code in parallel and every change should carry its own user-facing
  note. It is not the right tool for every project. This page says where it
  fits, and where another tool fits better.
sections:
  - id: built-around
    label: built around
    title: What logcraft is built around
    body: |
      1. **One file per change.** Entries never conflict, however many pull
         requests are open.
      2. **The tool decides whether a change needs an entry.** Paths that need one
         are config; `logcraft check` enforces them in CI and git hooks. The
         opt-out is a `Changelog: skip` commit trailer, so it lives in git and works
         on any forge.
      3. **Every command works without a terminal.** A missing input is an error
         that names the flag; nothing waits for an answer. Read commands have
         `--format json`.
      4. **Nothing is guessed.** The bump is the highest bump among the entries.
         Version fields are found by their position in the file, not by pattern.
         A file logcraft cannot read stops the command instead of being skipped.
      5. **One binary, no runtime, no network.** It runs the same in CI, a git
         hook, and a throwaway sandbox.
  - id: does-not-do
    label: does not do
    title: What logcraft does not do
    body: |
      - It does not write entries, read commit messages, or call a language model.
      - It does not tag, push, publish packages, or create GitHub Releases.
      - It does not version several packages independently from one command
        ([#68](https://github.com/mekanics/logcraft/issues/68)).
      - It does not release prerelease versions yet ([#137](https://github.com/mekanics/logcraft/issues/137)).
        It reads a current version such as `1.0.0-rc.1` and releases `1.0.0` from it.
      - It is not on Homebrew, npm, or PyPI yet
        ([#46](https://github.com/mekanics/logcraft/issues/46),
        [#60](https://github.com/mekanics/logcraft/issues/60),
        [#61](https://github.com/mekanics/logcraft/issues/61)). Install it from
        crates.io with `cargo install` or `cargo binstall`, or from a GitHub
        Release.
  - id: compared
    label: compared
    title: Compared with other tools
    body: |
      | | logcraft | [changesets](https://changesets.dev) | [release-please](https://github.com/googleapis/release-please) | [git-cliff](https://git-cliff.org) | [towncrier](https://towncrier.readthedocs.io) | [changie](https://changie.dev) |
      | --- | --- | --- | --- | --- | --- | --- |
      | **Source of changelog lines** | One YAML entry file per change | One Markdown file per change (YAML front matter) | Conventional Commit messages | Git history (Conventional Commits or regex parsers) | One news fragment file per change | One YAML file per change |
      | **Where the bump comes from** | Each entry declares one; the highest wins | Each changeset declares one per package | Commit prefixes (`fix:`, `feat:`, `!`) | Commit prefixes, with `--bump` | You supply the version | Each kind's `auto` setting, with `batch auto` |
      | **Writes the version into manifests** | Yes: `package.json`, `Cargo.toml` and `Cargo.lock`, `pyproject.toml`, MSBuild | Yes: `package.json` of each package | Yes, per release type | Prints the next version (`--bumped-version`) | No | Yes, through regex `replacements` |
      | **Fails CI when a change has no entry** | `check --base`, with path rules in config | `status --since` | Not applicable (no entry files) | Not applicable | `check` (compares with `origin/main` by default) | No such command in its CLI reference |
      | **Opt-out for a change** | `Changelog: skip` commit trailer, or `--allow-missing` | `add --empty` | Not applicable | Not applicable | — | Not applicable |
      | **Without a terminal** | Never prompts; exits 2 naming each missing flag | `add` is interactive | Runs as a GitHub Action or CLI | Non-interactive | `create --content`; `build --yes` | `new` never prompts when `CI=true` or `--interactive=false` |
      | **JSON output** | `list`, `status`, `version`, `check`, `bundle` | — | — | `--context` prints the changelog context | — | — |
      | **Multiple packages in one repo** | No ([#68](https://github.com/mekanics/logcraft/issues/68)) | Yes, its main focus | Yes, manifest config | Path filters (`--include-path`) | — | Yes, `projects` |
      | **Tags, releases, publishing** | No | Publishes to npm and tags | Tags and creates GitHub Releases | No such flag in its CLI reference | — | — |
      | **Runtime** | Single binary | Node.js | Node.js (GitHub Action or CLI) | Single binary | Python | Single binary |
  - id: something-else
    label: something else
    title: When to choose something else
    body: |
      - **You publish many npm packages from one repository**, each with its own
        version: use [changesets](https://changesets.dev). Multi-package
        versioning is its main focus, and logcraft does not do it.
      - **Your team already writes Conventional Commits and wants no extra file
        per change**: use [release-please](https://github.com/googleapis/release-please)
        if you want a release pull request and GitHub Releases, or
        [git-cliff](https://git-cliff.org) if you want the changelog generated from
        history with your own template.
      - **Your Python project already uses towncrier**: keep
        [towncrier](https://towncrier.readthedocs.io). It is mature, its `check`
        command already fails a change with no fragment, and switching buys you
        little.
      - **You need several projects in one repository, custom templates, or
        install through Homebrew, npm, or a GitHub Action today**: look at
        [changie](https://changie.dev). It is the closest tool to logcraft in
        design.
  - id: fits
    label: when it fits
    title: When logcraft fits
    body: |
      - Several authors, including coding agents, open pull requests at the same
        time, and you want each one to carry its own changelog line.
      - You want CI, not a reviewer, to catch a change that is missing its entry,
        and you want the rule in config rather than in `AGENTS.md` prose.
      - Your agents run without a terminal and need exact errors and JSON.
      - You publish one version per repository, from `package.json`, `Cargo.toml`,
        `pyproject.toml`, or an MSBuild project.
cta: { label: Try the quickstart, href: /docs/quickstart }
---
