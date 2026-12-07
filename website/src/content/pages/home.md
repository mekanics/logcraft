---
# Home. Copy: docs/website/content-book/03-marketing-pages.md, 3.1. Paste, never paraphrase.
# Terminal and file blocks are captured output (content book 9.4); re-capture each release.
# `{version}` is filled from Cargo.toml at build time.
title: logcraft — changelog entries that never conflict
description: One YAML file per change, so parallel pull requests from people and coding agents never conflict. CI checks it; bundle writes CHANGELOG.md and the version.
ogTitle: "logcraft: one file per change, no changelog conflicts"
h1: One file per change. No changelog conflicts.
hero:
  eyebrow:
    - "v{version}"
    - MIT
    - one binary for Linux, macOS, and Windows
  highlight: No changelog conflicts.
  lede: >-
    logcraft is a command-line tool for repositories where many people and coding
    agents open pull requests at once. Each change adds its own small YAML entry.
    CI checks that the entry is there. At release, one command writes the
    `CHANGELOG.md` section and the next version.
  primary: { label: Install logcraft, href: /docs/install }
  secondary: { label: Try the quickstart, href: /docs/quickstart }
  source: { label: View the source on GitHub, href: "https://github.com/mekanics/logcraft" }
  caption: Real output from logcraft {version}.
  terminal:
    session: |
      $ logcraft check --base main
      These changes need a changelog entry and none was added:
        src/index.js
      Add one with: logcraft gen --title "<what changed for users>" --type <feat|fix|breaking|chore|docs>
      Or add a `Changelog: skip` trailer to a commit in the range.
      FAILED: 1 problem(s)
      Error: check failed: 1 problem(s)

      $ logcraft gen --title "Greet users by name" --type feat
      Created .changelogs/20261207140529-1-greet-users-by-name.yml

      $ logcraft check --base main
      Entry requirement satisfied.
      OK: 1 entries checked

      $ logcraft bundle
      Updated CHANGELOG.md
      Updated package.json
      Deleted 1 entry file(s) from .changelogs/

problem:
  label: the problem
  title: "`CHANGELOG.md` is the one file every pull request edits"
  body: |
    Two pull requests that each add a line under `## Unreleased` conflict, every
    time. That is not bad luck; it is how a shared file works. With one person,
    it is an occasional rebase. With five coding agents opening pull requests from
    five worktrees, it is every rebase.

    The usual fixes move the problem. Generating the changelog from commit
    messages writes it for the wrong audience: a commit log says what the code
    did, a changelog says what changed for the people who use it. Writing it by
    hand at release time means someone reconstructs every change from memory.

    logcraft takes the shared file out of the pull request. Each change carries
    its own note, written by whoever made the change and approved in review.

