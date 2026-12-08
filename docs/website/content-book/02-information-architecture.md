# 2. Information architecture

[Back to the index](../content-book.md)

## 2.1 Principles

- **One site, two halves.** Marketing pages at the root; documentation under
  `/docs/`. Same header, same search.
- **Diátaxis inside `/docs/`.** The sidebar groups are the four Diátaxis types,
  named for what the reader wants: Get started (tutorial), Guides (how-to),
  Reference, Concepts (explanation). A page is one type; when a page wants to
  be two, split it.
- **Short, stable, lowercase URLs.** Hyphens, no dates, no version in the
  path (the docs track the latest release). A URL never changes once
  published; a moved page leaves a redirect.
- **Every page has a Markdown twin** at the same URL plus `.md`
  (`/docs/quickstart.md`; `/index.md` for `/`). See
  [Agent-facing content](07-agent-content.md).

Personas, short names used below:

| Code | Persona ([`docs/personas.md`](../../personas.md)) |
| --- | --- |
| **SOLO** | Solo crate maintainer |
| **WS** | Workspace maintainer |
| **AGENT** | Coding agent in a worktree |
| **REV** | Reviewer of agent PRs |
| **ALL** | Every persona equally |

## 2.2 Sitemap

### Marketing

| URL | Page | Type | Persona | Copy |
| --- | --- | --- | --- | --- |
| `/` | Home | Marketing | SOLO, AGENT, REV | [Final](03-marketing-pages.md#31-home) |
| `/why` | Why logcraft | Marketing / explanation | SOLO, WS | [Final](03-marketing-pages.md#32-why-logcraft) |
| `/changelog` | Changelog | Reference (generated) | ALL | [Final frame](03-marketing-pages.md#33-changelog) |
| `/404` | Not found | Microcopy | ALL | [Final](08-microcopy.md#81-404-page) |

### Documentation

| URL | Page | Diátaxis | Persona | Copy |
| --- | --- | --- | --- | --- |
| **Get started** | | | | |
| `/docs` | What is logcraft? | Explanation (landing) | ALL | [Spec](04-docs-specs.md#docs) |
| `/docs/install` | Install logcraft | How-to | SOLO, AGENT | [Spec](04-docs-specs.md#docsinstall) |
| `/docs/quickstart` | Quickstart | Tutorial | SOLO | [Final](05-docs-full-copy.md#51-quickstart) |
| **Guides** | | | | |
| `/docs/guides/coding-agents` | Use logcraft from a coding agent | How-to | AGENT | [Final](05-docs-full-copy.md#52-coding-agents-guide) |
| `/docs/guides/add-to-an-existing-project` | Add logcraft to an existing project | How-to | SOLO, WS | [Spec](04-docs-specs.md#docsguidesadd-to-an-existing-project) |
| `/docs/guides/write-an-entry` | Write a good entry | How-to | AGENT, SOLO | [Spec](04-docs-specs.md#docsguideswrite-an-entry) |
| `/docs/guides/enforce-in-ci` | Require entries in CI and git hooks | How-to | SOLO, REV | [Spec](04-docs-specs.md#docsguidesenforce-in-ci) |
| `/docs/guides/skip-a-change` | Skip the entry requirement for a change | How-to | AGENT, REV | [Spec](04-docs-specs.md#docsguidesskip-a-change) |
| `/docs/guides/review-pull-requests` | Review entries in pull requests | How-to | REV | [Spec](04-docs-specs.md#docsguidesreview-pull-requests) |
| `/docs/guides/cut-a-release` | Cut a release | How-to | SOLO | [Spec](04-docs-specs.md#docsguidescut-a-release) |
| `/docs/guides/version-files` | Write the version into your manifests | How-to | SOLO, WS | [Spec](04-docs-specs.md#docsguidesversion-files) |
| `/docs/guides/custom-types` | Customize entry types and headings | How-to | SOLO | [Spec](04-docs-specs.md#docsguidescustom-types) |
| `/docs/guides/editor-validation` | Validate entries in your editor | How-to | SOLO, AGENT | [Spec](04-docs-specs.md#docsguideseditor-validation) |
| **Reference** | | | | |
| `/docs/reference/cli` | CLI overview | Reference | ALL | [Spec](04-docs-specs.md#docsreferencecli) |
| `/docs/reference/cli/init` | `logcraft init` | Reference | SOLO | [Spec](04-docs-specs.md#docsreferenceclicommand-command-pages) |
| `/docs/reference/cli/gen` | `logcraft gen` | Reference | AGENT, SOLO | same |
| `/docs/reference/cli/list` | `logcraft list` | Reference | AGENT | same |
| `/docs/reference/cli/status` | `logcraft status` | Reference | AGENT, SOLO | same |
| `/docs/reference/cli/version` | `logcraft version` | Reference | SOLO | same |
| `/docs/reference/cli/check` | `logcraft check` | Reference | AGENT, REV | same |
| `/docs/reference/cli/agents` | `logcraft agents` | Reference | AGENT | same |
| `/docs/reference/cli/bundle` | `logcraft bundle` | Reference | SOLO | same |
| `/docs/reference/config` | Configuration (`config.yml`) | Reference | SOLO, WS | [Spec](04-docs-specs.md#docsreferenceconfig) |
| `/docs/reference/entry-file` | Entry file format | Reference | AGENT | [Spec](04-docs-specs.md#docsreferenceentry-file) |
| `/docs/reference/version-files` | Supported version files | Reference | SOLO, WS | [Spec](04-docs-specs.md#docsreferenceversion-files) |
| `/docs/reference/json-output` | JSON output | Reference | AGENT | [Spec](04-docs-specs.md#docsreferencejson-output) |
| `/docs/reference/exit-codes` | Exit codes and errors | Reference | AGENT | [Spec](04-docs-specs.md#docsreferenceexit-codes) |
| `/docs/reference/glossary` | Glossary | Reference | ALL | [Spec](04-docs-specs.md#docsreferenceglossary) |
| **Concepts** | | | | |
| `/docs/concepts/how-it-works` | How logcraft works | Explanation | ALL | [Spec](04-docs-specs.md#docsconceptshow-it-works) |
| `/docs/concepts/entries-not-commits` | Why entries and not commit messages | Explanation | SOLO, REV | [Spec](04-docs-specs.md#docsconceptsentries-not-commits) |
| `/docs/concepts/built-for-agents` | Designed for callers without a terminal | Explanation | AGENT, REV | [Spec](04-docs-specs.md#docsconceptsbuilt-for-agents) |
| `/docs/concepts/monorepos` | Monorepos and workspaces | Explanation | WS | [Spec](04-docs-specs.md#docsconceptsmonorepos) |
| `/docs/concepts/decisions` | Design decisions (ADRs) | Explanation (index) | ALL | [Spec](04-docs-specs.md#docsconceptsdecisions) |

### Machine files

| URL | Content |
| --- | --- |
| `/llms.txt` | Index for agents. Exact contents in [Agent-facing content](07-agent-content.md#71-llmstxt). |
| `/llms-full.txt` | Every docs page's Markdown twin concatenated, in sidebar order. |
| `/<page>.md` | Markdown twin of each page. |
| `/schemas/entry.schema.json`, `/schemas/config.schema.json` | Copies of the release tag's schemas, for agents that prefer the site's origin. The canonical URL in modelines stays `raw.githubusercontent.com/mekanics/logcraft/v<version>/schemas/…`. |
| `/sitemap.xml`, `/robots.txt` | Standard. `robots.txt` allows all crawlers, including AI crawlers: the docs exist to be read. |

### Pages deliberately not on the site

| Page | Why not |
| --- | --- |
| Pricing | There is none. MIT, free. Said once on Home and in the FAQ. |
| Blog | No content plan. The changelog page carries release news. |
| Testimonials, "Who uses logcraft" | No verifiable users to name. Revisit when adopters exist and agree to be named. |
| Separate "logcraft for agents" marketing page | The Home agents section plus the Coding agents guide cover it. A third page would repeat them. |
| Contributing | Lives in [`CONTRIBUTING.md`](../../../CONTRIBUTING.md) on GitHub. The footer links to it. |
| Releasing logcraft | [`docs/releasing.md`](../../releasing.md) is for the maintainer, not for users. |

## 2.3 Navigation

### Top nav (every page)

Left: wordmark **logcraft** → `/`. Version badge next to it (see
[Microcopy](08-microcopy.md#86-version-badge)).

Right, in this order:

| Label | Target |
| --- | --- |
| Docs | `/docs` |
| Quickstart | `/docs/quickstart` |
| For agents | `/docs/guides/coding-agents` |
| Why logcraft | `/why` |
| Changelog | `/changelog` |
| GitHub | `https://github.com/mekanics/logcraft` |

Search field between the links and GitHub on desktop; an icon button on
mobile. `/` focuses search.

### Docs sidebar

Groups and their order. Group labels are not links.

1. **Get started**
   - What is logcraft?
   - Install
   - Quickstart
2. **Guides**
   - Use logcraft from a coding agent
   - Add logcraft to an existing project
   - Write a good entry
   - Require entries in CI and git hooks
   - Skip the entry requirement
   - Review entries in pull requests
   - Cut a release
   - Write the version into your manifests
   - Customize entry types and headings
   - Validate entries in your editor
3. **Reference**
   - CLI overview
     - `init`, `gen`, `list`, `status`, `version`, `check`, `agents`, `bundle`
   - Configuration
   - Entry file format
   - Supported version files
   - JSON output
   - Exit codes and errors
   - Glossary
4. **Concepts**
   - How logcraft works
   - Why entries and not commit messages
   - Designed for callers without a terminal
   - Monorepos and workspaces
   - Design decisions

Each docs page ends with a "Next" link chosen by hand in the spec (not
alphabetical), plus "Edit this page on GitHub".

### Footer (every page)

Four columns, then a bottom line. Exact copy in
[Microcopy](08-microcopy.md#83-footer).

| Docs | Guides | Project | For agents |
| --- | --- | --- | --- |
| Quickstart | Coding agents | GitHub | `llms.txt` |
| Install | Require entries in CI | Changelog | `llms-full.txt` |
| CLI reference | Cut a release | Issues | Entry schema |
| Configuration | Add to an existing project | Contributing | Config schema |
| Glossary | Review entries in PRs | License (MIT) | This page as Markdown |

## 2.4 Persona paths

How each persona moves through the site. Every path reaches a working
command within two clicks of the landing page.

| Persona | Lands on | Then | Done when |
| --- | --- | --- | --- |
| SOLO | `/` | Install → Quickstart → Add to an existing project → Cut a release | First release bundled without editing `CHANGELOG.md` |
| WS | `/` or search "monorepo" | Monorepos and workspaces → Version files → Configuration | Knows what works today, and that #68 tracks the rest |
| AGENT | `/llms.txt` or `AGENTS.md` | Coding agents guide (`.md`) → `gen` / `check` reference → JSON output | Entry created, `check` exits 0 |
| REV | `/` (agents section) | Review entries in pull requests → Require entries in CI | CI gates presence; review covers wording |
