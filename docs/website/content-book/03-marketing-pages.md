# 3. Marketing pages — final copy

[Back to the index](../content-book.md)

Copy in this chapter is final: paste it as written. Text in `[brackets]` is an
instruction to the builder, not copy. Terminal blocks are verbatim output from
logcraft, captured on 2026-12-07 in a throwaway git repository with the branch
build at `dc663ce`; the released 0.2.0 binary produced identical output for
these sessions. Re-run on 2026-12-07 with the 0.3.0 build: every session on
this page printed the same output. The Home "today / with logcraft" pair and
the `logcraft gen` error with no flags were captured on 2026-12-08 with the
0.3.0 build. Scripts that reproduce every capture are listed in
[Maintenance](09-maintenance.md#94-captured-output).

---

## 3.1 Home

- **URL**: `/`
- **`<title>`**: `logcraft — changelog entries that never conflict`
- **Meta description**: `One YAML file per change, so parallel pull requests from people and coding agents never conflict. CI checks it; bundle writes CHANGELOG.md and the version.` (155 characters)
- **Open Graph title**: `logcraft: one file per change, no changelog conflicts`
- **Primary personas**: SOLO, AGENT, REV

### Section 1 — Hero

[Eyebrow, small text above the headline. No version number: the nav badge
shows it.]

single binary · no network calls · MIT

[H1. The marker highlight is on "Zero CHANGELOG.md conflicts." The H1 scales
with the viewport so `CHANGELOG.md` always fits the hero column.]

# Five agents. Five pull requests. Zero CHANGELOG.md conflicts.

[Subhead]

Each pull request carries its changelog line in its own small file, so
parallel pull requests from people and coding agents never conflict. CI fails
a pull request that forgot its line. At release, one command writes
`CHANGELOG.md` and the next version.

[Install field, labelled "Install logcraft": one tab per way to install. Each
command tab is a dark one-line terminal with a copy button and a note under
it. Without JavaScript all three show, stacked and labelled. When dist's shell
and PowerShell installers ship in a release, a first tab with the one-line
installer replaces `cargo` as the default.]

| Tab | Content | Note under it |
| --- | --- | --- |
| cargo | `cargo install logcraft --locked` | Builds from crates.io. Needs Rust 1.98 or newer. |
| cargo binstall | `cargo binstall logcraft` | Downloads the prebuilt binary. Needs cargo-binstall. |
| prebuilt binary | Link: **Download it from the latest GitHub Release** → `https://github.com/mekanics/logcraft/releases/latest` | One file, no runtime. Linux, macOS, and Windows, on x86_64 and ARM. |

[Under the field, small] **All install options** → `/docs/install`

[Buttons]

- Primary: **Set it up with your agent**. Copies the setup prompt below. The
  screen-reader announcement on success is "Copied. Paste it into your coding
  agent." Hidden without JavaScript.
- Secondary: **Try the quickstart** → `/docs/quickstart`

[Under the buttons, a disclosure: **Read the prompt**. It shows the prompt the
button copies, so a reader sees what they paste. `{site}` is the absolute site
root, filled in at build time.]

```text
Set up logcraft in this repository. Read {site}llms.txt first.
1. If `logcraft --version` fails, install it with `cargo install logcraft --locked`.
2. Run `logcraft init`. In `.changelogs/config.yml`, set `version_files` to the files that hold this project's version, and `entry_required.paths` to the paths whose changes need a changelog entry.
3. If `CHANGELOG.md` has a `## [Unreleased]` section, turn each line into an entry with `logcraft gen --title "<line>" --type <feat|fix|breaking|chore|docs>`, then delete that heading. Follow {site}docs/guides/add-to-an-existing-project/.
4. Add `logcraft check --base` to CI as {site}docs/guides/enforce-in-ci/ shows.
5. Run `logcraft agents >> AGENTS.md`.
6. Run `logcraft check --base origin/main`, then open a pull request with these changes.
```

[Hero visual: the terminal block below, as real text in a `<pre>`, with
`logcraft-quickstart` (the capture directory) in its bar and no copy button (the session ends in `bundle`, which
must not be pasted into a real repository as a script). Caption under it,
small: "Real output from logcraft {version}." No typing animation.
`{version}` is the release version, filled in at build time.]

```console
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
```

### Section 2 — The problem

[H2]

## `CHANGELOG.md` is the one file every pull request edits

Two pull requests that each add a line under `## [Unreleased]` conflict, every
time. With one person, it is an occasional rebase. With five coding agents
opening pull requests from five worktrees, it is every rebase.

[Two columns, each a small mono heading over a terminal on `main` with no copy
button. Both are verbatim from one capture (Maintenance 9.4, "today" and "with
logcraft"): the same two changes, merged once with a shared `CHANGELOG.md` and
once as logcraft entries. The same pair, cut down, is the social card
`og.png` (`pnpm og-image`).]

**Today: one shared file**

```console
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
```

**With logcraft: one file per change**

```console
$ git merge --no-stat fix/124-login-redirect
Merge made by the 'ort' strategy.

$ ls .changelogs/
20261208105548-123-add-dark-mode-to-the-dashboard.yml
20261208105548-124-fix-the-login-redirect-loop-after-a-sess.yml
config.yml
```

[Under the columns]

Generating the changelog from commit messages moves the problem: a commit log
says what the code did, a changelog says what changed for the people who use
it. logcraft takes the shared file out of the pull request instead. Each change
carries its own note, written by whoever made the change and approved in review.

### Section 3 — How it works

[H2]

## Write an entry, check it, bundle it

[Three numbered steps. On wide screens, step text left, terminal right. Each
step's terminal block is verbatim from one session in which three branches
were merged: a feature, a fix, and a breaking change made by a coding agent.]

**1. Each change adds an entry.**

`logcraft gen` writes one YAML file under its own name in `.changelogs/`. The
issue reference comes from the branch name and the author from git, so the
title and the type are all you type. Ten pull requests add ten files and never
touch the same bytes.

```console
$ logcraft gen --title "Add dark mode to the dashboard" --type feat
Created .changelogs/20261207140124-123-add-dark-mode-to-the-dashboard.yml
```

```yaml
# .changelogs/20261207140124-123-add-dark-mode-to-the-dashboard.yml
title: Add dark mode to the dashboard
type: feat
bump: minor
author: Dana Reyes
issue_ref: '#123'
```

[Small print under the YAML: "Branch `feat/123-dark-mode`, so the issue
reference is `#123`. The first line of the real file links its JSON Schema;
it is omitted here."]

**2. CI checks that the entry is there and valid.**

You list the paths that need an entry in `.changelogs/config.yml`.
`logcraft check` fails a pull request that changes them without adding one,
and prints the command that fixes it. It also fails an entry with an empty
title, an unknown type, or a bump lower than its type allows.

```yaml
# .changelogs/config.yml
version_files: [package.json]
entry_required:
  paths: ['src/**', 'package.json']
```

```console
$ logcraft check --base main
Entry requirement satisfied.
OK: 1 entries checked
```

**3. One command at release.**

`logcraft bundle` reads every pending entry, takes the highest bump (here a
breaking change, so `1.4.2` becomes `2.0.0`), prepends one section to
`CHANGELOG.md`, writes the version into `package.json`, and deletes the
entries. `--dry-run` shows all of it first and writes nothing.

```console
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
```

[Link under the steps] **Walk through it in the quickstart** → `/docs/quickstart`

### Section 4 — Alternatives

[H2]

## When another tool fits better

logcraft is not the right tool for every repository. In one line each:

[Four rows: the situation on the left, the tool on the right. The logcraft
row is in marker wash. Same facts as "When to choose something else" on Why
logcraft (3.2).]

| When | Then |
| --- | --- |
| You publish many npm packages from one repository, each with its own version. | Use [changesets](https://changesets.dev). |
| Your commits already follow Conventional Commits, and you want no extra file per change. | Use [release-please](https://github.com/googleapis/release-please) or [git-cliff](https://git-cliff.org). |
| Your Python project already uses towncrier. | Keep [towncrier](https://towncrier.readthedocs.io). |
| Many people and coding agents change one repository in parallel, it has one version, and CI should name the missing entry. | Use logcraft. |

[Link] **Compare all six tools** → `/why`

### Section 5 — Coding agents

[H2]

## Built for agents that cannot answer a prompt

A coding agent in a worktree has no terminal. A tool that stops to ask a
question either hangs or fails with an error that names nothing. logcraft
never prompts without a terminal. It collects every missing flag, names them
all, and exits 2.

```console
$ logcraft gen
Error: missing --title, --type (stdin is not a terminal, so logcraft cannot prompt). Re-run with --title "<TITLE>" --type feat|fix|breaking|chore|docs.

$ echo $?
2
```

[Three short points, as a list with bold lead-ins]

- **JSON on every read command.** `list`, `status`, `version`, `check`, and
  `bundle` take `--format json`. The output is one JSON object or nothing,
  and the field names are a documented contract.
- **The rules come from your config, not from prose.** `logcraft agents`
  prints your project's changelog instructions as Markdown for `AGENTS.md`,
  `CLAUDE.md`, or a Cursor rule, built from `.changelogs/config.yml`.
- **logcraft checks what the agent wrote. It never writes it.** No language
  model, no network access, no diff summaries. The agent that made the change
  writes the entry; a person approves it in review.

```console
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
```

[Link] **Read the coding agents guide** → `/docs/guides/coding-agents`

### Section 6 — Reviewers

[H2]

## Review one line, not the whole diff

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

[Link] **How to review entries** → `/docs/guides/review-pull-requests`

### Section 7 — Your versions, written for you

[H2]

## The next version, written into your manifests

The bump comes from the entries: the highest one wins. `logcraft version`
prints the result alone, for scripts and CI expressions, and changes nothing.
`logcraft bundle` writes it into every version file you list. Comments, key
order, and indentation are kept, and a dependency's version is never mistaken
for yours.

[Table]

| Version file | Field logcraft writes |
| --- | --- |
| `package.json` | top-level `version` |
| `Cargo.toml` | `package.version` and `workspace.package.version`, updated together |
| `Cargo.lock` | the `[[package]]` entries of your own crates |
| `pyproject.toml` | `project.version` and `tool.poetry.version` |
| `*.csproj`, `*.fsproj`, `*.vbproj`, `Directory.Build.props` | `<Version>` and/or `<VersionPrefix>` |

[Small print under the table] No version file? Set `current_version` in the
config and logcraft computes the next version without writing a manifest.
logcraft does not tag, push, or publish; those stay in your release process.

### Section 8 — Proof

[H2]

## logcraft releases itself with logcraft

Every change to logcraft ships with an entry in `.changelogs/`, CI runs
`logcraft check` on every pull request, and `logcraft bundle` wrote each
release section of its `CHANGELOG.md`. Read them in the repository.

[Two text links side by side]

- **The changelog** → `/changelog`
- **Every entry ever added, in git history** → `https://github.com/mekanics/logcraft/commits/main/.changelogs`

[Not the `.changelogs/` folder itself: right after a release it holds only
`config.yml`.]

### Section 9 — Install

[H2]

## Install

With Cargo, install it from crates.io. `cargo install` compiles it and needs
Rust 1.98 or newer; `cargo binstall` downloads the release archive instead:

```sh
cargo install logcraft --locked
# or, prebuilt:
cargo binstall logcraft
```

No Rust toolchain? logcraft is one binary with no runtime. Download the
archive for your platform from the latest GitHub Release, check it, and put
`logcraft` on your `PATH`. Linux x86_64:

```sh
curl -fsSLO https://github.com/mekanics/logcraft/releases/latest/download/logcraft-x86_64-unknown-linux-musl.tar.gz
curl -fsSLO https://github.com/mekanics/logcraft/releases/latest/download/logcraft-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum -c logcraft-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf logcraft-x86_64-unknown-linux-musl.tar.gz
sudo mv logcraft-x86_64-unknown-linux-musl/logcraft /usr/local/bin/
```

[Builder note: crates.io leads, as in `README.md`. Show the two blocks side by
side or stacked, crates.io first.]

[Link] **Every install option, including macOS, Windows, and ARM** → `/docs/install`

### Section 10 — FAQ

[H2, then each question as an H3. All answers render in the HTML; if styled
as an accordion, the content is present and only visually collapsed. Order:
the evaluator's question first, then the two adoption questions (existing
changelog, sandbox safety), then scope.]

## Questions

### What makes logcraft different from changesets, release-please, git-cliff, towncrier, or changie?

logcraft decides which changes need an entry. The paths are rules in
`.changelogs/config.yml`, `logcraft check` enforces them in CI, and the
opt-out is a `Changelog: skip` commit trailer, so it lives in git on any
forge. It is one binary for any language, never prompts without a terminal,
and prints JSON that agents can act on. [Link: Why logcraft → `/why`]

### Can I keep my existing `CHANGELOG.md`?

Yes. `bundle` adds each release after the `# Changelog` heading and any text
before the first `##`, and never rewrites older releases. Before your first
bundle, move the lines under `## [Unreleased]` into entries and delete that
heading. [Link: Add logcraft to an existing project →
`/docs/guides/add-to-an-existing-project`]

### Is it safe to run in a coding agent's sandbox?

Yes. logcraft makes no network calls and has no language model. It reads one
thing from commit messages, the `Changelog: skip` trailer, and it never tags,
pushes, or publishes. The author of a change, a person or a coding agent,
writes the entry, and a person approves it in review. `bundle` writes the
changelog and your version files; with `commit: true` in the config, it also
makes one local commit, `chore: release <version>`.

### Which languages does it work with?

Any. Entries and the changelog are language-neutral. logcraft can write the
version into `package.json`, `Cargo.toml` and `Cargo.lock`, `pyproject.toml`, and MSBuild
project files. For anything else, set `current_version` in the config and
update your manifest yourself.

### Does it work in a monorepo?

Partly. One `.changelogs/` directory produces one version and one changelog
file. A Cargo workspace that shares one version works: list the root
`Cargo.toml` and `Cargo.lock`. Versioning several
packages independently from one command is not supported; [#68] tracks it.
[Link: Monorepos and workspaces → `/docs/concepts/monorepos`]

### Does it support prereleases like `1.0.0-rc.1`?

Not yet. `1.0.0-rc.1` is valid semver, but logcraft reads and writes only
`X.Y.Z` (plus a fourth build number for MSBuild projects). With a prerelease
in a version file, `status`, `version`, and `bundle` stop with an error;
`bundle 1.0.0` still releases the final version. Prerelease support is
planned in [#135](https://github.com/mekanics/logcraft/issues/135).

### What happens to the entry files after a release?

`bundle` deletes them. `CHANGELOG.md` and git history are the record. Pass
`--keep` to leave them in place.

### What does it cost?

Nothing. logcraft is MIT-licensed.

### Section 11 — Final call to action

[Full-width band, distinct background.]

[H2]

## Add an entry to your next pull request

Install logcraft, set it up, and give your agents the rules. The next change
carries its own changelog line.

```sh
cargo install logcraft --locked
logcraft init
logcraft agents >> AGENTS.md
```

[Buttons]

- Primary: **Add logcraft to your project** → `/docs/guides/add-to-an-existing-project`
- Secondary: **Set it up with your agent**, the same copy button and **Read
  the prompt** disclosure as the hero.

[Text link under the buttons] **New to logcraft? Try the quickstart in a
scratch repository** → `/docs/quickstart`

---

## 3.2 Why logcraft

- **URL**: `/why`
- **`<title>`**: `Why logcraft — vs changesets, release-please, and more`
- **Meta description**: `How logcraft compares with changesets, release-please, git-cliff, towncrier, and changie, and when each of them is the better choice.` (133 characters)
- **Primary personas**: SOLO, WS
- **Source of truth**: competitor facts in [Sources](10-sources.md#102-competitor-facts), checked 2026-12-07. Re-check every row before each edit of this page.

[H1]

# Why logcraft

logcraft is for repositories where many authors, people and coding agents,
change code in parallel and every change should carry its own user-facing
note. It is not the right tool for every project. This page says where it
fits, and where another tool fits better.

## What logcraft is built around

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

## What logcraft does not do

- It does not write entries, read commit messages, or call a language model.
- It does not tag, push, publish packages, or create GitHub Releases.
- It does not version several packages independently from one command
  ([#68](https://github.com/mekanics/logcraft/issues/68)).
- It does not support prerelease versions yet
  ([#135](https://github.com/mekanics/logcraft/issues/135)).
- It is not on Homebrew, npm, or PyPI yet
  ([#46](https://github.com/mekanics/logcraft/issues/46),
  [#60](https://github.com/mekanics/logcraft/issues/60),
  [#61](https://github.com/mekanics/logcraft/issues/61)). Install it from
  crates.io with `cargo install` or `cargo binstall`, or from a GitHub
  Release.

## Compared with other tools

[Table. Cells state facts from each tool's own documentation, checked on
2026-12-07. Each tool name links to its documentation.]

| | logcraft | changesets | release-please | git-cliff | towncrier | changie |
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

[Builder note: "—" means the tool's documentation does not describe the
feature. Do not replace it with "No" without a source.]

## When to choose something else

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

## When logcraft fits

- Several authors, including coding agents, open pull requests at the same
  time, and you want each one to carry its own changelog line.
- You want CI, not a reviewer, to catch a change that is missing its entry,
  and you want the rule in config rather than in `AGENTS.md` prose.
- Your agents run without a terminal and need exact errors and JSON.
- You publish one version per repository, from `package.json`, `Cargo.toml`,
  `pyproject.toml`, or an MSBuild project.

[Button] **Try the quickstart** → `/docs/quickstart`

---

## 3.3 Changelog

- **URL**: `/changelog`
- **`<title>`**: `Changelog — logcraft`
- **Meta description**: `Every logcraft release and what changed for users, written with logcraft itself.` (80 characters)
- **Primary persona**: ALL
- **Source of truth**: `CHANGELOG.md` at the latest release tag, rendered as-is. Generated; never hand-edited.

[H1]

# Changelog

What changed in each logcraft release. logcraft writes this page's source
with its own `bundle` command, from the entries each pull request added.

[Rendered `CHANGELOG.md` from the latest tag, starting at its first `##`
heading. The file's own `# Changelog` heading is dropped to avoid a second
H1. Each `## [X.Y.Z] - YYYY-MM-DD` heading gets an anchor
`#xyz---yyyy-mm-dd` (the default GitHub slug), and a "Download" link to
`https://github.com/mekanics/logcraft/releases/tag/vX.Y.Z` after it. Issue
references like `(#99)` link to the GitHub issue.]

[Below the list, small:]

Unreleased changes are in [`.changelogs/` on GitHub](https://github.com/mekanics/logcraft/tree/main/.changelogs).
