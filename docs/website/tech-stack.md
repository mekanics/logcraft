# logcraft website: tech stack

**Status**: Accepted, see [ADR-020](../adr/ADR-020-static-website.md)
**Written**: 2026-12-07, against `main` at `dc663ce`
**Owner**: project maintainer

## Decision

The website is one static site in `website/`, built with **Astro and Starlight** and published to **GitHub Pages** by GitHub Actions. Marketing pages are plain Astro pages with their own layout. The docs are a Starlight content collection. Both use one set of design tokens.

- **Search**: Pagefind. Starlight builds the index after `astro build`. No service.
- **Agent files**: our own endpoints, about 70 lines in all. They write `llms.txt`, `llms-full.txt`, and a `.md` twin of every page from the authored Markdown. No llms plugin.
- **Kept true to the binary**: two mechanisms, chosen by where the source is.
  - A `cargo test` drift test owns marked regions in the docs pages. These hold the `--help` output, the `logcraft agents` output, and the schema key tables.
  - The build reads `CHANGELOG.md` and `schemas/*.json` where they are, so no copy is checked in.
- **Deploy source**: the latest `vX.Y.Z` tag, as the [content book](content-book.md#decisions-this-book-makes) decides. Deploys run after the Release workflow succeeds, or by hand.
- **PR checks**: build, `astro check`, an offline link check (lychee), and axe in both light and dark themes.

Versions, checked on 2026-12-07 (pnpm on 2026-12-26) with `npm view`, `gh api …/releases/latest`, and the spike below:

| Piece | Version | Role |
| --- | --- | --- |
| Node | 24 (24.22.3 local) | Runtime |
| pnpm | 12.31.0 (`packageManager`) | Package manager. Upgraded from 10.34.9 on 2026-12-26; see [Risks](#risks) |
| `astro` | 7.4.14 | Site framework (Vite 8 / Rolldown, Rust compiler) |
| `@astrojs/starlight` | 0.43.2 | Docs theme. Peer: `astro ^7.2.10` |
| `pagefind` | 1.6.0 | Search. A Starlight dependency, not declared directly |
| `@astrojs/sitemap` | 3.7.7 | Sitemap. A Starlight dependency |
| `astro-expressive-code` | 0.44.x | Code blocks. A Starlight dependency |
| `@astrojs/check` | 0.9.12 (dev) | Type check. Peer: `typescript ^5 \|\| ^6` |
| `typescript` | 6.0.3 (dev) | Pinned below 7.0.2, which `@astrojs/check` does not accept |
| `playwright` | 1.65.2 (dev) | Headless browser for the accessibility check |
| `@axe-core/playwright`, `axe-core` | 4.14.1 (dev) | WCAG rules |
| lychee | 0.24.2 (through `lycheeverse/lychee-action` v2.9.0) | Link check. No npm dependency |

The site has five runtime dependencies and five dev dependencies. Besides `astro` and `@astrojs/starlight`, the build added `@astrojs/markdown-satteri` 0.4.10 (already an Astro dependency; declared so `astro.config.mjs` can pass two Sätteri plugins, see [Links and tables in Markdown](#links-and-tables-in-markdown)) and the two Fontsource packages the design names, `@fontsource/ibm-plex-mono` 5.3.2 and `@fontsource-variable/schibsted-grotesk` 5.3.1. The spike resolved 308 packages; the built site resolves 351.

## What was verified

All of this ran on 2026-12-07 in `/tmp/lc-spike`, outside the repository, with Node 24.22.3 and pnpm 10.34.9.

| Claim | How |
| --- | --- |
| Astro 7.4.14 and Starlight 0.43.2 install and build | `pnpm install`, then `astro build`. 8 pages built in 1.3 s. `pnpm install` blocked no build scripts |
| A bespoke page at `/` and Starlight docs under `/docs/` build together | `src/pages/index.astro` with its own layout, next to `src/content/docs/docs/**` |
| Starlight's search works on the bespoke page | Imported `@astrojs/starlight/components/Search.astro` into `index.astro`. Playwright opened the dialog and searched `allow-missing`. It returned `/logcraft/docs/reference/cli/#logcraft-check` |
| Pagefind indexes only the docs pages | `data-pagefind-body` is on Starlight's `<main>`, not on the bespoke page |
| `.md` twins, `llms.txt`, `llms-full.txt` from our own endpoints | Built and read the files. Twins are served as `text/markdown; charset=utf-8` by `astro preview` and `astro dev` |
| A twin's relative links break unless rewritten | `/docs/start/install.md` is one level above `/docs/start/install/`, so `../../reference/cli/` pointed at the wrong page. The endpoint now makes every link absolute (verified) |
| `starlight-llms-txt` 0.12.0 is not enough | Its `llms.txt` links only to `llms-full.txt` and `llms-small.txt`, with no per-page links. Its `llms-full.txt` kept `[Section titled "…"]` anchor noise on every heading. Removed |
| A `rel="alternate" type="text/markdown"` link goes on every docs page | Starlight `routeMiddleware`. It must skip Starlight's generated 404, or the link check fails on `/404.md` (found, fixed) |
| Base path `/logcraft/` works end to end | `site` + `base` in config. One pitfall: `import.meta.env.BASE_URL` has a trailing slash only with `trailingSlash: 'always'`, so URL joins normalise it |
| `build.format: 'file'` is not usable | With it, Starlight writes `.html` into every sidebar href. Use directory output with `trailingSlash: 'always'` |
| Schema key tables can be rendered from `schemas/*.json` | In the spike, a 60-line Node script rendered both schemas into key tables. The plan moves this rendering into the Rust drift test, so the tables show in the diff ([below](#sources-that-are-the-binary-a-drift-test-owns-marked-regions)) |
| JSON-LD on the bespoke page | `SoftwareApplication` object in `<head>` |
| Sitemap | `sitemap-index.xml` and `sitemap-0.xml` list every page, the bespoke home included |
| lychee 0.24.2 catches broken pages, anchors, and assets offline | Downloaded the release binary. Copied `dist/` to `_site/logcraft/` so root-relative `/logcraft/…` links resolve. Planted a bad page, a bad anchor, and the missing default `/favicon.svg`: all reported. The final build had 0 errors |
| axe catches token-mapping and code-block failures | The first token mapping failed `color-contrast` in light mode only. Accent links on inline code: in light mode Starlight colours link text with `--sl-color-accent`, not `-high`. Long `--help` lines made scrollable `<pre>` blocks that failed `scrollable-region-focusable` (WCAG 2.1.1). Fixed with Expressive Code `defaultProps.wrap: true` and a darker light-mode accent. Then: "8 URLs x 2 themes: no violations" |
| axe `experimental` rules must be off | `label-content-name-mismatch` (tagged `experimental` in axe 4.14.1) fires on Starlight's own search button. That is upstream, and it is not a stable WCAG rule |
| pa11y-ci 5.0.0 works but checks one theme | Ran with the axe runner over the sitemap. It needed Chrome's headless shell, because the full Chrome lacked `libcups.so.2`. Dropped in favour of Playwright, which emulates `prefers-color-scheme` per context |
| `astro check` passes with TypeScript 6.0.3 | 0 errors, 0 warnings |
| A website-only change needs no logcraft entry | In a throwaway clone, a commit touching only `website/**` and `tests/**` gave `logcraft check --base HEAD~1`: `ok: true`, `status: not_required`. A commit touching `src/main.rs` gave `missing`, exit 1 |
| Astro 7 dev server in an agent session | `astro dev` detected an agent, went to the background, and logged JSON. Stop it with `astro dev stop` |

Built and verified on 2026-12-07 in `website/` (all 37 pages, docs included): `pnpm install`, `pnpm check` (0 errors), `pnpm build`, lychee 0.24.2 offline (0 errors), `pnpm a11y` (37 URLs × 2 themes, no violations), theme persistence between marketing and docs pages, Pagefind search from `/why/` and `/docs/`, `actionlint` on the workflow, and `resolve-ref.sh` against a scratch clone (PR head, latest tag, untagged `workflow_run` refused, `main` with pending entries refused).

Read but not run: the GitHub Actions workflow, the deploy, and how GitHub Pages serves `.md` files. Third-party reports say Pages serves `.md` as `text/markdown` and `.txt` as `text/plain`. The Rust drift test, theme persistence between marketing and docs pages, and the Expressive Code theme generation were also not run.

## Repository layout

As built (design A, 2026-12-07):

```text
website/
  package.json            # "packageManager": "pnpm@12.31.0", "engines": { "node": ">=24" }
  pnpm-lock.yaml          # two YAML documents: pnpm itself, then the site's dependencies
  .node-version           # 24
  site.config.mjs         # SITE_URL -> site, base. The one place the site root is set
  astro.config.mjs        # site, base, trailingSlash: 'always', Sätteri plugins, Starlight config
  ec.config.mjs           # Expressive Code: themes from tokens.css, copy-commands plugin
  tsconfig.json           # extends astro/tsconfigs/strict
  src/
    content.config.ts     # docs (Starlight loader, + type, generated) + i18n + pages (marketing copy)
    sidebar.mjs           # one sidebar definition: Starlight config and llms.txt order both read it
    routeData.ts          # Starlight route middleware: alternate .md link, describedby, JSON-LD
    llms-template.md      # llms.txt wording from content book 7.1
    content/
      docs/               # Starlight collection
        docs/             # -> /docs/** (hand-written .md, see "Page and content model")
        generated/        # GENERATED, gitignored: changelog.md, glossary.md, decisions.md
      i18n/en.json        # Starlight UI strings from content book chapter 8
      pages/              # marketing copy as Markdown + frontmatter, one file per marketing page
        home.md  why.md
    pages/
      index.astro  why.astro  404.astro   # bespoke pages
      index.md.ts  why.md.ts               # their Markdown twins, from content/pages
      [...slug].md.ts                      # docs twins
      llms.txt.ts  llms-full.txt.ts  robots.txt.ts
    lib/
      agent-markdown.ts   # link rewriting, asides -> blockquotes, twin rendering
      llms.ts             # llms.txt from the template + sidebar order + descriptions
      pages.ts            # marketing content model and twins
      markdown.ts         # Sätteri render of front-matter Markdown on bespoke pages
      link-plugin.mjs     # Sätteri hast plugins: base-path links, focusable tables
      ec-themes.mjs       # Expressive Code themes built from tokens.css, in memory
      site.ts  structured-data.ts  highlight.ts
    components/           # SiteHeader, SiteFooter, ThemeToggle, Terminal, CodeFile, ...
      starlight/          # overrides: Header, Footer, PageTitle
    layouts/Marketing.astro
    styles/
      tokens.css          # copied verbatim from docs/website/design-a/tokens.css
      fonts.css           # Fontsource imports
      site.css            # shared chrome: header, footer, buttons, terminal, callouts, search
      starlight.css       # tokens -> --sl-* mapping, docs components
      marketing.css
  public/
    favicon.svg
    schemas/              # GENERATED copies of ../schemas/*.json, gitignored
  scripts/
    sync-content.mjs      # CHANGELOG.md, glossary, ADR list -> content/docs/generated; schemas -> public/schemas
    a11y.mjs              # axe over the sitemap and the 404 page, light and dark
    resolve-ref.sh        # CI: pick the tag (or guarded main) to build
```

Root `.gitignore` adds `website/node_modules/`, `website/dist/`, `website/.astro/`, `website/src/content/docs/generated/`, and `website/public/schemas/`.

Changes from the plan, found while building:

- **Generated pages live in `src/content/docs/generated/`** and set their URL with a `slug` front-matter key (`docs/reference/glossary`, `docs/concepts/decisions`, `changelog`). Hand-written docs and generated pages never share a directory, so one gitignore line covers every generated page and nobody edits one by mistake.
- **No `ec-themes/` directory.** `src/lib/ec-themes.mjs` reads `tokens.css` and builds both Expressive Code themes in memory when `ec.config.mjs` loads. Nothing is generated or ignored, and nothing depends on `sync-content` having run first.
- **`robots.txt` is an endpoint**, so its `Sitemap:` line follows `SITE_URL`.
- **A third override, `PageTitle`.** Content book 8.5 and 8.6 put the "Applies to" line and the page actions (Copy page as Markdown, View as Markdown, Edit this page) under the H1. Starlight renders the H1 in `PageTitle`; there is no other place to add them. It is 40 lines and keeps the `_top` id the skip link targets.
- **Starlight's `Footer` sits inside the content column**, so on docs pages the site footer is as wide as the content, not the window. The fixed table-of-contents column leaves no room for a full-width footer without overriding `PageFrame`.
- **The 404 page is ours** (`disable404Route: true`), with content book 8.1's copy and the `.md` hint.

`Cargo.toml`'s explicit `include` list already keeps `website/` out of the crate. The `Package` CI job needs no change.

## Page and content model

| What | Where | Rendered by |
| --- | --- | --- |
| Docs pages | `website/src/content/docs/docs/**/*.md` | Starlight. Plain `.md`, not `.mdx`, so the twin is exactly what the author wrote. Asides use Starlight's `:::note` syntax, which stays readable as raw Markdown |
| Marketing copy | `website/src/content/pages/<page>.md` (frontmatter for hero, CTAs, and section data; body for prose) | The bespoke `.astro` page renders it. `<page>.md.ts` renders the same entry as the twin. One source per page, so the twin cannot drift from the page |
| Marketing layout and components | `website/src/layouts`, `website/src/components` | Astro components, zero client JS by default |
| Changelog page | Generated from root `CHANGELOG.md` at build | Starlight, at `/changelog/`. Gets the docs chrome and a twin |
| CLI, `agents`, and schema reference | Hand-written pages with generated regions (next section) | Starlight |

Rules for docs authors:

- Write `.md`. Use `.mdx` only when a page needs an interactive component. Its twin then shows MDX source, so the twin endpoint strips `import` lines, and the page needs a reason in review.
- Link to other pages with relative links. The HTML resolves them as written. The twin endpoint turns them into root paths (content book 7.3, rule 6).
- Set `sidebar.order` in frontmatter where the IA fixes the order. Do not rely on alphabetical order.

## Keeping the docs true to the binary and the schemas

The site is built from the latest release tag ([Deploy](#hosting-and-deploy)). The docs therefore have to match that tag's binary, and they do if they matched `main` when the tag was cut. Each of the two mechanisms below fits one kind of source.

### Sources that are already files: read at build time

| Source | Build step | Why no copy is checked in |
| --- | --- | --- |
| `CHANGELOG.md` | `sync-content.mjs` writes `src/content/docs/changelog.md` (gitignored) | `bundle` writes it, and nothing else may. A copy would be a second file to keep in step |
| `schemas/*.json` | Copied to `public/schemas/` (gitignored). The schema reference tables come from the Rust test below | The JSON at the tag is the contract ([ADR-015](../adr/ADR-015-json-schemas-are-the-documented-contract.md)) |
| `Cargo.toml` `version` | Read at build for the version badge, "Applies to", `llms.txt`, and the `v<version>` schema URLs | On a release tag it is the released version |
| `docs/glossary.md` | Rendered into `/docs/reference/glossary/` (content book 9.1) | Already the source of truth for terms |
| `docs/adr/*.md` | Titles and status lines rendered into `/docs/concepts/decisions/` | Same |

The modeline URL stays `raw.githubusercontent.com/mekanics/logcraft/v<version>/schemas/…` (ADR-015, a one-way door). The site's `/schemas/` copies are a convenience, not a second canonical URL.

### Sources that are the binary: a drift test owns marked regions

A new integration test, `tests/website_reference.rs`, works like the schema drift test in ADR-015:

1. It runs the built binary (`env!("CARGO_BIN_EXE_logcraft")`), so it records exactly what a user sees. It runs `logcraft --help` and `logcraft <command> --help` for every command in the `Commands:` list. It also runs `logcraft init` and then `logcraft agents` in a temp directory (`tempfile` is already a dev-dependency). From `schemas/*.json` it renders the key tables with `serde_json`, which is already a dependency.
2. Docs pages mark the regions it owns, with the fence syntax from the content book (9.1):

   ````markdown
   <!-- generated:start cli-help:gen -->
   ```text
   …
   ```
   <!-- generated:end -->
   ````

   The kinds are:

   - `cli-help:<command>`: the verbatim help. The content book's usage and options tables are parsed from clap's stable `Usage:` / `Options:` layout, with the verbatim block as the fallback.
   - `cli-commands`: the command list from `logcraft --help`.
   - `agents:<config>`: the `logcraft agents` output.
   - `schema:<entry|config>`: the key table.

3. The test fails when a region differs from the binary's output. It also fails when a command in `--help` has no page with its region, so a new command cannot ship undocumented. `LOGCRAFT_BLESS_DOCS=1 cargo test --test website_reference` rewrites the regions. `make docs-reference` runs it, and `make schemas` runs it after regenerating the schemas, so one command refreshes both.

Output is deterministic: clap is built without `wrap_help`, so help text does not depend on terminal width, and a non-TTY run prints no colour.

This differs from the content book in one detail. Content book 9.1 says "the build fails" on a stale fence. Here `cargo test` fails, in the required `Check` job, before merge. The site build runs from a tag and has no binary to compare with. The guarantee is the same, and it comes earlier.

Why this mechanism:

- The reference is in the diff. A PR that changes help text shows the docs change next to the code, and the reviewer persona reads both.
- The site build needs no Rust toolchain and no binary.
- `make test` already runs in CI on every PR, so no new CI job is needed.
- The pages stay plain `.md`, with hand-written prose (examples, exit codes) around the generated regions. No MDX imports, and no remark plugin. Astro 7's default Markdown pipeline (Sätteri) needs `@astrojs/markdown-remark` for remark plugins.

Changelog policy: `tests/**` and `website/**` are outside `entry_required.paths` (`src/**`, `Cargo.toml`), so the regenerated pages need no entry of their own. A `src/` change that alters help output needs an entry anyway.

Not covered: hand-written prose about JSON output shapes and exit codes, and the terminal sessions that the content book's `capture.sh` records and a person pastes. See [Risks](#risks).

## Links and tables in Markdown

Docs authors write root paths (`/docs/quickstart`), as the content book does, or relative links. Under the `/logcraft/` base a root path would leave the site, and a slashless page link costs a redirect. A Sätteri hast plugin (`src/lib/link-plugin.mjs`), registered through `markdown.processor`, adds the base and the trailing slash to page links in the HTML. This is Astro 7's native pipeline, the same hook Starlight uses for asides, not a remark plugin. A second plugin makes every Markdown `<table>` focusable, because wide tables scroll inside themselves and axe's `scrollable-region-focusable` rule (WCAG 2.1.1) requires it.

Smart punctuation is off (`markdown.smartypants: false`): Sätteri turned `--help` in the changelog into an en dash.

A third plugin, a Sätteri mdast plugin in `src/lib/version.mjs`, replaces `{version}` with the `Cargo.toml` version in prose, inline code, code blocks (it runs before Expressive Code), link URLs, and raw HTML. The twins, `llms.txt`, and `llms-full.txt` get the same replacement, and so do the page's `<title>`, meta tags, and H1 (`routeData.ts`, `PageTitle`). Authors write `{version}` wherever a page names the release (content book 9.1).

## Search

Pagefind 1.6.0, through Starlight's built-in integration.

- Starlight runs Pagefind after `astro build` and indexes elements marked `data-pagefind-body`. Starlight sets that on docs pages.
- The bespoke pages reuse Starlight's `Search` component in the shared header. The IA asks for the same search on both halves. This was verified on a non-Starlight page.
- To include `/why` in results, add `data-pagefind-body` to its `<main>`. Leave Home out: its copy repeats the docs.
- Shortcuts are Starlight's: `Ctrl+K` / `Cmd+K`, and `/`.
- Cost: the index and UI were 680 KB on disk for 8 pages. Mostly WASM and UI code, loaded only when search opens.

## Agent-readable outputs

| URL (relative to the site root) | Source | Content type on Pages |
| --- | --- | --- |
| `/llms.txt` | `llms.txt.ts` | `text/plain` |
| `/llms-full.txt` | `llms-full.txt.ts`: every twin linked from `llms.txt`, in that order, each opened by a `source:` separator (content book 7.2) | `text/plain` |
| `/<path>.md` for every docs page, `/index.md`, `/why.md` | `[...slug].md.ts`, `index.md.ts`, `why.md.ts` | `text/markdown` (reported, see above) |
| `<link rel="alternate" type="text/markdown">` and `<link rel="describedby" href="…/llms.txt">` on every page | `routeData.ts` (docs), marketing layout | n/a |
| `/sitemap-index.xml` | `@astrojs/sitemap` through Starlight | `application/xml` |
| `/robots.txt` | `public/robots.txt`: allow all, including AI crawlers; `Sitemap:` line | `text/plain` |
| JSON-LD | `SoftwareApplication` on Home (name, version from `Cargo.toml`, MIT, `codeRepository`, OS list). `TechArticle` and `BreadcrumbList` on docs pages via `routeData.ts` | n/a |
| `/schemas/*.schema.json` | Copies of the tag's schemas | `application/json` |

The content book (chapter 7.3) owns the twin format. `lib/agent-markdown.ts` implements it as a few string transforms on the authored body:

1. Front matter: `title`, `url`, `applies_to` (from `Cargo.toml` at the tag), and `type` (the Diátaxis type, a docs frontmatter field).
2. Links become root paths (`/docs/reference/exit-codes`), with `/logcraft` in front while there is no custom domain. The spike proved the rewrite with full URLs; root paths are the same code.
3. Starlight asides (`:::note[Label]` … `:::`) become blockquotes with a bold label.
4. `<!-- generated:… -->` fences stay.
5. Tabs: write them as H3 sections in `.md`. If a page needs real tabs, it becomes `.mdx`, and the endpoint turns each `<TabItem label="X">` into `### X` and drops `import` lines.

`llms.txt` uses the content book's wording (7.1) as a template in `website/src/llms-template.md`. Its links are relative, as 7.1 requires, so they resolve against `…/llms.txt` with or without the base path. The page links and their order come from `sidebar.mjs`. The spike's twins used a simpler `# title` / `> description` header; that is what was verified.

The "Copy page as Markdown" button (content book 8.5) is the only new client JS: a small inline script that fetches the twin and writes it to the clipboard.

Semantic HTML: Starlight writes `<header>`, `<nav aria-label="Main">`, `<main>`, `<aside>`, one `<h1>`, and a skip link. The marketing layout uses the same landmarks.

No content negotiation: GitHub Pages cannot vary a response on `Accept: text/markdown`. The `.md` URLs and the alternate link are the discovery path.

## Theming

The bespoke design (`docs/website/design-a` or `design-b`) supplies `tokens.css`. Both directions define their tokens on `:root` and switch with `<html data-theme="light|dark">`. Starlight's theme provider sets the same attribute, so one token file serves both halves.

1. `tokens.css` is loaded first, by the marketing layout and through Starlight's `customCss`.
2. `starlight.css` maps tokens onto Starlight's custom properties, per theme:

   | Starlight property | Token role |
   | --- | --- |
   | `--sl-font`, `--sl-font-mono` | sans and mono families |
   | `--sl-text-xs` … `--sl-text-5xl` | type scale |
   | `--sl-color-accent-low`, `--sl-color-accent`, `--sl-color-accent-high` | accent ramp. In light mode `--sl-color-accent` is link text, so it must pass AA (4.5:1) on `--sl-color-bg` and `--sl-color-bg-inline-code` |
   | `--sl-color-white` … `--sl-color-black`, `--sl-color-gray-1..7` | ink-to-paper ramp (inverted between themes, as Starlight expects) |
   | `--sl-color-bg-nav`, `--sl-color-bg-sidebar`, `--sl-color-hairline-*` | surfaces and rules |
   | `--sl-content-width`, `--sl-sidebar-width` | layout measures |

3. Starlight ships its CSS in cascade layers (`@layer starlight.base, starlight.reset, starlight.core, …`). Unlayered custom CSS wins without specificity tricks. Verified in 0.43.2's CSS.
4. Shared chrome: override Starlight's `Header` and `Footer` with the same `SiteHeader` and `SiteFooter` components the marketing layout uses, and `PageTitle` for the content book's page head (see [Repository layout](#repository-layout)). No other component overrides. Each one couples us to Starlight's markup: 0.42 changed the mobile menu markup, and 0.43 changed the theme select.
5. Theme choice carries across both halves: the marketing layout uses Starlight's `ThemeProvider`, and the design's toggle button (content book 8.8: "Switch to dark theme") writes the same `localStorage` key, `starlight-theme`. DESIGN.md names the key `logcraft-theme`; it is `starlight-theme` so Starlight's own script reads it before first paint. Verified with Playwright on 2026-12-07: toggle to dark on `/`, follow the nav to `/docs/quickstart/`, still dark; toggle to light there, open `/why/`, still light.
6. Syntax colours: Expressive Code takes literal colours from VS Code theme JSON, not CSS variables. `src/lib/ec-themes.mjs` builds the light and dark themes from the design's `--syntax-*` and `--term-*` tokens. Terminal frames (`sh`, `console`) are always dark: CSS forces the dark theme's token colours inside `.is-terminal`, as DESIGN.md asks ("a session is always dark").
7. Fonts: self-hosted through Fontsource packages, as both token files specify. No third-party font CDN.

The accessibility check runs both themes, so a mapping that fails contrast in either one fails the PR. The spike's first mapping did.

## Build and local development

Run from `website/`:

```sh
pnpm install                 # needs Node 24, pnpm 12.31.0
pnpm dev                     # sync-content, then astro dev on http://localhost:4321/logcraft/
pnpm check                   # sync-content, then astro check
pnpm build                   # sync-content, then astro build -> dist/ (Pagefind runs here)
pnpm preview                 # serve dist/
pnpm a11y                    # axe over the sitemap of a running preview, light and dark
```

From the repository root:

```sh
make docs-reference          # LOGCRAFT_BLESS_DOCS=1 cargo test --test website_reference
make test                    # includes the drift test
```

Notes:

- `sync-content.mjs` runs before `dev`, `check`, and `build`, because the generated content must exist before Astro syncs collections.
- Astro 7's content cache (`.astro/`, `node_modules/.astro/`) keeps rendered Markdown across config changes. After changing Markdown or Expressive Code config, delete both directories. In the spike, a stale cache hid the `wrap` change.
- In an agent session `astro dev` backgrounds itself. Use `astro dev status`, `astro dev logs`, and `astro dev stop`.
- Link check locally: `lychee --offline --include-fragments --index-files index.html --root-dir <dir> '<dir>/logcraft/**/*.html'`, with `dist/` copied to `<dir>/logcraft/`, while the base path is `/logcraft/`. Without `--index-files index.html`, lychee 0.24.2 treats a directory link as valid and cannot read its fragments: every `/docs/x/#anchor` link failed (20 false errors on the first full build). With it, the build had 0 errors, and a planted bad page and bad fragment were both reported.

## CI workflow

A new `.github/workflows/website.yml`. Third-party actions are pinned by full SHA with a version comment, as `release-verify.yml` does. `ci.yml` and `changelog.yml` pin by tag (`actions/checkout@v7`), so the SHA pinning is a choice for this file, not the repository's current norm. Renovate's `github-actions` manager updates both the SHA and the comment.

```yaml
name: Website

on:
  pull_request:
    paths: [website/**, schemas/**, CHANGELOG.md, Cargo.toml, .github/workflows/website.yml]
  workflow_run:
    workflows: [Release]
    types: [completed]
  workflow_dispatch:
    inputs:
      ref:
        description: Tag to build (default the latest vX.Y.Z), or main when no entries are pending
        required: false
  schedule:
    - cron: '0 6 * * 1'           # external links, weekly

permissions:
  contents: read

concurrency:
  group: website-${{ github.event_name == 'pull_request' && github.ref || 'deploy' }}
  cancel-in-progress: ${{ github.event_name == 'pull_request' }}

jobs:
  build:
    # Release also runs on pull_request (dist plan); deploy only after a tag push that succeeded.
    if: >-
      github.event_name != 'workflow_run' ||
      (github.event.workflow_run.conclusion == 'success' && github.event.workflow_run.event == 'push')
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with: { fetch-depth: 0, persist-credentials: false }
      - name: Resolve the ref to build
        # pull_request: the PR head (as checked out).
        # workflow_run: head_sha, which must carry a vX.Y.Z tag (no prerelease suffix).
        # workflow_dispatch: inputs.ref, else the latest vX.Y.Z tag. `main` is refused
        #   while .changelogs/ holds a pending entry: main would then document unreleased behaviour.
        # schedule: the latest vX.Y.Z tag.
        run: ./website/scripts/resolve-ref.sh   # then `git checkout --detach "$ref"`
      - uses: pnpm/action-setup@73e46992e05b19abd31f2f3c20e0e7370d762115 # v6.1.1
        with: { package_json_file: website/package.json }
      - uses: actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7.2.0
        with:
          node-version-file: website/.node-version
          cache: pnpm
          cache-dependency-path: website/pnpm-lock.yaml
      - run: pnpm install --frozen-lockfile
        working-directory: website
      - run: pnpm check
        working-directory: website
      - run: pnpm build
        working-directory: website
      - name: Stage dist under the base path
        run: mkdir -p _site && cp -r website/dist _site/logcraft
      - name: Internal links and anchors
        uses: lycheeverse/lychee-action@e7477775783ea5526144ba13e8db5eec57747ce8 # v2.9.0
        with:
          lycheeVersion: v0.24.2
          args: >-
            --no-progress --include-fragments --index-files index.html --root-dir ${{ github.workspace }}/_site
            ${{ github.event_name == 'schedule' && '--max-concurrency 4' || '--offline' }}
            '_site/logcraft/**/*.html'
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}   # rate limit for github.com links (schedule)
      - name: Accessibility (axe, light and dark)
        if: github.event_name != 'schedule'
        working-directory: website
        run: |
          pnpm exec playwright install --with-deps --only-shell chromium
          pnpm preview --port 4321 &
          for i in $(seq 30); do curl -sf http://localhost:4321/logcraft/ >/dev/null && break; sleep 1; done
          pnpm a11y
      - uses: actions/upload-pages-artifact@fc324d3547104276b827a68afc52ff2a11cc49c9 # v5.0.0
        if: github.event_name == 'workflow_run' || github.event_name == 'workflow_dispatch'
        with: { path: website/dist }

  deploy:
    needs: build
    if: github.event_name == 'workflow_run' || github.event_name == 'workflow_dispatch'
    runs-on: ubuntu-latest
    permissions:
      pages: write
      id-token: write
    environment:
      name: github-pages
      url: ${{ steps.deployment.outputs.page_url }}
    steps:
      - id: deployment
        uses: actions/deploy-pages@368f82528645a54fb793d4d04e342629a3f51346 # v5.0.1
```

Two guards keep runs green when there is nothing to deploy:

- **A resolved ref without `website/`** (any release before the site existed) skips the build and deploy with a notice instead of failing in `pnpm/action-setup`.
- **A prerelease tag** (`vX.Y.Z-rc.1`) skips the job: the `workflow_run` condition requires `head_branch` (the tag name) to contain no `-`. `resolve-ref.sh` also refuses such a tag, so a dispatch of one fails with a message.

`website/scripts/resolve-ref.test.sh` (`pnpm test:scripts`, and the first step of every PR run) builds a throwaway repository and checks every event branch, including that `main` with a pending `.yml` or `.yaml` entry is refused.

Why these triggers:

- **No `push: tags`.** GitHub creates the `github-pages` environment with a rule that allows only the default branch. A tag-triggered deploy fails with "Tag … is not allowed to deploy to github-pages due to environment protection rules". `workflow_run` and `workflow_dispatch` run in the default branch's context, so they pass that rule while building the tag's commit (`head_sha`).
- **Not `release: published`.** dist's `announce` job creates the Release with `GITHUB_TOKEN`, and events caused by `GITHUB_TOKEN` start no workflows.
- **External links run only on the schedule.** Network checks are flaky on PRs. The internal check is offline and deterministic.
- **The a11y check runs on deploys too.** A broken site never reaches Pages.

As built, `.github/workflows/website.yml` follows this outline with four additions: the PR paths include `docs/glossary.md` and `docs/adr/**` (they feed generated pages); the job reads the repository variable `SITE_URL`; the staging directory comes from `site.config.mjs`'s `base` instead of a literal `logcraft`; and lychee gets `--index-files index.html` (see [Build and local development](#build-and-local-development)). Every SHA above was checked with `gh api repos/<owner>/<repo>/git/ref/tags/<tag>` on 2026-12-07; `pnpm/action-setup` v6.1.1 is an annotated tag whose commit is `73e4699…`.

Do not mark the Website check as required in branch protection. It is path-filtered, so a PR that skips it would wait forever. The Rust drift test is already inside the required `Check` job.

`ci.yml` and `changelog.yml` are unchanged. The changelog check already passes website-only PRs (verified above).

### Renovate

`renovate.json` already scans every `package.json`. Add:

```json
{
  "matchFileNames": ["website/**"],
  "matchPackageNames": ["astro", "@astrojs/**"],
  "groupName": "astro",
  "automerge": false
},
{
  "matchFileNames": ["website/**"],
  "matchUpdateTypes": ["patch"],
  "matchPackageNames": ["!astro", "!@astrojs/**"],
  "automerge": true, "automergeType": "pr", "automergeStrategy": "squash"
},
{
  "matchFileNames": ["website/**"],
  "matchPackageNames": ["typescript"],
  "allowedVersions": "<7"
}
```

Starlight stays manual because it is 0.x and its minors break things (0.42 and 0.43 both had breaking changes). The `astro` group covers `astro` and `@astrojs/starlight`, which come from different upstream repositories and must move together. The existing `commitBody: "Changelog: skip"` covers these PRs, and they need no entry anyway.

## Hosting and deploy

GitHub Pages, deployed from Actions (`actions/deploy-pages`). The GitHub API reports `mekanics/logcraft` as public with Pages not yet enabled. Pages is free for public repositories.

Setup, once: Settings → Pages → Source: GitHub Actions.

What Pages gives and lacks:

- It serves `foo/` as `foo/index.html`, `404.html` for misses, and the `.md` and `.txt` content types by extension.
- No `_headers`, no server redirects, no `Accept` negotiation, no PR previews. A moved page leaves an HTML redirect page through Astro's `redirects` config. PRs get no live preview: download the `dist` artifact if needed.
- Actions-based deploys do not run Jekyll, so `_astro/` needs no `.nojekyll`.

First launch: tags `v0.2.0` and `v0.3.0` have no `website/`. The first deploy is either the next release, or a dispatch from `main` when `.changelogs/` holds no pending entries. Until then the weekly run and a dispatch without a ref resolve to a tag without `website/`: `resolve-ref.sh` writes `build=false` and a notice, every later step and the deploy job are skipped, and the run is green.

Alternatives (Cloudflare Pages / Workers static assets, Netlify) add headers, `Accept: text/markdown` negotiation, and PR previews. They cost a third-party account and an API token in repository secrets. Nothing in the requirements needs them today. Moving later is a deploy-step change, not a site change.

## URL structure

From the content book's [information architecture](content-book/02-information-architecture.md):

| Path | Page |
| --- | --- |
| `/` | Home (bespoke) |
| `/why/` | Why logcraft (bespoke) |
| `/changelog/` | Changelog (Starlight, generated) |
| `/docs/` | What is logcraft? |
| `/docs/install/`, `/docs/quickstart/` | Get started |
| `/docs/guides/<slug>/` | Guides |
| `/docs/reference/cli/`, `/docs/reference/cli/<command>/` | CLI reference |
| `/docs/reference/<slug>/` | Other reference |
| `/docs/concepts/<slug>/` | Concepts |
| `/<path>.md` | Twin of `/<path>/`, for example `/docs/quickstart.md`, `/index.md` |
| `/llms.txt`, `/llms-full.txt`, `/sitemap-index.xml`, `/robots.txt`, `/schemas/*.schema.json` | Machine files |

Two differences from the IA:

- **Trailing slash.** The IA writes `/docs/quickstart`. Built pages are `/docs/quickstart/` (`trailingSlash: 'always'`, directory output). Pages answers the slashless form with a 301, so published links still work. `build.format: 'file'` would avoid the slash, but Starlight then writes `.html` into every link (verified).
- **Root.** Without a custom domain the site lives at `https://mekanics.github.io/logcraft/`. Every path above gains `/logcraft`, and then:
  - `llms.txt` is at `/logcraft/llms.txt`, where tools that probe the host root do not look.
  - `robots.txt` is ignored. Crawlers read only the host root, which is the `mekanics.github.io` user site.

  A custom domain removes both problems. The root is one setting, `SITE_URL` (see below), so switching is a config change plus a Pages setting. But published URLs change, so decide before launch.

### Switching to a custom domain

The site root is set in one place: `website/site.config.mjs`. It reads `SITE_URL` from the environment and falls back to `https://mekanics.github.io/logcraft/`. Astro's `site` and `base`, canonical URLs, the sitemap, `robots.txt`, `llms.txt`, the twins' `url:` lines, JSON-LD, Markdown links, the a11y script, and the CI link-check staging directory all derive from it.

To move to a domain such as `https://logcraft.example/`:

1. Set `SITE_URL` to the domain root, with a trailing slash. Either change `DEFAULT_SITE_URL` in `website/site.config.mjs`, or set the repository variable `SITE_URL` (Settings → Secrets and variables → Actions → Variables), which `website.yml` passes to the build. The base becomes `/`.
2. Add `website/public/CNAME` containing the bare domain (`logcraft.example`).
3. In Settings → Pages, set the custom domain and turn on "Enforce HTTPS", then add the DNS records GitHub shows.
4. Deploy (a dispatch of the latest tag). Old `mekanics.github.io/logcraft/` URLs then redirect to the domain through GitHub Pages.

Nothing in the content changes: authored Markdown uses root paths (`/docs/quickstart`), and the build adds the base, which is then empty.

## Options considered

| Option | Version (2026-12-07) | Why it lost |
| --- | --- | --- |
| **Astro + Starlight** | 7.4.14 + 0.43.2 | **Chosen.** Bespoke pages and docs in one build. Zero JS by default (docs pages load about 11 KB of scripts eagerly, and the Pagefind UI on demand). Pagefind built in. Theme through `--sl-*` properties and cascade layers. About 3.0 M weekly downloads |
| Rspress | 2.1.6 | Runner-up. Best built-in agent output: SSG-MD renders `.md` twins, `llms.txt`, and `llms-full.txt` from the React tree. But it hydrates a React SPA on every page (criterion 6), bespoke pages live inside its React theme system, and its ecosystem is about 1/20 of Starlight's (146 k weekly downloads). With docs written as `.md`, our own endpoints match its output in about 70 lines |
| VitePress | 1.6.4 stable, 2.0.0-alpha.21 | The stable line is still on Vite 5. 2.0 has been in alpha since January 2025, with no beta or date, so adopting either means a migration. Vue hydration on every page. `llms.txt` only through a third-party plugin (`vitepress-plugin-llms` 1.15.0). Built-in local search is MiniSearch, not Pagefind (acceptable) |
| Docusaurus | 3.10.2 | React SPA with the largest JS payload of the group. Default search is Algolia (a service). Local search and llms.txt only through community plugins. Largest dependency surface |
| Fumadocs | 16.20.0 | Built on Next.js. Static export works, but it brings Next and React for a static site. Heaviest dependencies |
| Hugo | 0.171.1 | Strong on agent output: a native `markdown` output format and `.RawContent` give twins and `llms.txt` from templates. No first-party docs theme: Hextra, Docsy, and Doks are third-party with their own churn, and a bespoke design means writing or deeply overriding a docs UI (sidebar, TOC, search UI, a11y) in Go templates, a third language in a Rust repository. Pagefind added by hand |
| Zola | 0.23.6 | Rust single binary, which fits the repository. But 0.23 moved to Tera v2 and renders content as templates, so code samples with `{{` break unless `skip_content_templating` is set. Templates cannot reach raw Markdown, so twins need a `load_data` workaround. No first-party docs theme. Search needs Pagefind added by hand |
| mdBook | 0.5.4 | Good for a Rust book, with built-in search. It has no marketing pages: one book layout, themed by overriding Handlebars templates. Fails criterion 1 |
| Plain Astro, no Starlight | 7.4.14 | Full control, but we would build and maintain the sidebar, TOC, search UI, prev/next, theme toggle, and their accessibility. That is the maintenance a solo maintainer should not own |
| `starlight-llms-txt` (plugin) | 0.12.0 | Tried and removed: no per-page `llms.txt` index, no twins, and anchor noise in `llms-full.txt` (verified) |
| `starlight-md-txt`, `starlight-page-actions`, `@wave-rf/starlight-llm-tools` (plugins) | 0.2.0, 0.7.1, 0.3.2 | Single-maintainer plugins (about 1.8 k weekly downloads for `starlight-md-txt`). Each adds what our 70 lines already do, plus a dependency that must track Starlight's breaking minors |
| pa11y-ci | 5.0.0 | Works (run), but checks only the default colour scheme. The design has two themes, and the spike's first failure was light-only |
| Cloudflare Pages / Netlify | n/a | Better headers and negotiation, plus PR previews. Cost: an account and a secret. Not needed for the stated requirements |

## Risks

1. **Starlight is 0.x and its minors break things.** 0.42 changed the mobile menu markup and the minimum Astro. 0.43 changed the scoped-style strategy (selector specificity) and the theme select. Mitigation: manual Renovate PRs for the `astro` group; a build, link, and two-theme a11y gate; only `Header` and `Footer` overridden.
2. **Astro majors move fast.** 7.0 (June 2026) replaced remark/rehype with Sätteri by default. The design avoids remark and rehype plugins, so such a change does not reach our code.
3. **Website changes wait for a release.** Building from the tag means a marketing fix merged to `main` ships at the next release. The exception is a dispatch from `main` while no entries are pending. This is the content book's choice. If it is too slow, the fallback is to build `website/` from `main` and only the version-sensitive inputs from the tag. That gives up the drift test's guarantee for help text.
4. **First deploy needs a release that contains `website/`.**
5. **Prose drift outside generated regions.** Pages about JSON output shapes and exit codes are hand-written, and no test checks them. Mitigation: the content book's review checklist. Generating them needs machine-readable JSON-output schemas, which is separate scope.
6. **The project-site path breaks root conventions** (`/llms.txt`, `/robots.txt`) until a custom domain exists. See [URL structure](#url-structure).
7. **`.md` as `text/markdown`.** Third-party PRs report that ChatGPT's fetcher rejects `text/markdown` from Pages. `llms.txt` and `llms-full.txt` are `.txt`, so the index and the full text still load. Not verified here.
8. **TypeScript 7 is blocked.** `@astrojs/check` 0.9.12 accepts TypeScript 5 or 6 only. Pinned to 6.0.3 with a Renovate `allowedVersions` rule.
9. **A pnpm bump must update the lockfile too.** pnpm 12 records its own version and checksums in the first document of `pnpm-lock.yaml`. If `packageManager` changes without it, `pnpm install --frozen-lockfile` fails in CI. Renovate updates both. For a bump by hand, run `pnpm install --lockfile-only` in `website/` and commit both files.
10. **axe `experimental` rules are disabled.** One of them (`label-content-name-mismatch`) fails on Starlight's search button. Report it upstream rather than override the component.
11. **The content cache can hide config changes locally.** CI always builds clean.

Effort for the stack, not the content: about 4 days human / 1 day AI-assisted. That covers scaffold, endpoints, theming map, drift test, workflow, and Renovate rules.
