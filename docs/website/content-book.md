# logcraft website — content book

**Status**: Draft for review
**Written**: 2026-12-07, against `main` at `dc663ce` (logcraft 0.2.0 plus two pending entries)
**Updated**: 2026-12-07 for logcraft 0.3.0 (crates.io publishing #51, `Cargo.lock` and workspace rules #70)
**Owner**: project maintainer

This book is the source of truth for the words on the logcraft website: the
marketing pages, the documentation, the agent-facing files, and the microcopy.
A page on the site that says something this book does not, or says it
differently, is a defect in one of the two.

The website is one static site: marketing pages and the full documentation,
with a Markdown twin of every page and an `llms.txt` for coding agents.

## How to use this book

- **Writing or editing copy**: read [Principles and voice](content-book/01-principles-and-voice.md) first. It holds the banned-word list and the terminology table.
- **Building the site**: [Information architecture](content-book/02-information-architecture.md) has every URL, the nav, and the footer.
- **Pasting final copy**: [Marketing pages](content-book/03-marketing-pages.md) (home, Why logcraft, Changelog) and [Docs: full copy](content-book/05-docs-full-copy.md) (Quickstart, Coding agents guide) are ready to paste.
- **Writing a docs page**: [Docs page specs](content-book/04-docs-specs.md) has the outline, persona, and source of truth for every page.
- **Reusing a block**: [Reusable snippets](content-book/06-snippets.md).
- **Agent files**: [Agent-facing content](content-book/07-agent-content.md) has the exact `llms.txt` and the Markdown twin rules.
- **Small text**: [Microcopy](content-book/08-microcopy.md).
- **Keeping it true**: [Maintenance](content-book/09-maintenance.md) says which pages are generated, and has the review checklist.
- **Why these rules**: [Sources](content-book/10-sources.md).

## Chapters

| # | Chapter | What it holds |
| --- | --- | --- |
| 1 | [Principles and voice](content-book/01-principles-and-voice.md) | Voice, banned words, terminology, formatting, writing for agents |
| 2 | [Information architecture](content-book/02-information-architecture.md) | Sitemap, URLs, Diátaxis type and persona per page, nav, footer |
| 3 | [Marketing pages](content-book/03-marketing-pages.md) | Final copy: Home, Why logcraft, Changelog |
| 4 | [Docs page specs](content-book/04-docs-specs.md) | Purpose, type, persona, source of truth, outline, examples |
| 5 | [Docs: full copy](content-book/05-docs-full-copy.md) | Final copy: Quickstart, Coding agents guide |
| 6 | [Reusable snippets](content-book/06-snippets.md) | Install, 30-second demo, AGENTS.md block, CI job, error examples |
| 7 | [Agent-facing content](content-book/07-agent-content.md) | `llms.txt`, Markdown twins, discovery links |
| 8 | [Microcopy](content-book/08-microcopy.md) | 404, search, footer, copy buttons, edit link, version badge |
| 9 | [Maintenance](content-book/09-maintenance.md) | Generated vs hand-written, sync map, review checklist |
| 10 | [Sources](content-book/10-sources.md) | Research appendix and competitor facts with dates |

## The site in one paragraph

Home sells one idea: one file per change means no changelog conflicts, and the
tool, not prose, decides whether a change needs one. It shows a real terminal
session rather than describing one. "Why logcraft" compares logcraft with
changesets, release-please, git-cliff, towncrier, and changie, and says when
each of those is the better choice. The docs follow Diátaxis: a tutorial
(Quickstart), task guides (including the Coding agents guide), reference pages
generated from the CLI and the JSON Schemas, and short explanation pages for
the design decisions. Every page has a Markdown twin, and `/llms.txt` lists
them for agents.

## Decisions this book makes

These are content decisions, made here so the site does not make them by
accident. Each is revisited if its premise changes.

1. **The docs describe the latest release, not `main`.** The site is built
   from the latest `vX.Y.Z` tag. A feature that is only on `main` (a pending
   entry in `.changelogs/`) is not documented as available; its spec is
   marked **Next release** until `bundle` releases it. Nothing is pending
   today: 0.3.0 shipped `Cargo.lock` as a version file and the root
   `Cargo.toml` workspace rules (#70), and they are documented as current.
   The current version is never typed: pages write `{version}` and the build
   fills it in. See [Maintenance](content-book/09-maintenance.md#93-release-gating).
2. **Install copy names the channels that exist, crates.io first.**
   `cargo install logcraft --locked` and `cargo binstall logcraft` (#51,
   shipped in 0.3.0), as `README.md` leads with them; then the GitHub Release
   archive, and `cargo install --git` for unreleased changes. The planned
   channels (the npm package `logcraft-cli` #60, a GitHub Action that runs
   `check` #58, the PyPI package `logcraft-cli` #61, shell and PowerShell
   installers #46) appear only on the install page, under "Planned", with
   their issue numbers. Homebrew, apt and other OS package managers are
   listed there as "Not planned yet" (#46). The install page also warns that
   the packages named `logcraft` on npm and PyPI are not this tool.
3. **No social proof we do not have.** No star counts, logos, user counts, or
   quotes. The proof is that logcraft releases itself with logcraft, and the
   reader can check that in the repository.
4. **The agent is a reader, not a feature.** logcraft has no LLM in it. Copy
   never says "AI-powered". The agent story is that the CLI never blocks on a
   prompt, speaks JSON, and checks what the agent wrote.
5. **The workspace maintainer gets an honest page, not a promise.**
   Independent per-package versioning is a PRD non-goal under review in #68.
   The site says what works today and links the issue.

## Open questions for the maintainer

1. **Domain.** No domain is chosen. This book uses root-relative URLs
   (`/docs/quickstart`) everywhere, and `llms.txt` uses relative links, which
   the llms.txt spec resolves against the file's own URL. Pick a domain before
   launch and set the canonical base. The draft
   [ADR-020](../adr/ADR-020-static-website.md) (written in parallel, untracked
   at the time of writing) puts the site on GitHub Pages, which without a
   custom domain serves it under `/logcraft/`: every root-relative URL in this
   book then gets that prefix from the site's base setting, `llms.txt` is not
   at the host root, and `Accept: text/markdown` negotiation and `Link`
   headers (7.3, marked optional) are unavailable.
2. **Repository docs are stale about visibility.** Partly fixed in 0.3.0:
   `README.md` and `docs/releasing.md` no longer say the repository is
   private. ADR-017 D1 and `dist-workspace.toml` comments still do. Originally:
   `README.md` (Installation), `docs/releasing.md`, ADR-017 D1, and
   `dist-workspace.toml` comments said the repository is private and release
   assets download only for collaborators.
   On 2026-12-07 the repository is public: `gh repo view` reports
   `PUBLIC`, and the v0.2.0 archive and the `v0.2.0` schema URLs return 200
   without authentication. The site copy in this book assumes public. Fix the
   repo docs (and work the go-public checklist in `docs/releasing.md`) before
   launch, or the README and the site will disagree.
3. **PRD drift.** `docs/PRD.md` still marks JSON Schemas (#101) and
   `logcraft agents` (#102) as "Planned". Both shipped in 0.2.0. Its
   Constraints section still lists crates.io with `cargo binstall` (#51) among
   the channels to come; it shipped in 0.3.0. The site treats all three as
   shipped.
4. **CLI output wording.** Real output says `OK: 1 entries checked`,
   `FAILED: 1 problem(s)`, and `Deleted 1 entry file(s)`. The site shows
   output verbatim, so these appear on the home page. Consider pluralising
   correctly before launch; the captures in this book must then be re-run.
5. **`check --base` and an uncommitted entry.** `check --base` reads commits,
   so an entry that `gen` just wrote but nobody committed reports `missing`,
   and the `remedy` tells the agent to run `gen` again, which creates a
   duplicate entry. The Coding agents guide warns about it. A CLI change (for
   example, mentioning untracked entry files in the remedy) would remove the
   trap; that is product scope, not content.
6. **Built-in `fix` heading.** The built-in heading for `fix` is "Fixes".
   This repository's own config renames it "Bug Fixes", so `README.md`'s
   rendered example and this repo's `AGENTS.md` show "Bug Fixes". The site
   uses "Fixes" wherever it describes defaults. The README example is not
   wrong, because its sample config sets the heading, but it is easy to
   misread.
7. **Not run end to end.** The macOS and Windows install commands, and the
   GitHub Actions job as a whole, were not executed (no macOS or Windows
   machine; no test repository on GitHub). The Linux install and the job's
   install step were. Run those three once before launch.
8. **`llms.txt` order.** ADR-020 generates `llms.txt` in sidebar order. This
   book's 7.1 puts a "Start here" group and a "Key facts for agents" list
   first, with a note per link. Both can hold if the generator reads a header
   template and each page's description; reconcile before building.
