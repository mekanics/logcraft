# 10. Sources

[Back to the index](../content-book.md)

Research done on 2026-12-07. Only practices this book applies are listed,
each with where it is applied. Vendor blog posts are marked as such; their
figures are reported, not verified.

## 10.1 Practices applied

| Practice | Source | Applied in |
| --- | --- | --- |
| Four documentation types (tutorial, how-to, reference, explanation), each serving one need; a page stays in one type | [Diátaxis, "Start here"](https://diataxis.fr/start-here/) | IA sidebar groups (2.1); one type per page (4); review checklist (9.6) |
| `llms.txt`: H1, blockquote summary, detail paragraphs, H2 sections of `[name](url): notes` lists; relative links resolve against the file; Markdown twin at the page URL plus `.md` (`index.md` for directory URLs); discovery via `rel="alternate" type="text/markdown"` and `rel="describedby"`, as `<link>` or HTTP `Link` header. The current spec gives no special meaning to an "Optional" section and does not define `llms-full.txt`. | [llmstxt.org](https://llmstxt.org/) | 7.1, 7.3; `llms-full.txt` treated as a convention (7.2) |
| Self-contained sections; avoid "this" and "as mentioned above" across headings, because retrieval splits at headings; one term per concept; complete copy-paste examples; serve Markdown; content behind click-to-load is invisible to agents; twin must not fork the content | [Mastra, "How to structure projects for AI agents and LLMs"](https://mastra.ai/blog/how-to-structure-projects-for-ai-agents-and-llms); [Promptless, "Optimize your docs for agents"](https://promptless.ai/blog/technical/agent-docs/); [Pageloop, "Documentation for humans and AI"](https://www.pageloop.ai/blog/how-to-write-documentation-for-humans-and-ai); [DeployHQ, "Making your documentation AI-friendly"](https://www.deployhq.com/blog/making-your-documentation-ai-friendly-serving-markdown-to-ai-coding-assistants) (vendor blogs) | Writing for agents (1.6); Markdown twins (7.3); tabs rendered in HTML (1.6 rule 7) |
| Answer first: a direct one- or two-sentence answer right under the heading, readable with no surrounding context; question-shaped headings where the page answers a question; most AI citations come from the top of a page | [buildmvpfast, "Google AI Overviews: how to be the one source cited"](https://www.buildmvpfast.com/blog/google-ai-overviews-one-answer-source-seo-citation-2026); [EE Partner Group, "AI Overviews SEO"](https://blog.eepartnergroup.com/blog/ai-overviews-seo); [DEV, "AI Overviews optimization guide"](https://dev.to/_6a9b7b682ef6dfb20e506/ai-overviews-optimization-guide-what-actually-works-in-2026-310o) (agency and vendor blogs; the reported citation percentages are theirs) | 1.1 rule 1; every spec's Lead doubles as first paragraph and meta description (4); FAQ questions as H3 (3.1) |
| Structured data removes ambiguity about what a page claims; evidence that it raises citation rates is mixed | Same sources as the row above | JSON-LD `TechArticle` + `SoftwareApplication`, no ratings (7.5) |
| Dev-tool landing pages: no salesy copy; centered hero; one bold primary CTA and a lighter secondary; specific CTA labels instead of "Get started"; code or product output as the hero visual; "How it works" for tools that sit on other tools; FAQ is the most common supporting block; full-width final CTA with one button | [Evil Martians, "We studied 100 dev tool landing pages"](https://evilmartians.com/chronicles/we-studied-100-devtool-landing-pages-here-is-what-actually-works-in-2025) | Home structure (3.1); banned "Get started" (1.3, 8.8) |
| Show the real product with real data; engineers distrust scrubbed demos; the hero and the demo must make the same claim; for a CLI, show the install and the first result | [Stateshift, "How to structure your devtool landing page video"](https://blog.stateshift.com/devtool-landing-page-video/); [daily.dev, "Developer-first landing pages"](https://business.daily.dev/resources/create-developer-first-landing-pages-convert/); [LandingBoost, "Developer tool landing page playbook"](https://landingboost.app/playbooks/developer-tool-landing-page.html) | Verbatim captured output only (1.1 rule 2, 1.5); hero terminal (3.1); install on Home (3.1 section 8) |
| State limits up front; prefer proof the reader can verify over enthusiasm; do not promise what the tool cannot deliver | [peal.dev, "Landing page optimization for developer tools"](https://www.peal.dev/blog/landing-page-optimization-developer-tools-what-converts); [Stackademic, "Clean traffic experiment for a new developer tool landing page"](https://stackademic.com/blog/how-to-run-a-clean-traffic-experiment-for-a-new-developer-tool-landing-page) | "What logcraft does not do" (3.2); "When to choose something else" (3.2); dogfooding as proof (3.1 section 7); no testimonials (2.2) |
| Link text that makes sense alone, names the destination, is short and unique, no raw URLs, no "click here" | [Google developer documentation style guide: link text](https://developers.google.com/style/link-text) | Links (1.5); microcopy (8.8) |
| Introduce each code sample with a sentence; no click-to-copy on blocks with omissions; mark omissions with a comment, not an ellipsis | [Google developer documentation style guide: code samples](https://developers.google.com/style/code-samples) | Code blocks (1.5); copy buttons (8.4) |
| Page titled, link purpose, headings and labels, non-text content, use of colour, reduced motion | [WCAG 2.2](https://www.w3.org/TR/WCAG22/) success criteria 2.4.2, 2.4.4, 2.4.6, 1.1.1, 1.4.1, 2.3.3 | Accessibility (1.5); 404 status and title (8.1); checklist (9.6) |

Not applied, and why:

- **Comparison tables are rare on dev-tool homepages** (Evil Martians). Kept
  off Home; the table lives on `/why`, because the personas evaluate
  logcraft against tools they already know.
- **Trust blocks with star counts, usage numbers, or logos** (Evil Martians).
  logcraft has no verifiable adoption to show yet. Replaced by dogfooding.
- **Interactive or video demos** (daily.dev, Stateshift). A static, real
  terminal transcript shows the same thing, is accessible, and is readable by
  agents and search.
- **Repeating content in every section for retrieval** (Promptless). Applied
  only to subjects and prerequisites, not whole paragraphs, because it makes
  pages longer for people.

## 10.2 Competitor facts

Checked on 2026-12-07 against each tool's own documentation. `/why` may state
only what is in this table. Re-check before editing `/why`, and at least
every six months.

| Tool | Fact | Source |
| --- | --- | --- |
| changesets | Manages versioning and changelogs with a focus on monorepos; also suits single-package repositories | [changesets README](https://github.com/changesets/changesets) |
| changesets | A changeset is a Markdown file with YAML front matter in `.changeset/`; `add` prompts for packages, bump type, and summary | [Adding a changeset](https://github.com/changesets/changesets/blob/maintenance/v2/docs/adding-a-changeset.md) |
| changesets | Commands `init`, `add` (`--empty`), `version`, `publish` (publishes to npm and creates git tags), `status` (`--since`), `pre` | [@changesets/cli README](https://github.com/changesets/changesets/blob/maintenance/v2/packages/cli/README.md) |
| changesets | Supports pnpm, yarn, and npm workspaces; releases through automated pull requests | [changesets.dev](https://changesets.dev/) |
| release-please | Parses Conventional Commit messages; maintains a Release PR; merging it updates the changelog and version files, tags, and creates a GitHub Release; bumps from `fix:`, `feat:`, `!`; many release types including Node, Python, Rust, Go, Java; manifest config for monorepos; does not publish to package managers; Apache-2.0 | [release-please README](https://github.com/googleapis/release-please) |
| git-cliff | Generates a changelog from git history using Conventional Commits and regex parsers; `cliff.toml` config | [git-cliff docs](https://git-cliff.org/docs/) |
| git-cliff | `--bump` computes the next version from commits; `--bumped-version` prints it | [Bump version](https://git-cliff.org/docs/usage/bump-version) |
| git-cliff | `--include-path` / `--exclude-path` for monorepos; `--context` prints the changelog context as JSON; no flag creates tags or writes manifests | [Monorepos](https://git-cliff.org/docs/usage/monorepos); [Arguments](https://git-cliff.org/docs/usage/args) |
| git-cliff | Installs from crates.io, npm, PyPI, Homebrew, WinGet, and others | [Installation](https://git-cliff.org/docs/installation/) |
| towncrier | Builds a news file from news fragments; needs Python; usable for any project type | [towncrier docs](https://towncrier.readthedocs.io/en/stable/) |
| towncrier | Fragments named by issue and type (`1234.bugfix`); version from `--version`, config, or the Python package | [Tutorial](https://towncrier.readthedocs.io/en/stable/tutorial.html) |
| towncrier | `check` compares with `origin/main` by default (`--compare-with`); `create --content`; `build --draft`, `--yes` | [CLI reference](https://towncrier.readthedocs.io/en/stable/cli.html) |
| changie | Single Go binary; language-agnostic; file-based entries; commands `batch`, `merge`, `new`, `next`, `latest`, `diff`, `init` | [changie.dev](https://changie.dev/) |
| changie | YAML fragments in the unreleased directory; kinds with `auto` bump used by `batch auto` / `next auto`; regex `replacements` in files; `projects` for monorepos | [Config](https://changie.dev/config/) |
| changie | `new` takes `--kind`, `--body`, `--custom`, `--projects`; prompts are disabled when `CI=true` or `--interactive=false` | [changie new](https://changie.dev/cli/changie_new/) |
| changie | Installs via Go, Homebrew, npm/npx, GitHub Action, Docker, Scoop, WinGet, deb/rpm, and others | [Installation](https://changie.dev/guide/installation/) |

## 10.3 logcraft facts verified for this book

Checked on 2026-12-07.

| Fact | How it was checked |
| --- | --- |
| The repository is public | `gh repo view mekanics/logcraft --json visibility` → `PUBLIC` |
| v0.2.0 is the latest release, with 8 archives, `.sha256` files, `sha256.sum`, `source.tar.gz` | `gh release list`, `gh release view v0.2.0` |
| `releases/latest/download/…` and `v0.2.0` schema URLs resolve without authentication | `curl` → HTTP 200 |
| The Linux musl archive installs and runs: extracts to `logcraft-x86_64-unknown-linux-musl/`, checksum passes, prints `logcraft 0.2.0` | Downloaded, `sha256sum -c`, ran it |
| The Windows zip holds `logcraft.exe` at its top level, with no directory | Listed the zip's contents |
| The macOS archive extracts to `logcraft-aarch64-apple-darwin/` | Listed the archive's contents. Not run: no macOS machine available. |
| logcraft is not on crates.io | crates.io API returned 404 for `logcraft`. Superseded by 10.4 |
| Every captured block in this book | `capture.sh` (9.4) with both the branch build and the released 0.2.0 binary; outputs identical apart from timestamps |
| 0.2.0 rejects `Cargo.lock` in `version_files`; `main` accepts it | Ran both binaries on the same project |
| The built-in `fix` heading is "Fixes" | `src/entry.rs`, `display_heading`; captured `list` and `bundle` output |
| An uncommitted entry does not satisfy `check --base` | Captured (9.4, "uncommitted entry") |

## 10.4 logcraft 0.3.0 facts

Checked on 2026-12-07, after 0.3.0 was released.

| Fact | How it was checked |
| --- | --- |
| crates.io has `logcraft` 0.3.0 and 0.2.0 | crates.io API `/api/v1/crates/logcraft`: `max_stable_version` 0.3.0 |
| `cargo install logcraft --locked` installs 0.3.0 | Ran it into a temporary root; the binary prints `logcraft 0.3.0` |
| `cargo binstall logcraft` installs the release archive | Ran cargo-binstall 1.29.0 with `--disable-strategies quick-install,compile`; the binary prints `logcraft 0.3.0` |
| The Linux musl archive from `releases/latest/download/` is 0.3.0 | Downloaded, `sha256sum -c` → OK, ran it |
| The `v0.3.0` schema URLs resolve | `curl` → HTTP 200 for both schemas |
| Issues #51 and #70 are closed; #46, #58, #60, #61, #68, #110 are open | `gh issue view` |
| `Cargo.lock` is a version file: `bundle` prints `Updated Cargo.lock`, and `cargo build --locked` passes afterwards, for a single crate and for a workspace whose members inherit the version | Ran the 0.3.0 build on `cargo new` projects |
| A listed member that inherits its version, a root whose two versions disagree, and a lock with no `Cargo.toml` beside it fail with the messages on the version-file pages | Ran the 0.3.0 build |
| Every other captured block is unchanged in 0.3.0 | `capture.sh` (9.4) with the 0.2.0 and 0.3.0 binaries; outputs identical apart from timestamps, the version in modeline URLs, and git commit hashes |
