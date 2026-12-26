# ADR-020: The website is a static Astro + Starlight site in `website/`, built from the latest release

**Date**: 2026-12-07
**Status**: Accepted
**Deciders**: Project maintainer

## Context

logcraft has no website. The README is the only user documentation, and it describes `main`, not the release a user can download. The project needs one static site that does two jobs: marketing pages with a bespoke design, and the full documentation. The documentation covers getting started, guides, the CLI, config and schema reference, concepts, the changelog, and agent guidance. The words and the URLs are set by the content book ([`docs/website/content-book.md`](../website/content-book.md)). The decisions here are about the machinery.

Four constraints shape it:

- **Agents are readers** ([ADR-013](./ADR-013-agents-are-first-class-users.md)). An agent should get every page as Markdown, plus an `llms.txt` index, without scraping HTML.
- **The docs must match the binary.** The help text, the `logcraft agents` output, and the schemas ([ADR-015](./ADR-015-json-schemas-are-the-documented-contract.md)) change with the code. A copy in the docs drifts unless something fails when it does.
- **The content book's decision 1: the docs describe the latest release, not `main`.**
- **One maintainer.** Every dependency, service, and component override is upkeep.

As of 2026-12-07 the GitHub API reports `mekanics/logcraft` as public, so GitHub Pages is free. Pages is not enabled yet.

## Options Considered

### Site generator

#### Option 1: Astro + Starlight

- Pros: bespoke Astro pages and Starlight docs build together. No JS by default, about 11 KB on docs pages plus Pagefind on demand. Pagefind and the sitemap are built in. Theme through `--sl-*` custom properties, with Starlight's CSS in cascade layers, so token CSS overrides it without forking. Content collections make Markdown twins a small endpoint.
- Cons: Starlight is 0.x, and minors break things (0.42, 0.43). Agent output needs our own endpoints, because the `starlight-llms-txt` plugin has no per-page index and leaves anchor noise.

#### Option 2: Rspress 2

- Pros: built-in SSG-MD writes `.md` twins, `llms.txt`, and `llms-full.txt`.
- Cons: a React SPA hydrates on every page. Bespoke pages live inside its React theme. Its ecosystem is about a twentieth of Starlight's.

#### Option 3: VitePress, Docusaurus, Fumadocs

- Pros: mature docs themes.
- Cons: VitePress's stable 1.x is on Vite 5, and 2.0 has been in alpha since January 2025. Docusaurus and Fumadocs ship a React SPA, default to or depend on more services and plugins, and have the largest dependency surface.

#### Option 4: Hugo, Zola, mdBook (single binaries)

- Pros: no Node toolchain. Hugo has a native Markdown output format. Zola and mdBook are Rust.
- Cons: none has a first-party docs theme that takes a bespoke design without rewriting templates. mdBook has no marketing pages. Zola 0.23 renders content as Tera templates and cannot reach raw Markdown for twins.

### Keeping reference docs true to the binary

#### Option 1: Generate at site build time from the binary

- Pros: nothing generated is checked in.
- Cons: the site build needs a Rust toolchain or a downloaded binary. A help-text change never shows in the PR diff.

#### Option 2: A `cargo test` drift test that owns marked regions in the docs pages

- Pros: same pattern as the ADR-015 schema test. The change is in the diff. `make test` already runs on every PR. The site build needs no Rust.
- Cons: the generated text is checked in, and the bless step adds a command.

#### Option 3: Hand-written, checked in review

- Pros: no code.
- Cons: drift is found by users.

### Deploy source

#### Option 1: Build from the latest `vX.Y.Z` tag

- Pros: the docs describe what users can download. Generated regions at the tag match the tag's binary.
- Cons: a website fix waits for the next release.

#### Option 2: Build from `main`

- Pros: fixes ship on merge.
- Cons: the docs describe unreleased behaviour. Contradicts the content book.

### Hosting

#### Option 1: GitHub Pages via Actions

- Pros: free for a public repository. No new account or secret.
- Cons: no custom headers, no `Accept` negotiation, no PR previews. The project-site path is `/logcraft/` without a custom domain.

#### Option 2: Cloudflare Pages or Netlify

- Pros: headers, negotiation, previews.
- Cons: a third-party account and an API token secret. Nothing required needs them today.

## Decision

**Chosen**: Astro + Starlight (Option 1), the drift test (Option 2), deploy from the tag (Option 1), and GitHub Pages (Option 1).

### D1: One site in `website/`

Astro 7.4.14 with `@astrojs/starlight` 0.43.2, Node 24, pnpm 12.31.0 (10.34.9 until 2026-12-26). Marketing pages are Astro pages with their own layout, and their copy lives in a `pages` content collection. Docs pages are plain `.md` in Starlight's collection under `/docs/`. One `tokens.css` from the chosen design drives both halves. A mapping file sets Starlight's `--sl-*` properties per theme. Only `Header` and `Footer` are overridden, with the components the marketing layout uses.

### D2: Agent output is ours, not a plugin's

Three endpoints read the authored Markdown:

- `[...slug].md.ts` writes a twin of every page, in the content book's format (front matter, root-path links, asides as blockquotes, generated fences kept).
- `llms.txt.ts` writes an index of relative twin links in sidebar order, with the content book's wording.
- `llms-full.txt.ts` writes every twin concatenated.

