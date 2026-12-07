# Design System — logcraft website, Direction B: "The release ledger"

> Status: competing direction, for comparison with Direction A. Not yet the
> project's style contract. If chosen, promote this file to the repo-root
> `DESIGN.md` and `tokens.css` to the docs theme.
>
> Files: [`tokens.css`](./tokens.css) (tokens only) ·
> [`preview.html`](./preview.html) (home, docs page, changelog page, search
> and 404 specimens; open it directly in a browser, light/dark toggle in the
> masthead).

## 1. Concept

**The changelog is a published record, and the site is set like one.** A
ledger is the oldest interface for "many hands, one record": each line is
written by whoever did the work, signed, dated, and ruled off; at the end of a
period the bookkeeper draws a double rule under the entries and carries the
total forward. That is exactly what logcraft does. `gen` writes a signed line,
`check` refuses a page with a missing line, `bundle` draws the double rule and
carries the version forward.

So the layout carries the story rather than an illustration:

- **The margin column.** Every page has a narrow left column, separated from
  the body by a double red margin rule, like ruled account paper. It holds the
  folio number, dates, versions and other metadata, the way a ledger keeps
  dates and folio references out of the body.
- **The signed line.** Entries are shown as ruled rows: date, type and bump,
  the user-facing title, the entry file name under it, and a signature.
- **The closing rule.** A double rule in register red marks a release. It
  appears in only three places: under the hero ledger ("Bundled as 1.5.0"), under
  each release on the changelog page, and in the mark. Nothing else on the site
  uses a double accent rule, so it always means "released".
- **Carbon.** Machine output (terminal blocks) is set on a dark carbon
  surface in both themes. Files you write (YAML, config) are set on paper.
  Readers can tell what they type from what the machine prints.

### Who it is for (from `docs/personas.md`)

| Persona | What they need from the site | How this direction serves it |
| --- | --- | --- |
| Alexandre, solo crate maintainer | Install, one `gen`, one `bundle`, no ceremony | The hero holds the one-line install. Fol. 3 shows the whole loop in four ruled steps with real output. Nothing is hidden behind tabs. |
| Alexandre, workspace maintainer | To know where config ends and convention begins | The docs use a measured, readable layout with ledger tables for config keys and version files, and § numbers for linking to sections. |
| Coding agent in a worktree | Exact flags, exit codes, JSON shapes, no prose to guess from | "For agents" callouts (double ink rule) on every reference page. Exit-code tables with large numerals. JSON shown verbatim. Copy buttons on terminal blocks copy only the commands, never the `$` prompt or the output. |
| Alexandre, reviewer of agent PRs, often on a phone | To read an entry as the user-facing summary | The entry row is the hero. The changelog page shows author signatures. Layouts hold at 360px: the ledger rows stack and keep the signature. |

The emotional target: **trust and permanence, not speed.** Changelog tooling
usually sells automation; logcraft sells a record nobody has to fix later.

## 2. Decisions made unattended

The `design-foundation` method asks the user questions. This run was
unattended, so I answered them from the brief and recorded the answers here:

| Question | Answer used |
| --- | --- |
| What is it for, and who is the primary user? What should a first visit feel like? | A conflict-free changelog CLI for repos where humans and coding agents work in parallel. Primary readers are maintainers evaluating it and agents reading its docs. The first visit should feel like **authority and craft**, as in a well-set reference work. |
| Which creative risks to take? | All four listed in §4. The brief asks for a crafted editorial direction, and the risks are what make it one. |
| Want an HTML preview? | Yes: `preview.html` in this folder, not `/tmp` (the brief restricts writes to `docs/website/design-b/`). |
| Write `DESIGN.md` at the repo root and an astack session artifact? | No. The brief restricts writes to this folder. This file replaces both. |

## 3. Landscape

| Product | Typography | Primary colour | Density | Distinctive trait |
| --- | --- | --- | --- | --- |
| Keep a Changelog (keepachangelog.com) | Muli (sans) + Source Code Pro | Vermilion `#E05735`, warm cream `#FEECD3` accents | Balanced, single document | Is the format logcraft writes. It reads as a manifesto, not a product page. |
| git-cliff (git-cliff.org) | Docusaurus defaults (system sans) | Framework default | Sparse | Centred hero with a GIF, a three-column feature grid and a "Get Started" button: the category template. |
| towncrier (readthedocs) | Furo Sphinx theme (system sans) | Furo blue | Balanced docs | Docs only, no marketing surface. |
| changesets | README and docs site, butterfly emoji as the brand | Framework default | Sparse | The emoji mascot carries the brand. |
| release-please | GitHub README only | n/a | n/a | No site; the README is the product page. |
| mdBook-based Rust CLI docs (common default) | Open Sans + Source Code Pro | Navy/blue links | Dense | Recognisably "a Rust tool"; little identity of its own. |

**Convergence:** a sans-serif, a cool or framework-default accent, a dark
terminal or GIF in the hero, a three-up feature grid, and docs that look like
whatever theme they ship with.

**Gap:** nobody treats the changelog as an artifact worth typesetting. Nobody
uses a serif. Nobody shows *who* wrote each line, though "many authors" is the
whole problem. Only Keep a Changelog has warmth, and it has no product to sell.

## 4. Safe choices and creative risks

**Safe** (keeps the site literate in its category):

- A monospace face for code and CLI output, with a dark terminal block.
- A three-column docs layout (sidebar, content, on-page TOC) that any docs
  framework can render.
- Plain ruled reference tables for commands, flags and config keys.
- System font fallbacks in every stack. The site reads fine before the web
  fonts load.

**Creative risks** (deliberate):

1. **Serif text face for documentation body copy** (Source Serif 4).
   *Why:* the record should read like one, and Source Serif 4's optical sizes
   are built for screen text from 8 to 60pt. *Cost:* some developers read
   serif docs as "not technical". *Escape hatch:* `--lc-font-text` can be swapped
   for Source Sans 3, its superfamily sibling with matching metrics, without
   touching layout.