how:
  label: how it works
  title: Write an entry, check it, bundle it
  steps:
    - title: 1. Each change adds an entry.
      body: |
        `logcraft gen` writes one YAML file under its own name in `.changelogs/`. The
        issue reference comes from the branch name and the author from git, so the
        title and the type are all you type. Ten pull requests add ten files and never
        touch the same bytes.
      blocks:
        - terminal: |
            $ logcraft gen --title "Add dark mode to the dashboard" --type feat
            Created .changelogs/20261207140124-123-add-dark-mode-to-the-dashboard.yml
          branch: feat/123-dark-mode
        - file: .changelogs/20261207140124-123-add-dark-mode-to-the-dashboard.yml
          lang: yaml
          code: |
            title: Add dark mode to the dashboard
            type: feat
            bump: minor
            author: Dana Reyes
            issue_ref: '#123'
          note: Branch `feat/123-dark-mode`, so the issue reference is `#123`. The first line of the real file links its JSON Schema; it is omitted here.
          copy: false
    - title: 2. CI checks that the entry is there and valid.
      body: |
        You list the paths that need an entry in `.changelogs/config.yml`.
        `logcraft check` fails a pull request that changes them without adding one,
        and prints the command that fixes it. It also fails an entry with an empty
        title, an unknown type, or a bump lower than its type allows.
      blocks:
        - file: .changelogs/config.yml
          lang: yaml
          code: |
            version_files: [package.json]
            entry_required:
              paths: ['src/**', 'package.json']
        - terminal: |
            $ logcraft check --base main
            Entry requirement satisfied.
            OK: 1 entries checked
          branch: feat/123-dark-mode
    - title: 3. One command at release.
      body: |
        `logcraft bundle` reads every pending entry, takes the highest bump (here a
        breaking change, so `1.4.2` becomes `2.0.0`), prepends one section to
        `CHANGELOG.md`, writes the version into `package.json`, and deletes the
        entries. `--dry-run` shows all of it first and writes nothing.
      blocks:
        - terminal: |
            $ logcraft bundle --dry-run
            # Changelog

            ## [2.0.0] - 2026-12-07

            ### Breaking Changes
            - Require Node.js 20 or newer (PROJ-101) (coding-agent)

            ### Features
            - Add dark mode to the dashboard (#123) (Dana Reyes)

            ### Fixes
            - Fix the login redirect loop after a session expires (#124) (Sam Okafor)

            [dry-run] Would update package.json to 2.0.0

            [dry-run] Would delete 3 entry file(s):
              .changelogs/20261207140124-123-add-dark-mode-to-the-dashboard.yml
              .changelogs/20261207140124-124-fix-the-login-redirect-loop-after-a-sess.yml
              .changelogs/20261207140124-PROJ-101-require-node-js-20-or-newer.yml

            [dry-run] No files were changed.
          branch: main
  link: { label: Walk through it in the quickstart, href: /docs/quickstart }

agents:
  label: coding agents
  title: Built for agents that cannot answer a prompt
  body: |
    A coding agent in a worktree has no terminal. A tool that stops to ask a
    question either hangs or fails with an error that names nothing. logcraft
    never prompts without a terminal. It collects every missing flag, names them
    all, and exits 2:
  error: |
    $ logcraft gen --title "Add CSV export"
    Error: missing --type (stdin is not a terminal, so logcraft cannot prompt). Re-run with --type feat|fix|breaking|chore|docs.
  points:
    - lead: JSON on every read command.
      text: >-
        `list`, `status`, `version`, `check`, and
        `bundle` take `--format json`. The output is one JSON object or nothing,
        and the field names are a documented contract.
    - lead: The rules come from your config, not from prose.
      text: >-
        `logcraft agents`
        prints your project's changelog instructions as Markdown for `AGENTS.md`,
        `CLAUDE.md`, or a Cursor rule, built from `.changelogs/config.yml`.
    - lead: logcraft checks what the agent wrote. It never writes it.
      text: >-
        No language
        model, no network access, no diff summaries. The agent that made the change
        writes the entry; a person approves it in review.
  json: |
    $ logcraft status --format json
    {
      "pending": 3,
      "by_type": {
        "breaking": 1,
        "feat": 1,
        "fix": 1
      },
      "bump": "major",
      "current_version": "1.4.2",
      "next_version": "2.0.0"
    }
  link: { label: Read the coding agents guide, href: /docs/guides/coding-agents }

reviewers:
  label: reviewers
  title: Review one line, not the whole diff
  body: |
    The entry is the one line in a pull request that says what changed for users.
    It is a YAML file in the diff, so you read it, and comment on it, like any
    other change.

    CI decides whether an entry is present and well formed, so review is left with
    the judgment calls a machine cannot make: is the wording right, and is this
    really a `fix` and not a `breaking` change? `logcraft check` already fails a
    `breaking` entry filed as a `patch`.

    A change that needs no entry says so in git, with a `Changelog: skip` trailer
    on a commit. The decision is in the history, next to the change, on any
    forge.
  link: { label: How to review entries, href: /docs/guides/review-pull-requests }

versions:
  label: versions
  title: The next version, written into your manifests
  body: |
    The bump comes from the entries: the highest one wins. `logcraft version`
    prints the result alone, for scripts and CI expressions, and changes nothing.
    `logcraft bundle` writes it into every version file you list. Comments, key
    order, and indentation are kept, and a dependency's version is never mistaken
    for yours.
  table: |
    | Version file | Field logcraft writes |
    | --- | --- |
    | `package.json` | top-level `version` |
    | `Cargo.toml` | `package.version` and `workspace.package.version`, updated together |
    | `Cargo.lock` | the `[[package]]` entries of your own crates |
    | `pyproject.toml` | `project.version` and `tool.poetry.version` |
    | `*.csproj`, `*.fsproj`, `*.vbproj`, `Directory.Build.props` | `<Version>` and/or `<VersionPrefix>` |
  note: |
    No version file? Set `current_version` in the
    config and logcraft computes the next version without writing a manifest.
    logcraft does not tag, push, or publish; those stay in your release process.

proof:
  label: proof
  title: logcraft releases itself with logcraft
  body: |
    Every change to logcraft ships with an entry in `.changelogs/`, CI runs
    `logcraft check` on every pull request, and `logcraft bundle` wrote each
    release section of its `CHANGELOG.md`. Read them in the repository.
  links:
    - { label: The changelog, href: /changelog/ }
    - { label: The pending entries on GitHub, href: "https://github.com/mekanics/logcraft/tree/main/.changelogs" }

install:
  label: install
  title: Install
  archive:
    body: |
      No Rust toolchain? logcraft is one binary with no runtime. Download the
      archive for your platform from the latest GitHub Release, check it, and put
      `logcraft` on your `PATH`. Linux x86_64:
    code: |
      curl -fsSLO https://github.com/mekanics/logcraft/releases/latest/download/logcraft-x86_64-unknown-linux-musl.tar.gz
      curl -fsSLO https://github.com/mekanics/logcraft/releases/latest/download/logcraft-x86_64-unknown-linux-musl.tar.gz.sha256
      sha256sum -c logcraft-x86_64-unknown-linux-musl.tar.gz.sha256
      tar -xzf logcraft-x86_64-unknown-linux-musl.tar.gz
      sudo mv logcraft-x86_64-unknown-linux-musl/logcraft /usr/local/bin/
  source:
    body: "With Cargo, install it from crates.io. `cargo install` compiles it and needs Rust 1.98 or newer; `cargo binstall` downloads the release archive instead:"
    code: |
      cargo install logcraft --locked
      # or, prebuilt:
      cargo binstall logcraft
  link: { label: Every install option, including macOS, Windows, and ARM, href: /docs/install }

faq:
  label: questions
  title: Questions
  items:
    - q: Does logcraft write changelog entries for me?
      a: |
        No. The author of a change, a person or a coding agent, writes the entry, and
        a person approves it in review. logcraft has no language model and makes no
        network calls. It fills in what it can know for certain: the issue reference
        from the branch name and the author from git.
    - q: Does logcraft read my commit messages?
      a: |
        No. Entries are written on purpose, for the people who read the changelog.
        The one thing logcraft reads from a commit message is the `Changelog: skip`
        trailer, which skips the entry requirement for a change that needs no entry.
    - q: Which languages does it work with?
      a: |
        Any. Entries and the changelog are language-neutral. logcraft can write the
        version into `package.json`, `Cargo.toml` and `Cargo.lock`, `pyproject.toml`,
        and MSBuild project files. For anything else, set `current_version` in the config and
        update your manifest yourself.
    - q: Can I keep my existing `CHANGELOG.md`?
      a: |
        Yes. `bundle` adds each release after the `# Changelog` heading and any text
        before the first `##`, and never rewrites older releases. Before your first
        bundle, move the lines under `## [Unreleased]` into entries and delete that
        heading.
      link: { label: Add logcraft to an existing project, href: /docs/guides/add-to-an-existing-project }
    - q: Does it work in a monorepo?
      a: |
        Partly. One `.changelogs/` directory produces one version and one changelog
        file. A Cargo workspace that shares one version works: list the root
        `Cargo.toml` and `Cargo.lock`. Versioning several
        packages independently from one command is not supported; [#68](https://github.com/mekanics/logcraft/issues/68) tracks it.
      link: { label: Monorepos and workspaces, href: /docs/concepts/monorepos }
    - q: Does logcraft tag, push, or publish?
      a: |
        No. `bundle` writes the changelog and your version files and deletes the
        entries it bundled. With `commit: true` in the config, it also makes one git
        commit, `chore: release <version>`. Tagging, pushing, and publishing stay in
        your release process.
    - q: Does it support prereleases like `1.0.0-rc.1`?
      a: |
        No. Versions are `X.Y.Z` (plus a fourth build number for MSBuild projects).
        `bundle 1.0.0-rc.1` is an error and writes nothing.
    - q: What happens to the entry files after a release?
      a: |
        `bundle` deletes them. `CHANGELOG.md` and git history are the record. Pass
        `--keep` to leave them in place.
    - q: What does it cost?
      a: |
        Nothing. logcraft is MIT-licensed.
    - q: How is it different from changesets, release-please, git-cliff, towncrier, or changie?
      a: |
        Short version: logcraft is a single binary for
        any language, and its `check` command enforces which changes need an entry,
        with a git-native opt-out and JSON output that agents can act on. If you
        publish many npm packages from one repository, changesets fits better; if your
        commits already follow Conventional Commits and you want the changelog derived
        from them, release-please or git-cliff fit better.
      link: { label: Why logcraft, href: /why }

cta:
  title: Add an entry to your next pull request
  body: |
    Install logcraft, run `logcraft init`, and the next change carries its own
    changelog line.
  button: { label: Try the quickstart, href: /docs/quickstart }
---
