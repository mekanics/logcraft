# 9. Maintenance

[Back to the index](../content-book.md)

The site stays accurate only if its claims are tied to the code. This chapter
says which content is generated from the repository, which is written by
hand and what it must agree with, how releases gate the docs, and what a
reviewer checks before a content change merges.

---

## 9.1 Generated versus hand-written

Three mechanisms keep the site true to the release
([ADR-020](../../adr/ADR-020-static-website.md),
[tech stack](../tech-stack.md#keeping-the-docs-true-to-the-binary-and-the-schemas)):

- **Build step**: `website/scripts/sync-content.mjs` reads a repository file
  at build time and writes a gitignored page or file. Nothing is checked in.
- **Drift test**: `tests/website_reference.rs` owns a fenced region inside a
  hand-written docs page. The region is checked in; `make test` fails when it
  differs from what the binary or the schema produces, and
  `make docs-reference` rewrites it.
- **`{version}`**: an author writes `{version}` anywhere in a docs page,
  including inline code and fenced code blocks; the build replaces it with the
  `version` in `Cargo.toml` at the commit being built (the release tag), in the
  HTML, the Markdown twin, `llms.txt`, and `llms-full.txt`
  (`website/src/lib/version.mjs`). Marketing copy in
  `website/src/content/pages/*.md` uses the same placeholder.

| Content | How it is made | Source | Regenerated when |
| --- | --- | --- | --- |
| `/changelog` | Build step | `CHANGELOG.md` | Every build |
| Glossary (`/docs/reference/glossary`) | Build step | `docs/glossary.md` | Every build |
| ADR list (`/docs/concepts/decisions`) | Build step | `docs/adr/*.md` titles and status lines | Every build |
| `/schemas/*.json` copies | Build step (copied) | `schemas/*.json` | Every build |
| CLI help (`cli-help:<command>`, `cli-help:logcraft`) | Drift test | `logcraft <command> --help` from the built binary | `make docs-reference`, when the help text changes |
| CLI options tables (`cli-options:<command>`) | Drift test | The `Options:` section of `logcraft <command> --help` | Same |
| Command list (`cli-commands`, `/docs/reference/cli`) | Drift test | The `Commands:` list of `logcraft --help` | Same |
| Config key table (`schema:config`, `/docs/reference/config`) | Drift test | `schemas/config.schema.json` | `make schemas` (runs `make docs-reference`) |
| Entry field table (`schema:entry`, `/docs/reference/entry-file`) | Drift test | `schemas/entry.schema.json` | Same |
| `logcraft agents` output (`agents:<config>`) | Drift test | `logcraft agents` for a config named in the test | `make docs-reference` |
| Version strings in page text (`LOGCRAFT_VERSION`, `v{version}` modeline URLs, archive versions) | `{version}` placeholder | `Cargo.toml` `version` | Every build |
| Version badge, "Applies to" line, footer version, `llms.txt` version | Build (site templates) | `Cargo.toml` `version` | Every build |
| `/llms.txt`, `/llms-full.txt`, `.md` twins, `sitemap-index.xml` | Build | The site's pages and `website/src/llms-template.md` | Every build |
| Captured terminal output (every `console`, `text`, and `json` output block outside a fenced region) | Hand-pasted: `capture.sh` (9.4) runs the release binary, a person pastes and reviews the diff | The release binary | Every release |
| Home, Why logcraft | Hand-written | This book, chapter 3 | When a claim's source changes |
| Guides and Concepts | Hand-written | The source of truth in each page's spec (chapter 4) | When that source changes |
| Competitor facts on `/why` | Hand-written | Each tool's documentation | Re-checked every 6 months and before any edit of `/why` |
| Microcopy | Hand-written | Chapter 8 | Rarely |

Drift-test regions in a hand-written page are fenced:

```markdown
<!-- generated:start cli-help:check -->
…output of `logcraft check --help`…
<!-- generated:end -->
```

The kinds are `cli-help:<command>`, `cli-options:<command>`,
`cli-commands`, `agents:<config>`, and `schema:<entry|config>`.
`cargo test --test website_reference` (part of `make test`) fails when a
region differs from its source, or when a command in `logcraft --help` has no
page with its `cli-help` region, so a hand edit inside a fence cannot survive
review. The site build does not run the binary: it is built from a release
tag, and the test has already passed on that commit.

Drift-test regions hold the binary's own output, so they never contain the
placeholder; a literal `{version}` anywhere else in a page is always filled.
A local build caches rendered Markdown in `.astro/`:
after a version change with no page change, delete `website/.astro/` and
`website/node_modules/.astro/` (CI always builds clean).

## 9.2 Sync map

When a file in the logcraft repository changes, these pages need a look. A
pull request that changes the left column should name the right column in
its description; the site's maintainer then updates or confirms each page.

| Repository file | Pages to check |
| --- | --- |
| `src/main.rs` (clap definitions) | CLI reference (generated), Coding agents guide, Snippets 6.5 |
| `src/commands/gen.rs`, `src/git.rs` | `gen` reference, Write a good entry, Coding agents guide (detection table, error table) |
| `src/commands/check.rs`, `src/check.rs` | `check` reference, Enforce in CI, Skip a change, Exit codes, Coding agents guide |
| `src/commands/bundle.rs`, `src/format.rs` | `bundle` reference, Cut a release, How it works, Home (How it works) |
| `src/commands/agents.rs` | `agents` reference, Snippets 6.3, Coding agents guide (Set up) |
| `src/version_file/**` | Version files guide and reference, Home (version table), FAQ (languages) |
| `src/entry.rs` (built-in types, headings) | Write a good entry, Custom types, Coding agents guide (type table), Snippets 6.3 |
| `src/error.rs` | Exit codes |
| `schemas/*.json` | Config and entry-file references (generated), Editor validation |
| `docs/PRD.md` Non-Goals | Home FAQ, `/docs` (What it does not do), Why logcraft (What logcraft does not do) |
| `docs/personas.md` | IA persona tags, persona paths |
| `docs/glossary.md` | Terminology table (chapter 1), Glossary page (generated) |
| `docs/releasing.md`, `dist-workspace.toml` | Install, Snippets 6.1 and 6.4 |
| A new issue closes from the "Planned" list (#46, #51, #58, #60, #61, #68, #110) | Every page that labels it Planned; search the site for `#NN` |

## 9.3 Release gating

The site is built from the latest `vX.Y.Z` tag. Features that are only on
`main` are not documented as available.

Each release:

1. Build the site from the new tag.
2. Run `capture.sh` (9.4) with the new release binary. Diff against the
   blocks in the site. Paste changed output; read every change, because a
   changed message may make the surrounding prose wrong.
3. Turn **Next release** callouts for the shipped features into normal text.
   Remove any **Planned** label whose issue closed.
4. Update the version badge, "Applies to" lines, `LOGCRAFT_VERSION` in the CI
   snippet, and modeline URLs (all generated from the tag).
5. Run the review checklist (9.6) on every page the diff touched.

**Pending at the time of writing** (in `.changelogs/` on `main`, not in 0.2.0):

| Entry | Pages that change when it ships |
| --- | --- |
| Keep `Cargo.lock` in sync: list it in `version_files` (#70) | Home version table (add row), Version files guide (Rust section: remove the Next release callout), Version files reference (add row), Configuration reference (full example gains `Cargo.lock`) |
| Reject a root `Cargo.toml` whose package and workspace versions disagree; point inherited member versions at the workspace root (#70) | Version files guide and reference (rejection table: new messages), Monorepos (Cargo workspace section), Home version table (`Cargo.toml` cell) |

## 9.4 Captured output

Every terminal block in this book came from one script run in throwaway git
repositories. To re-capture, run it with the release binary and compare.
The script needs only `git` and `logcraft`; it writes nothing outside a
temporary directory and isolates itself from your git config. Its command
echo lines print arguments without quotes; the book shows them quoted.

```sh
LOGCRAFT=/path/to/logcraft ./capture.sh > captures.txt 2>&1
```

Entry filenames contain a timestamp and the date in output is the run date.
Both differ on every run; everything else must match the book exactly.

The script, `capture.sh`:

```bash
#!/usr/bin/env bash
# Re-captures every terminal block in the content book.
# Usage: LOGCRAFT=/path/to/logcraft ./capture.sh > captures.txt 2>&1
set -u
LOGCRAFT=${LOGCRAFT:-logcraft}
WORK=$(mktemp -d)
unset GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 TZ=${TZ:-UTC}
lc() { echo "\$ logcraft $*"; "$LOGCRAFT" "$@" </dev/null; echo "# exit $?"; echo; }
newrepo() { rm -rf "$WORK/$1"; mkdir -p "$WORK/$1"; cd "$WORK/$1"; git init -q -b main
  git config user.name "Dana Reyes"; git config user.email dana@example.com; }
section() { echo; echo "======== $1"; }

section "quickstart (Quickstart page, 30-second demo)"
newrepo logcraft-quickstart
printf '{\n  "name": "greeter",\n  "version": "0.1.0"\n}\n' > package.json
mkdir src; echo 'export const greet = () => "Hello";' > src/index.js
git add . && git commit -qm "Initial commit"
lc init
printf "version_files: [package.json]\nentry_required:\n  paths: ['src/**']\n" >> .changelogs/config.yml
sed -i.bak '/^default_author\|^current_version\|^version_files: \[\]\|^type_definitions/d' .changelogs/config.yml && rm -f .changelogs/config.yml.bak
git add . && git commit -qm "Set up logcraft"
git switch -qc feat/1-greet-by-name
echo 'export const greet = (name) => `Hello, ${name}`;' > src/index.js; git commit -qam "Greet users by name"
lc check --base main
lc gen --title "Greet users by name" --type feat
cat .changelogs/*-greet-users-by-name.yml; echo
git add .changelogs && git commit -qm "Add changelog entry"
lc check --base main
lc status
git switch -q main && git merge -q --no-ff feat/1-greet-by-name -m "Merge greet-by-name"
lc bundle --dry-run
lc bundle
cat CHANGELOG.md package.json

section "demo (Home How it works, agents section, JSON)"
newrepo acme-api
printf '{\n  "name": "acme-api",\n  "version": "1.4.2",\n  "private": true\n}\n' > package.json
mkdir src && echo "export {}" > src/index.ts && git add . && git commit -qm "Initial commit"
"$LOGCRAFT" init >/dev/null
printf "version_files: [package.json]\nentry_required:\n  paths: ['src/**', 'package.json']\n" > .changelogs/config.yml
git add . && git commit -qm "Set up logcraft"
git switch -qc feat/123-dark-mode; echo "// dark" >> src/index.ts; git commit -qam "Add dark mode"
lc check --base main
lc check --base main --format json
lc gen --title "Add dark mode to the dashboard" --type feat
git add .changelogs && git commit -qm "Add changelog entry"
lc check --base main
lc check --base main --format json
git switch -q main && git merge -q --no-ff feat/123-dark-mode -m "Merge dark mode"
git switch -qc fix/GH-124-login-redirect; echo "// fix" >> src/index.ts
GIT_AUTHOR_NAME="Sam Okafor" lc gen --title "Fix the login redirect loop after a session expires" --type fix
git add . && git commit -qm "Fix login redirect" && git switch -q main && git merge -q --no-ff fix/GH-124-login-redirect -m "Merge fix"
git switch -qc agent/drop-node-18; echo "// node20" >> src/index.ts
lc gen --title "Require Node.js 20 or newer" --type breaking --author coding-agent --issue PROJ-101
git add . && git commit -qm "Drop Node 18" && git switch -q main && git merge -q --no-ff agent/drop-node-18 -m "Merge node20"
lc list; lc list --format json; lc status; lc status --format json; lc version; lc version --format json
lc check; lc bundle --dry-run; lc bundle --format json; lc bundle
cat CHANGELOG.md package.json
lc status; lc status --format json; lc version
lc agents
lc agents --command "cargo run --" --base origin/develop

section "errors (Snippets 6.5, Exit codes, Coding agents guide, Home coding agents)"
git switch -qc chore/cleanup
lc gen; lc gen --title "Add CSV export"; lc gen --type security --title "Rotate session keys"
lc list --format yaml; lc bundle
printf 'title: ""\ntype: feet\nbump: patch\n' > .changelogs/bad-one.yml
printf 'title: Drop the v1 API\ntype: breaking\nbump: patch\n' > .changelogs/bad-two.yml
printf 'title: [unclosed\n' > .changelogs/bad-three.yaml
touch .changelogs/config.yaml
lc check; lc check --format json; lc list
rm .changelogs/bad-* .changelogs/config.yaml
echo "tweak" >> src/index.ts; git commit -qam "Rename internal helper" -m "Changelog: skip"
lc check --base main; lc check --base main --format json
lc check --base does-not-exist; lc check --allow-missing
cp .changelogs/config.yml "$WORK/cfg"; printf "entry_required:\n  paths: ['/abs/**']\n" > .changelogs/config.yml
lc check; cp "$WORK/cfg" .changelogs/config.yml
lc bundle v1.0.0-rc.1
section "uncommitted entry (Coding agents guide)"
git switch -qc feat/9-uncommitted main; echo u >> src/index.ts; git commit -qam u
lc gen --title "Do x" --type fix
lc check --base main --format json
section "shallow clone (exit 2)"
git switch -q main; git switch -qc side HEAD~1; echo s >> src/index.ts; git commit -qam side; git switch -q main
echo m >> README; git add README; git commit -qm "main moves"
cd "$WORK"; git clone -q --depth 1 --branch side --no-single-branch "file://$WORK/acme-api" shallow; cd shallow
lc check --base origin/main

section "require_author, custom type, explicit version, commit (Snippets 6.5, Cut a release)"
newrepo more; git config user.name ""
"$LOGCRAFT" init >/dev/null
printf 'require_author: true\ncurrent_version: "0.3.1"\ntype_definitions:\n  security:\n    heading: Security\n    bump: patch\n    order: 0\n' > .changelogs/config.yml
lc gen --title "Rotate session keys" --type security
lc gen --title "Rotate session keys" --type security --author Lee
lc bundle 1.0.0 --dry-run
printf 'commit: true\ncurrent_version: "0.3.1"\n' > .changelogs/config.yml
lc bundle --dry-run

section "existing changelog (Add to an existing project)"
newrepo migrate; "$LOGCRAFT" init >/dev/null; printf 'current_version: "1.1.0"\n' > .changelogs/config.yml
printf '# Changelog\n\nAll notable changes to this project will be documented in this file.\n\n## [Unreleased]\n\n## [1.1.0] - 2026-10-01\n\n### Added\n- Older entry\n' > CHANGELOG.md
"$LOGCRAFT" gen --title "Add CSV export" --type feat --author Dana >/dev/null; "$LOGCRAFT" bundle >/dev/null; cat CHANGELOG.md

section "today: a shared CHANGELOG.md (Home problem, og.png)"
# Two branches that change different code and each add a line to CHANGELOG.md.
gitc() { echo "\$ git $*"; git "$@" </dev/null; echo "# exit $?"; echo; }
newrepo today; mkdir src && echo "export {}" > src/index.ts
printf '# Changelog\n\n## [Unreleased]\n\n## [1.4.2] - 2026-11-30\n- Fix the CSV export header\n' > CHANGELOG.md
git add . && git commit -qm "Initial commit"
git switch -qc feat/123-dark-mode; echo "// dark" >> src/index.ts
sed -i.bak '3a\
- Add dark mode to the dashboard' CHANGELOG.md && rm CHANGELOG.md.bak; git commit -qam "Add dark mode"
git switch -q main; git switch -qc fix/124-login-redirect; echo "// fix" > src/login.ts; git add src/login.ts
sed -i.bak '3a\
- Fix the login redirect loop after a session expires' CHANGELOG.md && rm CHANGELOG.md.bak; git commit -qam "Fix login redirect"
git switch -q main; git merge -q --no-ff --no-edit feat/123-dark-mode
gitc merge --no-stat --no-edit fix/124-login-redirect
echo "\$ cat CHANGELOG.md"; cat CHANGELOG.md; echo

section "with logcraft: the same two changes as entries (Home problem, og.png)"
newrepo with-logcraft; mkdir src && echo "export {}" > src/index.ts
"$LOGCRAFT" init >/dev/null; printf "entry_required:\n  paths: ['src/**']\n" > .changelogs/config.yml
git add . && git commit -qm "Initial commit"
git switch -qc feat/123-dark-mode; echo "// dark" >> src/index.ts
"$LOGCRAFT" gen --title "Add dark mode to the dashboard" --type feat </dev/null >/dev/null; git add . && git commit -qm "Add dark mode"
git switch -q main; git switch -qc fix/124-login-redirect; echo "// fix" > src/login.ts
GIT_AUTHOR_NAME="Sam Okafor" "$LOGCRAFT" gen --title "Fix the login redirect loop after a session expires" --type fix </dev/null >/dev/null
git add . && git commit -qm "Fix login redirect"
git switch -q main; git merge -q --no-ff --no-edit feat/123-dark-mode
gitc merge --no-stat --no-edit fix/124-login-redirect
echo "\$ ls .changelogs/"; ls .changelogs/; echo

rm -rf "$WORK"
```

The Home page shows the two merges as `git merge --no-stat fix/124-login-redirect`:
`--no-edit` only keeps the capture from opening an editor.

## 9.5 Stable URLs and anchors

- A published URL never changes. A moved page gets a permanent redirect in
  the site's redirect file, in the same change.
- A renamed H2 or H3 keeps its old anchor working: the site's anchor map
  lists `old-slug → new-slug` per page, and the page renders an invisible
  anchor with the old ID.
- Anchors that other pages, `llms.txt`, or the CLI may link to are frozen:
  command names (`#logcraft-check`), config keys (`#entry_required`), problem
  codes (`#bump_below_default`), and exit-code rows.
- The CLI's own output links nowhere today. If it ever prints a docs URL,
  that URL joins the frozen list.

## 9.6 Review checklist

A content change merges when the reviewer can tick every line that applies.

**Truth**

- [ ] Every behaviour claim is true of the latest release. Claims about `main`
      carry **Next release**; unshipped work carries **Planned (#NN)**.
- [ ] Every terminal block is captured output, unedited except `<timestamp>`.
- [ ] No install channel other than GitHub Release archives and
      `cargo install --git` is presented as available.
- [ ] No numbers, users, logos, quotes, or ratings without a source the
      reader can check.
- [ ] Competitor statements match that tool's current documentation; the
      check date in chapter 10 is updated.

**Voice**

- [ ] No banned word or pattern from chapter 1 (search the diff for the list).
- [ ] Terms match the terminology table: entry, pending entry, bump level,
      version file, changelog file, `Changelog: skip` trailer.
- [ ] The page opens with its answer in one or two sentences.
- [ ] Buttons and links name their destination; no "Get started", "Learn
      more", "click here".

**Structure**

- [ ] The page has one Diátaxis type and stays in it (no tutorial steps in
      reference, no reference tables in a tutorial beyond what a step needs).
- [ ] Headings are sentence case, verbs for tasks, no skipped levels.
- [ ] Each H2 section makes sense alone: its subject is named, no "as
      above", commands are complete with every required flag.
- [ ] Agent-facing commands are the non-interactive form.
- [ ] Code blocks have a language; command blocks have no `$`; session
      blocks use `console`.

**Agents and accessibility**

- [ ] The Markdown twin renders the same content (check `/<page>.md`).
- [ ] If the page is in `/llms.txt`, its note there still describes it.
- [ ] Every image has alt text; no information is only in colour or only in
      an animation.
- [ ] `<title>` is unique and under 60 characters; meta description under
      160.

**Links**

- [ ] Internal links use absolute paths and resolve.
- [ ] Issue links point at the right issue and the issue's state matches the
      label (open for Planned).
- [ ] A renamed heading has an anchor map entry.