2. **A heavy Clarendon slab for display** (Besley). Clarendon was the face of
   19th-century ledgers, bills and printed records. *Cost:* it is loud at 850
   weight. Hold it to h1, h2, version numerals and the wordmark, never body
   text or UI.
3. **Register red as the only accent, shared with "danger".** Ledger paper is
   ruled in red, and red ink marks corrections and totals. *Cost:* red is also
   the conventional error colour, and its hue family is the same as Keep a
   Changelog's vermilion. *Mitigation:* links are ink with a red underline,
   not red text. Danger is always labelled (`Danger`, `exit 1`, `FAILED`).
   Our red is a deep madder (`#A3301C`), not KaC's bright orange, and it is
   used as ruling ink, not as a brand fill.
4. **Layout as metaphor:** the margin column with its double red rule, folio
   numbers ("Fol. 1") in place of section eyebrows, and the closing double rule
   as the release mark. *Cost:* it spends horizontal space (11rem) on
   metadata. Below 640px the margin column collapses into one inline line:
   a short double rule, the folio number, then the label.

## 5. Typography

All three families are under the **SIL Open Font License 1.1**, free for
commercial use, self-hostable, and available on Google Fonts and as
`@fontsource` packages.

| Role | Family | Source | Weights used | Why |
| --- | --- | --- | --- | --- |
| Display: h1, h2, h3, version numerals, wordmark, folio numbers | **Besley** (Owen Earl, indestructible type) | github.com/indestructible-type/Besley · `@fontsource-variable/besley` · Google Fonts | 500 italic, 600, 700, 850 | A Clarendon revival: the typeface of ledgers and printed records. Its italic works as a "signature". |
| Text and UI: prose, nav, sidebar, buttons, tables | **Source Serif 4** (Frank Grießhammer, Adobe) | github.com/adobe-fonts/source-serif · `@fontsource-variable/source-serif-4` · Google Fonts | 400, 600; `opsz` axis automatic | Optical sizes make 15px sidebar text and 19px prose both comfortable. Supports oldstyle and lining figures. |
| Code and ledger data: code, terminal, dates, file names, column heads, labels | **IBM Plex Mono** (Mike Abbink, Bold Monday, IBM) | github.com/IBM/plex · `@fontsource/ibm-plex-mono` · Google Fonts | 400, 500, 600, 400 italic | Its slab-like serifs sit well beside Besley. Clear 0/O and 1/l/I, which matters for versions and hashes. |

Fallback stacks are in `tokens.css`. Besley falls back to Rockwell, Roboto Slab,
then Georgia. Source Serif 4 falls back to Iowan Old Style, then Georgia. Plex
Mono falls back to `ui-monospace`, SF Mono, Menlo, then Consolas.

### Scale

A major third (1.25) for text sizes, and fluid display sizes that clamp
between 360px and 1280px viewports.

| Token | Size | Face / weight / leading | Use |
| --- | --- | --- | --- |
| `--lc-text-4xl` | 46 → 96px | Besley 850, 1.02, −0.025em | Home hero only |
| `--lc-text-3xl` | 40 → 64px | Besley 850, 1.0 | "Bundled as 1.5.0", 404 numeral |
| `--lc-text-2xl` | 32 → 44px | Besley 700, 1.15, −0.015em | Docs h1, home h2, release numerals |
| `--lc-text-xl` | 26 → 32px | Besley 700, 1.15 | Docs h2 |
| `--lc-text-lg` | 24px | Besley 700 / 500 italic | h3, ledger caption, folio numbers |
| `--lc-text-md` | 19px | Source Serif 4 400, 1.62 | Marketing prose, lede, buttons |
| `--lc-text-base` | 17px | Source Serif 4 400, 1.62 | Docs prose, callouts |
| `--lc-text-sm` | 15px | Source Serif 4 400, 1.4 | Nav, sidebar, TOC, table cells |
| `--lc-text-xs` | 13px | Plex Mono 400 | Terminal and code, dates, file names, metadata |
| `--lc-text-2xs` | 12px | Plex Mono 500, caps +0.08em | Column heads, callout labels, group headings |

Rules:

- **Italic in Besley means a human voice:** the second clause of every
  headline ("Many hands, *one record.*") and human signatures.
- **Numerals:** versions use lining figures (`.num`, `font-variant-numeric:
  tabular-nums lining-nums`). Prose keeps Source Serif's default figures.
- **Uppercase is mono-only.** Uppercase appears only in 12px Plex Mono
  labels, never in serif text or headings.
- Measure: prose is capped at `--lc-measure` (68ch). Hero deck at 52ch.
- `text-wrap: balance` on headings, `pretty` on ledes.

## 6. Colour

One chromatic accent ("register red"), warm neutrals, and two muted semantic
hues that appear only in labels and syntax.

| Token | Light ("paper") | Dark ("lamplight") | Usage |
| --- | --- | --- | --- |
| `--lc-paper` | `#F4EFE4` | `#16130F` | Page background |
| `--lc-paper-raised` | `#FBF8F1` | `#1F1B16` | Code blocks, cards, search dialog, menus |
| `--lc-paper-sunk` | `#EBE4D5` | `#100E0B` | Inline code, active sidebar item, kbd, preview band |
| `--lc-ink` | `#1C1915` | `#ECE3D1` | Body text, headings, primary button fill |
| `--lc-ink-2` | `#4A4339` | `#BFB4A0` | Secondary text, lede, nav |
| `--lc-ink-3` | `#665D50` | `#A39886` | Metadata, captions, labels, TOC, line numbers |
| `--lc-rule` | `#D9CFBD` | `#332D25` | Hairlines (decorative) |
| `--lc-rule-strong` | `#BFB29C` | `#4D4438` | Table head rule, card border, leaders |
| `--lc-rule-margin` | `#C2705C` | `#8A4A36` | The double red margin line (decorative) |
| `--lc-border-control` | `#8C8070` | `#7D7262` | Input and secondary button outlines (3:1+) |
| `--lc-accent` | `#A3301C` | `#EC8A6C` | Register red: folio numbers, version numerals, closing rule, link underline, focus ring |
| `--lc-accent-hover` | `#842412` | `#F3A68D` | Hover and pressed accent |
| `--lc-accent-wash` | `#F1DCCB` | `#3A2A21` | Selection, highlighted row, selected search result |
| `--lc-on-accent` / `--lc-on-ink` | `#FBF8F1` / `#F4EFE4` | `#16130F` / `#16130F` | Text on accent and ink fills |
| `--lc-success` | `#2D6249` (verdigris) | `#86C29E` | Tip label, string syntax |
| `--lc-warning` | `#7F5408` (ochre) | `#DDAA52` | Caution label |
| `--lc-danger` | = accent | = accent | Danger label; always paired with a word |
| `--lc-carbon` | `#1F1B17` | `#0D0B09` | Terminal surface |
| `--lc-carbon-ink` / `-ink-2` | `#ECE4D4` / `#B1A794` | `#ECE3D1` / `#ADA390` | Terminal command / output |
| `--lc-carbon-accent` / `-ok` / `-warn` | `#EE8E72` / `#8FC7A6` / `#E3B25E` | same | Terminal errors / OK / `[dry-run]` and exit 2 |

