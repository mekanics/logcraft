# 8. Microcopy

[Back to the index](../content-book.md)

Final copy. Labels are sentence case. No exclamation marks, no emoji, no
"Oops".

---

## 8.1 404 page

- **`<title>`**: `Page not found — logcraft`
- **Meta**: `noindex`
- **HTTP status**: 404 (not a 200 with a "not found" body)

[H1]

# No page at this address

The page may have moved, or the link may have a typo. If you followed a link
from this site, [report the broken link on GitHub](https://github.com/mekanics/logcraft/issues/new?title=Broken%20link%20on%20the%20website).

[Search field, focused on load, placeholder from 8.2]

Or go to:

- [Docs home](/docs)
- [Quickstart](/docs/quickstart)
- [CLI reference](/docs/reference/cli)
- [Use logcraft from a coding agent](/docs/guides/coding-agents)

[Builder note: if the missing path ends in `.md`, show the same page with one
extra line under the H1: "Every page's Markdown version is listed in
[/llms.txt](/llms.txt)." Keep the 404 status; do not redirect a missing
`.md` URL to HTML.]

## 8.2 Search

| Element | Copy |
| --- | --- |
| Field placeholder | `Search docs` |
| Field accessible name | `Search the logcraft docs` |
| Keyboard hint (desktop, inside the field, right-aligned) | `/` |
| Result count (screen readers, live region) | `{n} results for "{query}"` · `1 result for "{query}"` |
| Result group labels | `Guides`, `Reference`, `Concepts`, `Get started` |
| Empty state title | `No results for "{query}"` |
| Empty state body | `Try a command name such as check or bundle, a config key such as entry_required, or an error message.` |
| Empty state links | `Browse the CLI reference` → `/docs/reference/cli` · `Read the glossary` → `/docs/reference/glossary` |
| Error state | `Search is not available right now. The docs sidebar lists every page.` |
| Loading (only if over 300 ms) | `Searching…` |

Search indexes headings, body text, code blocks, and error messages from
captured output, so pasting an error finds its page.

Synonyms the index maps to logcraft terms (so the reader's word finds the
glossary's word): `fragment`, `changeset`, `news fragment` → entry;
`changelog policy`, `require changelog` → entry requirement; `release notes`
→ bundle, changelog; `skip changelog`, `no changelog` → `Changelog: skip`
trailer; `monorepo` → Monorepos and workspaces.

## 8.3 Footer

Four columns (links from
[Information architecture](02-information-architecture.md#footer-every-page)),
then the bottom line.

Column headings: `Docs`, `Guides`, `Project`, `For agents`.

"For agents" column, exact link labels:

- `llms.txt` → `/llms.txt`
- `llms-full.txt` → `/llms-full.txt`
- `Entry schema` → `/schemas/entry.schema.json`
- `Config schema` → `/schemas/config.schema.json`
- `This page as Markdown` → the current page's `.md` twin

Bottom line, left:

`logcraft is MIT-licensed. This site documents logcraft {version}.`

Bottom line, right:

`Source on GitHub` → `https://github.com/mekanics/logcraft`

No copyright year that needs yearly edits, no "Made with ♥", no newsletter
form.

## 8.4 Code block buttons

| Element | Copy |
| --- | --- |
| Copy button, idle (visible label on hover/focus; accessible name always) | `Copy` · accessible name `Copy code` |
| Copy button on a `console` block | `Copy commands` · accessible name `Copy commands without output` |
| After copying (2 seconds, announced to screen readers) | `Copied` |
| Copy failed | `Press Ctrl+C to copy` (`⌘C` on macOS) and select the block text |
| Language label (top-left, small) | the fence language: `sh`, `console`, `yaml`, `json`, `powershell` |

Blocks with omitted content never get a copy button (see
[Formatting rules](01-principles-and-voice.md#code-blocks)).

## 8.5 Page actions

Top right of every docs page, in this order:

| Element | Copy | Target |
| --- | --- | --- |
| Copy as Markdown | `Copy page as Markdown` → after click `Copied` | the twin's content |
| Open Markdown | `View as Markdown` | `/<page>.md` |
| Edit | `Edit this page on GitHub` | the source file in the site repository at `main` |

Bottom of every docs page:

- `Next: {page title}` → the spec's Next link
- `Last updated {YYYY-MM-DD}` (last commit date of the source file)
- `Was something wrong or missing on this page? Open an issue` → GitHub new
  issue with the title prefilled `Docs: {page title}` and the page URL in the
  body.

For a generated page (CLI reference, glossary, changelog, ADR list), the edit
link reads `Edit the source of this page` and points at the source file named
in the page's spec (for example `src/main.rs` for `--help` text,
`docs/glossary.md` for the glossary), because editing the generated page would
be overwritten.

## 8.6 Version badge

Next to the wordmark in the header, and as the "Applies to" line on docs pages.

| Element | Copy |
| --- | --- |
| Badge text | `v{version}` |
| Badge accessible name | `logcraft version {version}, view the changelog` |
| Badge link | `/changelog` |
| Docs page line (under the H1) | `Applies to logcraft {version}` |
| Next release callout label | `Next release` with body `On main, not in {version} yet.` followed by the issue link |
| Planned callout label | `Planned (#NN)` |

The version comes from the release tag the site is built from. It is never
typed by hand.

## 8.7 Callout labels

| Callout | Label | Accessible role |
| --- | --- | --- |
| Note | `Note` | `note` |
| Important | `Important` | `note` |
| Planned | `Planned (#NN)` | `note` |
| Next release | `Next release` | `note` |

## 8.8 Buttons and links used across the site

| Context | Copy |
| --- | --- |
| Primary CTA | `Install logcraft` |
| Secondary CTA | `Try the quickstart` |
| GitHub link (header) | `GitHub` |
| GitHub link (in body) | `View the source on GitHub` |
| Skip link (first focusable element) | `Skip to content` |
| Theme toggle accessible name | `Switch to dark theme` / `Switch to light theme` |
| Mobile menu button | `Menu` / `Close menu` |
| Sidebar toggle (mobile docs) | `Docs navigation` |

Never use: `Get started`, `Learn more`, `Click here`, `Read more`, `Let's go`.
