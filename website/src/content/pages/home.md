---
# Home. Copy: docs/website/content-book/03-marketing-pages.md, 3.1. Paste, never paraphrase.
# Terminal and file blocks are captured output (content book 9.4); re-capture each release.
# `{version}` is filled from Cargo.toml at build time.
title: logcraft — changelog entries that never conflict
description: One YAML file per change, so parallel pull requests from people and coding agents never conflict. CI checks it; bundle writes CHANGELOG.md and the version.
ogTitle: "logcraft: one file per change, no changelog conflicts"
h1: Five agents. Five pull requests. Zero CHANGELOG.md conflicts.
hero:
  eyebrow:
    - single binary
    - no network calls
    - MIT
  highlight: Zero CHANGELOG.md conflicts.
  lede: >-
    Each pull request carries its changelog line in its own small file, so
    parallel pull requests from people and coding agents never conflict. CI fails
    a pull request that forgot its line. At release, one command writes
    `CHANGELOG.md` and the next version.
  install:
    label: Install logcraft
    tabs:
      - id: cargo
        label: cargo
        code: cargo install logcraft --locked
        note: Builds from crates.io. Needs Rust 1.98 or newer.
      - id: binstall
        label: cargo binstall
        code: cargo binstall logcraft
        note: Downloads the prebuilt binary. Needs cargo-binstall.
      - id: binary
        label: prebuilt binary
        link: { label: Download it from the latest GitHub Release, href: "https://github.com/mekanics/logcraft/releases/latest" }
        note: One file, no runtime. Linux, macOS, and Windows, on x86_64 and ARM.
    more: { label: All install options, href: /docs/install }
  agent:
    label: Set it up with your agent
    copied: Copied. Paste it into your coding agent.
    reveal: Read the prompt
    prompt: |
      Set up logcraft in this repository. Read {site}llms.txt first.
      1. If `logcraft --version` fails, install it with `cargo install logcraft --locked`.
      2. Run `logcraft init`. In `.changelogs/config.yml`, set `version_files` to the files that hold this project's version, and `entry_required.paths` to the paths whose changes need a changelog entry.
      3. If `CHANGELOG.md` has a `## [Unreleased]` section, turn each line into an entry with `logcraft gen --title "<line>" --type <feat|fix|breaking|chore|docs>`, then delete that heading. Follow {site}docs/guides/add-to-an-existing-project/.
      4. Add `logcraft check --base` to CI as {site}docs/guides/enforce-in-ci/ shows.
      5. Run `logcraft agents >> AGENTS.md`.
      6. Run `logcraft check --base origin/main`, then open a pull request with these changes.
  secondary: { label: Try the quickstart, href: /docs/quickstart }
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
    Two pull requests that each add a line under `## [Unreleased]` conflict, every
    time. With one person, it is an occasional rebase. With five coding agents
    opening pull requests from five worktrees, it is every rebase.
  before:
    title: "Today: one shared file"
    session: |
      $ git merge --no-stat fix/124-login-redirect
      Auto-merging CHANGELOG.md
      CONFLICT (content): Merge conflict in CHANGELOG.md
      Automatic merge failed; fix conflicts and then commit the result.

      $ cat CHANGELOG.md
      # Changelog

      ## [Unreleased]
      <<<<<<< HEAD
      - Add dark mode to the dashboard
      =======
      - Fix the login redirect loop after a session expires
      >>>>>>> fix/124-login-redirect

      ## [1.4.2] - 2026-11-30
      - Fix the CSV export header
  after:
    title: "With logcraft: one file per change"
    session: |
      $ git merge --no-stat fix/124-login-redirect
      Merge made by the 'ort' strategy.

      $ ls .changelogs/
      20261208105548-123-add-dark-mode-to-the-dashboard.yml
      20261208105548-124-fix-the-login-redirect-loop-after-a-sess.yml
      config.yml
  note: |
    Generating the changelog from commit messages moves the problem: a commit log
    says what the code did, a changelog says what changed for the people who use
    it. logcraft takes the shared file out of the pull request instead. Each change
    carries its own note, written by whoever made the change and approved in review.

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

alternatives:
  label: alternatives
  title: When another tool fits better
  body: |
    logcraft is not the right tool for every repository. In one line each:
  rows:
    - when: You publish many npm packages from one repository, each with its own version.
      use: "Use [changesets](https://changesets.dev)."
    - when: Your commits already follow Conventional Commits, and you want no extra file per change.
      use: "Use [release-please](https://github.com/googleapis/release-please) or [git-cliff](https://git-cliff.org)."
    - when: Your Python project already uses towncrier.
      use: "Keep [towncrier](https://towncrier.readthedocs.io)."
    - when: Many people and coding agents change one repository in parallel, it has one version, and CI should name the missing entry.
      use: Use logcraft.
      self: true
  link: { label: Compare all six tools, href: /why }