### Dark is "lamplight", not an inversion

- The paper becomes the brown-black of a bound ledger cover, not a grey.
- The accent moves from deep madder to a lighter vermilion. Madder on black
  vibrates and fails contrast; vermilion reads as red ink under a lamp.
- The terminal goes **darker** than the page (`#0D0B09` on `#16130F`). It
  does not flip to light, so "machine output is carbon" holds in both themes.
- Shadows go nearly black, and overlays get a 1px `--lc-rule-strong` outline,
  because a shadow alone is invisible on a dark page.
- Primary buttons are light ink on dark paper: still ink-filled, which keeps
  the meaning without the glare of a red fill.
- The margin rule dims to `#8A4A36` so the double line does not glow beside
  the body text.

### Contrast (WCAG 2.2 AA), every text/background pair used

Computed with the WCAG relative-luminance formula. AA needs 4.5:1 for normal
text and 3:1 for large text and UI boundaries. **Every pair passes as normal
text**; the lowest is `ink-3` on `accent-wash` (4.82:1 dark, 4.88:1 light).

#### Light

| Foreground | Background | Ratio | Used for |
| --- | --- | ---: | --- |
| ink `#1C1915` | paper `#F4EFE4` | 15.27 | Body text, headings |
| ink | raised `#FBF8F1` | 16.51 | Code text, card text |
| ink | sunk `#EBE4D5` | 13.83 | Inline code, active sidebar item |
| ink | wash `#F1DCCB` | 13.21 | Selected search result, highlighted row |
| ink-2 `#4A4339` | paper | 8.51 | Secondary text, lede, nav |
| ink-2 | raised | 9.20 | Card body, code-bar label |
| ink-2 | sunk | 7.71 | Inline code inside a lede, sidebar hover, preview band |
| ink-2 | wash | 7.36 | Secondary text in a highlighted row |
| ink-3 `#665D50` | paper | 5.64 | Metadata, captions, labels, TOC |
| ink-3 | raised | 6.10 | Line numbers, code comments, search paths |
| ink-3 | sunk | 5.11 | Metadata on sunk surfaces |
| ink-3 | wash | 4.88 | Search result path on the selected row |
| accent `#A3301C` | paper | 6.11 | Folio numbers, version numerals, link hover, danger label |
| accent | raised | 6.61 | Literal syntax tokens |
| accent | wash | 5.29 | Match highlight in the selected search result |
| accent-hover `#842412` | paper | 8.17 | Hovered accent |
| success `#2D6249` | paper | 6.20 | Tip label |
| success | raised | 6.70 | String syntax tokens |
| warning `#7F5408` | paper | 5.77 | Caution label |
| on-ink `#F4EFE4` | ink | 15.27 | Primary button label |
| on-accent `#FBF8F1` | accent | 6.61 | Primary button label, hovered |
| carbon-ink `#ECE4D4` | carbon `#1F1B17` | 13.54 | Terminal commands |
| carbon-ink-2 `#B1A794` | carbon | 7.19 | Terminal output, prompt, bar label |
| carbon-accent `#EE8E72` | carbon | 7.13 | Terminal errors, `exit 1` |
| carbon-ok `#8FC7A6` | carbon | 8.87 | Terminal OK, `exit 0` |
| carbon-warn `#E3B25E` | carbon | 8.80 | `[dry-run]`, `exit 2` |
| ink | diff-add row `#E6E9E0` | 14.26 | Added lines in code blocks |
| ink | diff-del row `#F2E4DC` | 14.10 | Conflicted lines in code blocks |
| accent | diff-del row | 5.64 | Conflict markers |
| ink-3 | diff-add row | 5.27 | Line number on an added line |

Non-text (1.4.11, 3:1): border-control on paper 3.37, on raised 3.64; focus
ring (accent) on paper 6.11, on raised 6.61.

#### Dark