A route middleware adds `<link rel="alternate" type="text/markdown">`, `<link rel="describedby">`, and JSON-LD to docs pages. Home carries `SoftwareApplication` JSON-LD. `robots.txt` allows all crawlers.

### D3: Search is Pagefind

Search uses Starlight's integration, with no service. The marketing pages reuse Starlight's `Search` component, so both halves share one search.

### D4: The binary's output is owned by a drift test

`tests/website_reference.rs` runs the built binary to capture `--help` for every command and the `logcraft agents` output after `logcraft init`. It renders the schema key tables from `schemas/*.json`. It compares all of these with the `<!-- generated:start kind:arg -->` … `<!-- generated:end -->` fences in the docs pages, and fails when a command in `--help` has no page. Content book 9.1 says the site build fails on a stale fence. Here the required `cargo test` fails instead, before merge, because the site build runs from a tag and has no binary. `LOGCRAFT_BLESS_DOCS=1` rewrites the regions (`make docs-reference`, also run by `make schemas`). `CHANGELOG.md`, `schemas/*.json`, `docs/glossary.md`, and the ADR titles are read at build time and never copied into git.

### D5: Production is built from the latest release tag

`.github/workflows/website.yml` deploys in two cases:

- after the `Release` workflow succeeds on a tag push (`workflow_run`, building `head_sha`);
- on `workflow_dispatch` for the latest tag. Dispatching `main` is refused while `.changelogs/` holds a pending entry.

It never triggers on `push: tags`, because the `github-pages` environment rejects tag refs by default. It never triggers on `release: published` either: dist creates the Release with `GITHUB_TOKEN`, which starts no workflows.

### D6: PRs touching the site run four checks

The checks are `astro check`, the build, lychee offline (internal links and anchors), and axe through Playwright in both light and dark (WCAG 2.2 AA, experimental rules off). External links are checked weekly. Third-party actions are pinned by SHA with a version comment. The check is not required in branch protection, because it is path-filtered.

### D7: Website-only changes need no changelog entry

`website/**` and `tests/**` are outside `entry_required.paths`. `.changelogs/config.yml` is unchanged.

### D8: Design A, and the site root is one setting

The site follows design direction A, "Terminal-native precision" ([`docs/website/design-a/DESIGN.md`](../website/design-a/DESIGN.md)). Direction B is kept in `docs/website/design-b/` as the rejected alternative. `website/src/styles/tokens.css` is copied from design A and mapped onto Starlight's `--sl-*` properties.

No domain is chosen yet. `website/site.config.mjs` reads `SITE_URL` (the workflow passes the repository variable `vars.SITE_URL`) and defaults to `https://mekanics.github.io/logcraft/`. Moving to a custom domain sets that variable, adds `public/CNAME`, and changes the Pages setting. Published URLs change then, so pick the domain before announcing the site.

## Consequences

### Positive

- One codebase and one design system for marketing and docs.
- Every page has a Markdown twin, and `llms.txt` points at them. An agent never parses HTML.
- A help-text, `agents`, or schema change without matching docs fails `make test` in the PR that makes it.
- The site loads about 11 KB of JS on docs pages and none on marketing pages beyond prefetch and search.
- Search, hosting, and checks need no third-party service or secret.
- A token mapping that fails contrast in either theme fails the PR.

### Negative / Trade-offs

- Starlight 0.x minors break things. Its Renovate PRs are manual, and the two overridden components must be checked on each one.
- A website fix merged to `main` reaches production at the next release. The exception is a dispatch from `main` while no entries are pending.
- The first deploy needs a release that contains `website/`. `v0.2.0` does not.
- Without a custom domain the site lives at `/logcraft/`. `llms.txt` is not at the host root, and `robots.txt` is ignored.
- GitHub Pages cannot negotiate `Accept: text/markdown`, set headers, or preview PRs.
- Hand-written pages about JSON output and exit codes are not covered by the drift test.
- `@astrojs/check` pins TypeScript below 7.

## Implementation Notes

- The full plan is in [`docs/website/tech-stack.md`](../website/tech-stack.md): layout, theming map, workflow outline with pinned SHAs, Renovate rules, risks.
- A spike on 2026-12-07 (in `/tmp`, not in the repository) built the stack with the versions above. It verified the twins, `llms.txt`, the alternate links, Pagefind search from a non-Starlight page, the sitemap, lychee, two-theme axe, and `astro check`. It found the anchor noise in `starlight-llms-txt`, broken relative links in twins, a 404 alternate link, and light-mode contrast and scrollable-`<pre>` failures. All are fixed in the design.
- Pitfalls: `BASE_URL` has a trailing slash only with `trailingSlash: 'always'`. `build.format: 'file'` makes Starlight write `.html` into links. Astro's content cache keeps rendered Markdown across config changes.
- Out of scope: the custom domain (open), the site's copy (the content book), the README's future scope, machine-readable schemas for JSON output, and a pnpm major upgrade (done separately on 2026-12-26).
- When accepted, add this ADR to the list in [`docs/SAD.md`](../SAD.md#adr-references).