agents:
  label: coding agents
  title: Built for agents that cannot answer a prompt
  body: |
    A coding agent in a worktree has no terminal. A tool that stops to ask a
    question either hangs or fails with an error that names nothing. logcraft
    never prompts without a terminal. It collects every missing flag, names them
    all, and exits 2.
  error: |
    $ logcraft gen
    Error: missing --title, --type (stdin is not a terminal, so logcraft cannot prompt). Re-run with --title "<TITLE>" --type feat|fix|breaking|chore|docs.

    $ echo $?
    2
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
    - { label: Every entry ever added, in git history, href: "https://github.com/mekanics/logcraft/commits/main/.changelogs" }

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
    - q: What makes logcraft different from changesets, release-please, git-cliff, towncrier, or changie?
      a: |
        logcraft decides which changes need an entry. The paths are rules in
        `.changelogs/config.yml`, `logcraft check` enforces them in CI, and the
        opt-out is a `Changelog: skip` commit trailer, so it lives in git on any
        forge. It is one binary for any language, never prompts without a terminal,
        and prints JSON that agents can act on.
      link: { label: Why logcraft, href: /why }
    - q: Can I keep my existing `CHANGELOG.md`?
      a: |
        Yes. `bundle` adds each release after the `# Changelog` heading and any text
        before the first `##`, and never rewrites older releases. Before your first
        bundle, move the lines under `## [Unreleased]` into entries and delete that
        heading.
      link: { label: Add logcraft to an existing project, href: /docs/guides/add-to-an-existing-project }
    - q: Is it safe to run in a coding agent's sandbox?
      a: |
        Yes. logcraft makes no network calls and has no language model. It reads one
        thing from commit messages, the `Changelog: skip` trailer, and it never tags,
        pushes, or publishes. The author of a change, a person or a coding agent,
        writes the entry, and a person approves it in review. `bundle` writes the
        changelog and your version files; with `commit: true` in the config, it also
        makes one local commit, `chore: release <version>`.
    - q: Which languages does it work with?
      a: |
        Any. Entries and the changelog are language-neutral. logcraft can write the
        version into `package.json`, `Cargo.toml` and `Cargo.lock`, `pyproject.toml`,
        and MSBuild project files. For anything else, set `current_version` in the config and
        update your manifest yourself.
    - q: Does it work in a monorepo?
      a: |
        Partly. One `.changelogs/` directory produces one version and one changelog
        file. A Cargo workspace that shares one version works: list the root
        `Cargo.toml` and `Cargo.lock`. Versioning several
        packages independently from one command is not supported; [#68](https://github.com/mekanics/logcraft/issues/68) tracks it.
      link: { label: Monorepos and workspaces, href: /docs/concepts/monorepos }
    - q: Does it support prereleases like `1.0.0-rc.1`?
      a: |
        Yes. Run `logcraft bundle --pre rc` (or `logcraft version --pre rc` to
        preview) to cut a prerelease, or pass an explicit version such as
        `bundle 1.0.0-rc.1`. Unless `--keep` is passed, a prerelease moves its
        pending entries into `.changelogs/prerelease/` as carried entries, and
        the next plain `logcraft bundle` graduates to the final version, rolls
        up carried plus pending entries, deletes both, and removes
        `.changelogs/prerelease/` if empty. Writing prereleases to
        `pyproject.toml` and MSBuild files is tracked in
        [#138](https://github.com/mekanics/logcraft/issues/138).
    - q: What happens to the entry files after a release?
      a: |
        A final `bundle` deletes them (both pending and carried entries);
        `CHANGELOG.md` and git history are the record. A prerelease `bundle`
        moves pending entries into `.changelogs/prerelease/` so the final
        release can roll them up. Pass `--keep` to leave entry files in place.
    - q: What does it cost?
      a: |
        Nothing. logcraft is MIT-licensed.

cta:
  title: Add an entry to your next pull request
  body: |
    Install logcraft, set it up, and give your agents the rules. The next change
    carries its own changelog line.
  code: |
    cargo install logcraft --locked
    logcraft init
    logcraft agents >> AGENTS.md
  primary: { label: Add logcraft to your project, href: /docs/guides/add-to-an-existing-project }
  secondary: { label: New to logcraft? Try the quickstart in a scratch repository, href: /docs/quickstart }
---