| Foreground | Background | Ratio | Used for |
| --- | --- | ---: | --- |
| ink `#ECE3D1` | paper `#16130F` | 14.53 | Body text, headings |
| ink | raised `#1F1B16` | 13.43 | Code text, card text |
| ink | sunk `#100E0B` | 15.12 | Inline code, active sidebar item |
| ink | wash `#3A2A21` | 10.75 | Selected search result, highlighted row |
| ink-2 `#BFB4A0` | paper | 9.04 | Secondary text, lede, nav |
| ink-2 | raised | 8.36 | Card body, code-bar label |
| ink-2 | sunk | 9.41 | Inline code inside a lede, sidebar hover, preview band |
| ink-2 | wash | 6.69 | Secondary text in a highlighted row |
| ink-3 `#A39886` | paper | 6.52 | Metadata, captions, labels, TOC |
| ink-3 | raised | 6.03 | Line numbers, code comments, search paths |
| ink-3 | sunk | 6.78 | Metadata on sunk surfaces |
| ink-3 | wash | 4.82 | Search result path on the selected row |
| accent `#EC8A6C` | paper | 7.42 | Folio numbers, version numerals, link hover, danger label |
| accent | raised | 6.86 | Literal syntax tokens |
| accent | wash | 5.49 | Match highlight in the selected search result |
| accent-hover `#F3A68D` | paper | 9.39 | Hovered accent |
| success `#86C29E` | paper | 9.01 | Tip label |
| success | raised | 8.34 | String syntax tokens |
| warning `#DDAA52` | paper | 8.77 | Caution label |
| on-ink `#16130F` | ink | 14.53 | Primary button label |
| on-accent `#16130F` | accent | 7.42 | Primary button label, hovered |
| carbon-ink `#ECE3D1` | carbon `#0D0B09` | 15.41 | Terminal commands |
| carbon-ink-2 `#ADA390` | carbon | 7.88 | Terminal output, prompt, bar label |
| carbon-accent `#EE8E72` | carbon | 8.18 | Terminal errors, `exit 1` |
| carbon-ok `#8FC7A6` | carbon | 10.19 | Terminal OK, `exit 0` |
| carbon-warn `#E3B25E` | carbon | 10.10 | `[dry-run]`, `exit 2` |
| ink | diff-add row `#292C24` | 11.13 | Added lines in code blocks |
| ink | diff-del row `#34261F` | 11.42 | Conflicted lines in code blocks |
| accent | diff-del row | 5.83 | Conflict markers |
| ink-3 | diff-add row | 5.00 | Line number on an added line |

Non-text: border-control on paper 3.93, on raised 3.63; focus ring on paper
7.42, on raised 6.86.

Never use `ink-3` for body copy, and never put coloured text on `carbon`
except the four `carbon-*` tokens.

## 7. Spacing

Base unit 4px; vertical rhythm moves in 8px (half a prose line).

| Token | px | Alias | Typical use |
| --- | ---: | --- | --- |
| `--lc-space-1` | 4 | | Icon-to-label gap, row-gap in stacked ledger rows |
| `--lc-space-2` | 8 | `xs` | Inline gaps, table caption padding |
| `--lc-space-3` | 12 | | Table cell padding, sidebar link padding |
| `--lc-space-4` | 16 | `sm` | Paragraph spacing, code block padding |
| `--lc-space-5` | 24 | `md` | Gaps between cards and columns, callout margins |
| `--lc-space-6` | 32 | | Step padding, article top padding |
| `--lc-space-7` | 48 | `lg` | Body indent from the margin rule, docs h2 margin |
| `--lc-space-8` | 64 | | Folio top padding |
| `--lc-space-9` | 96 | `xl` | Folio bottom padding |
| `--lc-space-10` | 128 | | Reserved |

`--lc-ledger-row` is 44px: the minimum ruled-row height and the minimum touch
target. Every button, toggle, disclosure and copy target is at least 40px
(icon buttons) or 44px (text buttons).

## 8. Grid and breakpoints

- **Frame:** `--lc-container` is 1280px max, with a fluid `--lc-gutter` from
  16 to 40px.
- **Marketing pages:** a two-column grid, `--lc-margin-col` (11rem) and then
  the body, with the double margin rule on the column edge. Inside the body,
  content uses simple 2-up grids (`minmax(0,1fr)` twice), never three equal
  cards.
- **Docs pages:** `--lc-sidebar` (16rem) │ article (max 46rem text block) │
  `--lc-toc` (13rem). The margin rule sits between sidebar and article, so the
  sidebar plays the ledger's index column.
- **Changelog page:** a margin column widened to 13rem for version numerals.

| Name | Min width | Changes |
| --- | --- | --- |
| base | 360px | Single column. The margin column becomes an inline label row. Ledger rows stack. Nav goes into a "Menu" disclosure. The search button shows only its icon. |
| `sm` | 640px (40rem) | The margin column and its double rule appear. |
| `md` | 960px (60rem) | Nav links inline. Docs sidebar visible. Hero and step grids go two-up. |
| `lg` | 1200px (75rem) | On-page TOC column. § numbers hang in the docs gutter. |
| `xl` | 1440px (90rem) | No new layout; the container stops growing at 1280. |

The hero ledger switches between row grid and stacked rows with a **container
query** (`@container (max-width: 44rem)`), so it works wherever it is placed,
including a narrow docs column.

## 9. Radius, borders, elevation

| Token | Value | Use |
| --- | --- | --- |
| `--lc-radius-0` | 0 | Rules, tables, ledger, callouts, sidebar |
| `--lc-radius-1` | 2px | Buttons, inputs, code and terminal blocks, kbd, inline code |
| `--lc-radius-2` | 4px | Bottom corners of cards, menus and the search dialog (the top edge is a straight 2px ink rule) |
| `--lc-hairline` | 1px | Row and section rules |
| `--lc-rule-heavy` | 2px | Table top rule, card and dialog top edge, the start of a step list |
| `--lc-rule-double` | 6px `double` | Two 2px lines 2px apart. **Accent:** the release mark only. **Ink:** the footer top and the "For agents" callout. **Margin red, 3px:** the margin rule. |
| `--lc-shadow-overlay` | soft 24px drop | Search dialog and menus only. Paper does not float; cards and code blocks have no shadow. |

Rule hierarchy follows bookkeeping: a heavy single rule opens a table, hairlines
separate rows, a single ink rule closes it, and a double rule closes a period.

## 10. Motion

- **Principle:** minimal and functional, with one signature moment.
- **Durations:** 120ms for hover and colour, 200ms for copy feedback and
  disclosures, 320ms for dialogs and drawers. Easing `--lc-ease-pen`
  `cubic-bezier(.2,.7,.2,1)`.
- **The signature:** on the home page only, the five ledger rows ink in one
  after another (opacity and a 6px rise, 70ms stagger). Then the closing rule
  draws left to right (`scaleX`, 560ms) and "Bundled as 1.5.0" appears. It runs
  once, under 1.5s, and never on scroll.
- **`prefers-reduced-motion: reduce`:** all duration tokens become 0ms, and the
  ledger and rule animations are not attached at all (they sit inside
  `@media (prefers-reduced-motion: no-preference)`). Smooth anchor scrolling is
  also only enabled under `no-preference`.
- No parallax, no scroll-triggered reveals, no hover lifts.

## 11. Iconography

- Use a typographic glyph wherever one exists: § for section numbers, † for
  agent signatures, → for "leads to", − and + for disclosures, and key names
  spelled out ("Enter", "Esc").
- UI icons: a minimal set of 1.5px stroke, square-capped, mitred icons on a
  24px grid, rendered at 16px or 20px: search, copy, check, sun, moon,
  GitHub, menu, agent (a small square head), warning, info. To grow the set,
  use **Lucide** (ISC licence) with `stroke-linecap: square;
  stroke-linejoin: miter` to match.
- No filled icons, no duotone, no emoji, no illustration. The ledger is the
  illustration.
- Icons inherit `currentColor` and are always `aria-hidden` next to a text
  label, or the control has an `aria-label`.

## 12. Wordmark and mark

- **Wordmark:** `logcraft` in lowercase Besley 700, −0.01em tracking, 24px in
  the masthead. In the masthead it is followed by a hairline and the current
  version in Plex Mono 12px `ink-3` (`│ 0.2.0`), like a volume number on a
  spine.
- **Mark, "the closed l":** a slab-serif lowercase *l* standing on a double
  rule in register red: the first letter of *log*, ruled off as released. It
  is built from rectangles (`<symbol id="mark">` in the preview, 32×32 grid:
  stem plus slab serifs in `currentColor`, and two 1.75px accent bars). It
  survives at 16px as a favicon: a dark stroke over two red lines.
- **Lock-up:** mark plus wordmark, gap 8px, vertically centred. **Clear space:**
  the height of the *l* stem on every side. **Minimum size:** mark 16px,
  lock-up 96px wide.
- **Don't:** recolour the double rule, set the wordmark in any other face,
  add a tagline inside the lock-up, or put the mark in a rounded square.

## 13. Components

All specs use tokens. Every interactive element gets the focus ring
(`2px solid --lc-focus`, `2px` offset).

**Top nav (masthead).** Sticky, 64px tall, `paper` background, hairline rule
at the bottom. Left: the lock-up. Then four Source Serif 15px links
(Docs, Why logcraft, Install, Changelog) in `ink-2`. Hover adds a
`rule-strong` underline 2px below. The current page gets `ink` text and a 2px
accent underline. Right: the search button (raised, `border-control` outline,
Plex Mono 13px placeholder "Search docs", `/` kbd hint), the theme toggle
(40px icon button, `aria-label` names the theme it switches *to*), and GitHub.
Below 960px the links move into a `<details>` "Menu" panel (raised, 2px ink
top rule, links at 19px with hairlines between). Below 640px the search
button shows only its icon and the version number hides.

**Docs sidebar.** Groups are headed in 12px mono caps `ink-3`: Start here,
Guides, Reference, Project. Links are Source Serif 15px `ink-2` with 5px × 12px
padding and a 2px transparent left border. Hover uses a `paper-sunk`
background. The current page gets `ink` text, weight 600, a `paper-sunk`
background and an accent left border. Command pages are listed in Plex Mono
13px under "Commands", indented with a hairline guide. The sidebar is sticky
and scrolls on its own. Below 960px it becomes a "Docs menu" disclosure at the
top of the article.

**On-page TOC.** "On this page" in 12px mono caps. An `ol` with a hairline left
rule; links are 15px `ink-3`. The active section gets `ink` text and a 2px
accent bar over the hairline (set with `aria-current="true"` by the
framework's scroll spy). Below it, behind a hairline: "Found a mistake? Open an
issue". Below 1200px it becomes an "On this page" disclosure under the
page title.

**Code block (files).** Raised surface, 1px `rule-strong` border, radius 2px.
The bar holds the **file path** in Plex Mono 12px `ink-2` and the language in
`ink-3` ("· yaml"), plus the Copy button. Line numbers come from a CSS
counter in a 2.25rem gutter, separated from the code by the 3px double margin
rule (the ledger motif, small scale). Numbers are `user-select: none` and
never copied. Diff states: `.add` is a 10% verdigris tint with a `+` in the
gutter; `.del` is a 10% accent tint. Syntax is restrained: keys `ink`, strings
`success`, literals and booleans `accent`, comments `ink-3` italic,
punctuation `ink-3`. Long lines scroll horizontally, and the `pre` is
focusable (`tabindex="0"`) so keyboard users can scroll it.

**Copy button.** A ghost button: 32px tall, Plex Mono 12px, icon plus the word
"Copy". On success: the icon becomes a check, the label "Copied", the colour
`success` (`carbon-ok` on terminals), and a polite live region announces
"Copied to clipboard". It resets after 2s. If the Clipboard API fails, the
code is selected and the label says "Selected", with a live message telling
the reader to copy with the keyboard. **Terminal blocks copy only the `.cmd`
spans, joined by newlines: never the `$` prompt, never the output.**

**Terminal block (machine output).** `carbon` surface in both themes, radius
2px, no border. The bar holds context in Plex Mono 12px `carbon-ink-2`: a cwd
and branch ("~/acme-api · feat/123-dark-mode"), "CI · pull request #131", or
"worktree agent-wt4 · stdin is not a TTY". Prompt `$` in `carbon-ink-2`
(unselectable), commands in `carbon-ink` 500, output in `carbon-ink-2`,
errors in `carbon-accent`, `[dry-run]` in `carbon-warn`, OK in `carbon-ok`.
An optional footer shows the **exit status**, right-aligned: `exit 0`
(ok), `exit 1 · a rule failed` (accent), `exit 2 · could not check` (warn).
Exit codes are part of logcraft's contract, so the site shows them. Install
and other copy-paste blocks use `.term--wrap`, which wraps long commands
instead of scrolling.

**Callouts (marginal notes).** No filled boxes. Each is a left rule plus a
12px mono caps label with a 16px icon, then body text at 17px.

| Variant | Rule | Label colour | Label |
| --- | --- | --- | --- |
| Note | 2px `rule-strong` | `ink-2` | Note |
| Tip | 2px `success` | `success` | Tip |
| Caution | 2px `warning` | `warning` | Caution · *topic* |
| Danger | 2px `danger` | `danger` | Danger · *topic* (always says what breaks) |
| **For agents** | **6px double `ink`** | `ink` | For agents |

"For agents" is logcraft-specific (ADR-013). It appears on every command
reference page and holds the non-interactive invocation, the JSON flag and the
exit-code behaviour.

**Tables (ledger tables).** Full width, collapsed. The head row has a 2px `ink`
top rule, a 1px `rule-strong` bottom rule, and 12px mono caps `ink-3`. Body
cells are Source Serif 15px with 12px vertical padding and hairline rows. The
last row closes with a 1px `ink` rule. No zebra stripes. Flag and key columns
use inline code and never wrap. An exit-code column uses Besley 850 at 24px
(`.exit`). A highlighted row (`.is-us` in the comparison) gets a `wash`
background and a 2px accent inset bar. Wide tables sit in a focusable
`role="region"` wrapper with an `aria-label`, and scroll horizontally on
small screens.

**Buttons.** Height 44px, 24px horizontal padding, Source Serif 600 at 19px,
radius 2px. *Primary:* `ink` fill with `on-ink` text; on hover it switches to
the `accent` fill with `on-accent` text (the stamp turns red). *Secondary:*
transparent with a `border-control` outline; on hover, an `ink` outline and
`paper-sunk` fill. Active: a 1px downward press. *Text link with arrow:*
600-weight ink text with a 1px accent underline and a red →. At most one
primary button per view.

**Cards (index cards).** Raised surface, 1px `rule-strong` border, 2px `ink`
top rule, square top corners, 4px bottom corners, 24px padding, no shadow.
The title is Besley 700 at 24px, with a mono caps meta line under it. Use
cards only for genuinely parallel choices (the two install paths), at most
two per row, and with different content, never a decorative three-up grid.

**Ledger (signed rows).** Caption row: a Besley title ("Pending in
`.changelogs/`") and a mono aside with counts, then a 2px ink rule. Column
heads in mono caps. Each row is ≥44px with a hairline under it. Columns:
date (mono, `ink-3`), type plus bump (mono, the bump in `ink-3`), title (serif
19px) with the entry file name under it (mono 12px, wraps anywhere),
signature, ref. **Signatures:** a person signs in Besley italic; a coding
agent signs in Plex Mono followed by a red †, with a key under the ledger.
This distinction is illustrative, for the home page only: logcraft records an
author name, not whether it was an agent, so the real changelog renders every
author the same way. Close with the **release mark**: the 6px double accent
rule, then "Bundled as" (Besley italic), the version (Besley 850, accent), and
mono notes on the right. Below a 44rem container width, rows stack: date ·
type · ref, then the title, then "Signed *name*".

**Release record (changelog page).** See §14.

**Pager.** Two columns. Each link has a 2px ink top rule (accent on hover),
a mono caps "Previous" / "Next" label, and the target in mono 15px. Below it,
a mono footer row: "Edit this page on GitHub" and the governing ADR.

**Footer (colophon).** Opens with a 6px double `ink` rule: the book is closed.
Three columns: the lock-up with a one-line description, Docs links and Project
links (GitHub, Changelog, Contributing, MIT licence), with mono caps group
headings. A colophon line at the bottom in mono 12px `ink-3`: "Set in Besley,
Source Serif 4 and IBM Plex Mono." and "This site's changelog is kept with
logcraft · last release 0.2.0, 7 Dec 2026", generated at build time.

**Search.** Opened by the masthead button, `/`, or ⌘K / Ctrl+K. The dialog is
raised with a 2px ink top rule, 4px bottom corners and the overlay shadow,
640px wide and top-aligned at 12vh. The field is Source Serif 19px with the
placeholder "Search commands, flags, config keys", a search icon, an `Esc`
kbd, and a 2px accent underline when focused. Results are grouped under mono
caps headings (Reference, Guides, Changelog). Each result has a 15px 600 title
with the match in accent, and a mono 12px breadcrumb path under it. The
selected result gets a `wash` background and an accent left bar. The footer
shows `↑ ↓` move, `Enter` open, and the result count. Empty state: "No entry
matches “frobnicate”. Try a command name such as `check`, or a config key
such as `version_files`." Use the framework's search index (Pagefind or
equivalent) and keep this skin. Accessibility: `role="dialog"`, a labelled
input, a combobox/listbox pattern, focus trapped while open and returned to
the trigger on close.

**404.** Laid out as a ledger page: a 2px ink rule, a struck-through "404" in
Besley 850 accent, then the title "No entry for this page." and the body: "It
was never written, or it was bundled into an older release and removed. The
address may be a docs page from before 0.2.0." Actions: "Go to the docs"
(primary) and "Search instead" (secondary).

## 14. Page layouts

### Home (`/`)

Each section is a **folio**: the margin column holds "Fol. *n*" in Besley
italic accent and a mono label; the body holds the content. A hairline rule
separates folios and crosses the red margin rule, as on real ledger paper.

1. **Fol. 1, hero.** Margin: "logcraft 0.2.0 / released 7 Dec 2026 / MIT
   licence". H1 "Many hands, *one record.*" (4xl). The deck says what it does
   in three sentences that name `CHANGELOG.md`, `check` and `bundle`. CTAs:
   "Install logcraft" (primary) and "Read the docs". To the right, the
   from-source install terminal. Below, full width, **the ledger**: five
   pending entries from an example repository, signed by two people and three
   agents, closed by the double rule and "Bundled as 1.5.0 · minor: the highest
   bump of 5 entries → CHANGELOG.md · Cargo.toml". This is the only
   illustration on the site.
2. **Fol. 2, the conflict.** "One shared file is a merge conflict *waiting
   for a second author.*" Two code blocks side by side: `CHANGELOG.md` with
   real conflict markers, and `.changelogs/` with two added files. Captions:
   "Somebody resolves this by hand." / "git merges them without asking
   anyone."
3. **Fol. 3, from change to release.** A ruled list of four steps with
   italic roman numerals in accent (i–iv): the author writes (`gen`), CI
   refuses (`check`, exit 1 output), the reviewer reads one line (the YAML
   entry), the maintainer closes the books (`bundle --dry-run`). Each step has
   prose on the left and a terminal or code block on the right.
4. **Fol. 4, for agents.** "An agent with no terminal *gets an answer, never a
   prompt.*" A terminal shows `gen </dev/null` exiting 2 and naming flags, then
   `status --format json`. Beside it, an exit-code ledger table and the
   `logcraft agents >> AGENTS.md` line.
5. **Fol. 5, what it will not do.** Five refusals from the PRD non-goals,
   struck through in red, each with a one-line reason. This is the
   ledger's "corrections" convention, and it states scope honestly.
6. **Fol. 6, where it sits.** One sentence of positioning, then a comparison
   ledger table (towncrier, changesets, git-cliff, release-please) with
   logcraft's row highlighted, and a link to the full Why page. *Before
   publishing, re-verify the competitor cells against each tool's current
   docs.*
7. **Fol. 7, install.** Two index cards: the prebuilt archive (`gh release
   download` plus `sha256sum -c`) and building from source (`cargo install`
   plus `logcraft init` output). Then "Not yet:" crates.io (#51), the GitHub
   Action (#58), npx (#60) and uvx (#61), linked to their issues.
8. **Colophon footer.**

**Why logcraft (`/why/`)** uses the same folio layout, expanding Fol. 2, 5
and 6: the conflict, the non-goals with their ADR links, and the full
comparison. **Install (`/install/`)** expands Fol. 7 with a ledger table of
all eight release targets, from `docs/releasing.md`.

### Docs page (`/docs/reference/check/`, rendered in the preview)

- Masthead. Then sidebar │ double margin rule │ article │ TOC.
- Article: mono breadcrumb (`Docs / Reference / Commands / check`), Besley
  h1, a 19px lede in `ink-2`, then a **meta line** between hairlines:
  `Since 0.2.0 · Exit 0 · 1 · 2 · Reads stdin never · JSON --format json`.
  Every command page has this line, so an agent can read the contract at a
  glance.
- H2s are numbered `§ 1`, `§ 2`… in Besley italic accent, hanging in the
  gutter at ≥1200px and inline below it. Each has a hover `#` anchor.
- Order on a command page: Synopsis (terminal) → Flags (table) → For agents
  (callout) → Exit codes (table) → Rules or behaviour (table) → Config (code
  block) → JSON output (code block, verbatim) → In CI (caution plus workflow
  file) → pager → "Edit this page" and the governing ADR.

### Changelog page (`/changelog/`)

- Header folio: "Record / Releases, newest first", the h1 "Changelog", and a
  lede that explains that pending entries come from `.changelogs/` at build
  time.
- **Pending first:** the margin shows the next version (from `logcraft status
  --format json`) in Besley italic `ink-3` with "next · minor" under it. The
  body shows entries grouped by heading, in `ink-2`, then "2 pending · not yet
  bundled" and a dashed rule (not yet ruled off).
- **Each release:** the version numeral in Besley 850 accent in the margin,
  with the ISO date in mono under it. In the body, section headings (Features,
  Bug Fixes, …) are mono caps over a `rule-strong` line. Each entry is the
  title, its issue reference in mono, a **dotted leader** and the author's
  signature in Besley italic, right-aligned. The release closes with the
  6px double accent rule.
- Each release has an anchor (`#v0-2-0`). Long releases show the first entries
  per section with "Show all *n*" (a `<details>`, no JS).
- On mobile, leaders drop and the signature moves to its own line.
- Data source: the site build reads `CHANGELOG.md` for releases and
  `logcraft list --format json` / `status --format json` for pending entries,
  so the page is itself an example of the JSON contract.

## 15. Token table (CSS custom properties)

`tokens.css` is canonical; this table summarises it.

| Group | Tokens |
| --- | --- |
| Fonts | `--lc-font-display`, `--lc-font-text`, `--lc-font-mono` |
| Sizes | `--lc-text-2xs` 12, `-xs` 13, `-sm` 15, `-base` 17, `-md` 19, `-lg` 24, `-xl` 26→32, `-2xl` 32→44, `-3xl` 40→64, `-4xl` 46→96 |
| Leading | `--lc-leading-display` 1.02, `-heading` 1.15, `-ui` 1.4, `-prose` 1.62, `-code` 1.6 |
| Weights | `--lc-weight-text` 400, `-text-strong` 600, `-display` 700, `-display-heavy` 850 |
| Tracking | `--lc-tracking-caps` .08em, `--lc-tracking-display` −.015em |
| Measure | `--lc-measure` 68ch, `--lc-measure-narrow` 52ch |
| Space | `--lc-space-0` … `--lc-space-10`, aliases `xs sm md lg xl`, `--lc-ledger-row` 44px |
| Layout | `--lc-container` 1280px, `--lc-gutter`, `--lc-margin-col` 11rem, `--lc-sidebar` 16rem, `--lc-toc` 13rem, `--lc-nav-height` 4rem |
| Radius | `--lc-radius-0` 0, `-1` 2px, `-2` 4px |
| Borders | `--lc-hairline` 1px, `--lc-rule-heavy` 2px, `--lc-rule-double` 6px, `--lc-focus-width` 2px, `--lc-focus-offset` 2px |
| Colour | `--lc-paper`, `-paper-raised`, `-paper-sunk`, `--lc-ink`, `-ink-2`, `-ink-3`, `--lc-rule`, `-rule-strong`, `-rule-margin`, `--lc-border-control`, `--lc-accent`, `-accent-hover`, `-accent-wash`, `--lc-on-accent`, `--lc-on-ink`, `--lc-success`, `--lc-warning`, `--lc-danger`, `--lc-focus` |
| Carbon | `--lc-carbon`, `-carbon-ink`, `-carbon-ink-2`, `-carbon-accent`, `-carbon-ok`, `-carbon-warn`, `-carbon-rule` |
| Syntax | `--lc-syn-key`, `-syn-string`, `-syn-literal`, `-syn-comment`, `-syn-punct` |
| Elevation | `--lc-shadow-0`, `--lc-shadow-overlay` |
| Motion | `--lc-dur-1` 120ms, `-2` 200ms, `-3` 320ms, `--lc-dur-ink` 560ms, `--lc-stagger` 70ms, `--lc-ease-pen`, `--lc-ease-out` (all durations 0ms under reduced motion) |
| Z-index | `--lc-z-nav` 10, `--lc-z-drawer` 40, `--lc-z-dialog` 50 |

**Theme switching.** Light is the `:root` default. Dark applies under
`prefers-color-scheme: dark` unless `<html data-theme="light">` is set, or
whenever `data-theme="dark"` is set. The reader's choice is stored in
`localStorage["lc-theme"]` and applied by a three-line inline script in `<head>`
before first paint.

### Mapping onto a docs framework

The docs framework is not chosen yet, and choosing it is out of scope here.
The semantic tokens map directly onto the two common candidates. Alias them in
the framework's custom CSS file and keep `--lc-*` as the source of truth.
Check the variable names against the framework version in use.

| logcraft token | Starlight | VitePress |
| --- | --- | --- |
| `--lc-paper` | `--sl-color-black` (page bg) | `--vp-c-bg` |
| `--lc-paper-raised` | `--sl-color-gray-6` | `--vp-c-bg-soft`, `--vp-code-block-bg` (files) |
| `--lc-paper-sunk` | `--sl-color-gray-7` | `--vp-c-bg-alt`, `--vp-c-default-soft` |
| `--lc-ink` | `--sl-color-white` | `--vp-c-text-1` |
| `--lc-ink-2` | `--sl-color-gray-2` | `--vp-c-text-2` |
| `--lc-ink-3` | `--sl-color-gray-3` | `--vp-c-text-3` |
| `--lc-rule` / `-strong` | `--sl-color-hairline-light` / `--sl-color-hairline` | `--vp-c-divider` / `--vp-c-border` |
| `--lc-accent` | `--sl-color-accent-high` (text) and `--sl-color-accent` | `--vp-c-brand-1` |
| `--lc-accent-hover` | `--sl-color-accent` | `--vp-c-brand-2` |
| `--lc-accent-wash` | `--sl-color-accent-low` | `--vp-c-brand-soft` |
| `--lc-success` / `-warning` / `-danger` | `--sl-color-green-high` / `-orange-high` / `-red-high` | `--vp-c-tip-1` / `--vp-c-warning-1` / `--vp-c-danger-1` |
| `--lc-font-text` / `-mono` | `--sl-font` / `--sl-font-mono` | `--vp-font-family-base` / `--vp-font-family-mono` |
| `--lc-font-display` | custom: `h1,h2,h3 { font-family }` | custom: `.vp-doc h1,h2,h3` |
| `--lc-nav-height` / `--lc-sidebar` | `--sl-nav-height` / `--sl-sidebar-width` | `--vp-nav-height` / `--vp-sidebar-width` |
| `--lc-carbon*` | custom terminal component (Expressive Code frame `terminal`) | custom `.language-sh` block class |

Components that need custom markup in any framework: the ledger, the release
record, the margin column, the "For agents" callout, the terminal exit footer,
and the copy-commands-only behaviour.

**Effort to theme a framework with this system and build the custom
components:** roughly 4–6 days human / 1–1.5 days AI-assisted.

## 16. Voice and copy rules

- Use the glossary's terms: *entry* (not fragment), *pending*, *bundle*,
  *version file*, *entry requirement*.
- Write in plain sentences with concrete nouns. Name the file, the flag, the
  exit code.
- Headlines come in two clauses, roman then italic: the fact, then the human
  consequence.
- Every example uses real commands and output captured from logcraft 0.2.0.
  The hero ledger's repository (`acme-api`, `alex`, `bob`, `agent-wt*`) is
  labelled "An example repository".
- Never "supercharge", "seamless", "effortless", "blazing", or "🚀".

## 17. Anti-slop self-review

| Check | Result |
| --- | --- |
| Purple/blue gradients, blobs, glassmorphism, 3D shapes | None. No `gradient`, `backdrop-filter` or `blur()` in the preview CSS. The only tint is a 10% `color-mix` on diff rows. |
| Emoji feature grid / emoji anywhere | None. Glyphs used: § † → − +. A gear glyph was tried for agents, rendered as tofu in Plex Mono, and was replaced by †. |
| Three identical cards | None. Steps are a ruled list; install is two different cards; refusals are a table-like list. |
| Hype copy | None. Headlines state facts ("What logcraft will not do"). |
| Mono uppercase "eyebrow" over the H1 (a 2024–26 AI-site trope) | **Caught in my own draft and removed** from the hero. Mono caps remain only where a ledger has column heads: table heads, group labels, callout labels. |
| Template docs look | The docs carry the margin rule, § numbers, the meta contract line, "For agents" notes and ledger tables. |
| Generic dark mode | Dark is lamplight: a warm brown-black, a shifted accent, and terminals darker than the page. |
| Remaining risk I'm naming | "Fol. *n*" numbering could read as a gimmick if it spreads to the docs. Keep it on marketing pages only; docs use §. |

## 18. Verification done

- `preview.html` passes `html-validate` (recommended preset, with inline-style
  and native-element preference rules disabled for the single-file preview).
- Rendered headless (Chromium via Playwright) at 1440, 820 and 360px, light
  and dark. The three web fonts load. There is no horizontal page overflow at
  any width; code blocks and tables scroll inside their own regions.
- The theme toggle switches and persists across reload, and its `aria-label`
  follows the state. Copy over `http://` puts only the command
  (`logcraft gen --title "Add dark mode support" --type feat`) on the
  clipboard. Copy over `file://`, where the clipboard is denied, falls back to
  selecting the code and announcing it.
- The ledger animation was checked with motion allowed, and the static final
  state with `reducedMotion: reduce`.

## 19. Not in scope

- Choosing the docs framework (Starlight, VitePress or other) and the search
  backend.
- Final verification of the competitor cells in the comparison table.
- An OG/social image template. If built, it should be the ledger: one entry
  row plus the closing rule, on paper.
- Monorepo (per-package) changelog pages; the product non-goal still stands (#68).
