# Design System: logcraft website, direction A, "Terminal-native precision"

Status: proposal, one of two competing directions. Files in this folder:

- `DESIGN.md`: this document, the style contract.
- `tokens.css`: the tokens alone, light and dark, ready to import.
- `preview.html`: one self-contained page with the home page, a docs page (`/docs/cli/check/`), and a component sheet (search, 404, changelog page, callouts, buttons, colour). Open it in a browser. The theme toggle is at the top right.

Every command and every line of output on the home page and docs page is real. They were captured from `logcraft 0.2.0` (built from `dc663ce`) in a scratch repository on 2026-12-07. Nothing is mocked except the search results and the GitHub PR chrome.

---

## 0. How this was produced

This followed the `design-foundation` method: understand the product, survey the landscape, propose safe choices and risks, choose, preview, and write the contract. It ran unattended, so I answered its questions from the brief:

| Skill question | Answer used (source) |
| --- | --- |
| What is the product for, who is the primary user, what should they feel on landing? | A release contract for repos where people and coding agents change code in parallel (PRD). Primary readers: the solo maintainer, the reviewer of agent PRs, and the coding agent (personas). They should feel **precision and trust**: this tool was built by someone who reads diffs for a living. |
| Which creative risks appeal? | All three listed in section 12 were taken. The brief asked for one confident accent and real command output as the hero. |
| Want an HTML preview? | Yes, required by the brief. It is `preview.html` here, not `/tmp`. |
| Write `DESIGN.md` at the repo root? | No. The brief limits writes to `docs/website/design-a/`, so this file is here and the astack session artifact was not written. |

---

## 1. Concept

**The site is set in the tool's own medium.** logcraft's whole product is four kinds of text: a YAML entry, a terminal session, a diff in review, and a rendered changelog. The site shows those four artifacts at full fidelity and makes them the visual system. It does not illustrate them with abstract graphics.

Three ideas carry it:

1. **Paper, ink, marker.** In light mode the page is warm paper (`#F6F5F0`) with near-black ink. The one accent is a highlighter yellow, used the way a reviewer uses a marker on a printout: to fill, never as a light-mode text colour. In dark mode the same yellow becomes the terminal's selection and prompt colour.
2. **A file is not a session.** Code blocks (a file: YAML, config, workflow) follow the theme and carry a filename bar and line numbers. Terminal blocks (a session: `$ command` plus output) are always dark, soft-wrap long lines as a real terminal does, and their copy button copies only the commands. The distinction is visible at a glance and matches what the reader is about to do, which is edit a file or run a command.
3. **The page reads like a numbered spec.** Home sections sit on a 12-column grid with a sticky left gutter (`01 the conflict`, `02 the loop` and so on) and hairline rules, like an RFC or a man page. Density is high and alignment is exact.

### Tied to the personas (`docs/personas.md`)

| Persona | What they need from the site | Where the design answers |
| --- | --- | --- |
| **Alexandre, solo crate maintainer** | Get from landing to a working `gen` and `bundle` in one screen. No ceremony. | The hero carries the install command with copy, then a real `gen → check → bundle --dry-run` transcript. The CTA is "Quick start", not "Learn more". |
| **Coding agent in a worktree** | Read exact flags, exit codes, and JSON shapes, then act. Nothing to scrape. | Section 03 states the non-TTY contract as a definition list. Reference pages lead with a synopsis line, then flag, exit-code and problem-code tables. JSON shows real payloads. The markup is plain semantic HTML (tables, `dl`, `pre`), so it extracts cleanly. |
| **Reviewer of agent PRs**, often on a phone | Trust that the entry is the one line to review. | Section 04 shows the entry as a PR diff with the `check` status underneath. Everything reflows down to 360px. Tables and terminals scroll inside their own focusable regions, and the page never scrolls sideways. |
| **Workspace maintainer** | Know what is and is not supported (#68). | The docs sidebar has a "Version files" page. The changelog page and the docs carry version badges. No marketing claim implies multi-package bundling. |

### Landscape (what everyone does, where the gap is)

I verified this only lightly today: one web search confirmed the git-cliff homepage pattern. The rest is from familiarity with these sites, so treat it as orientation, not audit.

| Product | Typography | Primary colour | Density | Distinctive trait |
| --- | --- | --- | --- | --- |
| git-cliff (git-cliff.org) | Docusaurus defaults | framework default plus ⛰️ emoji brand | balanced | three feature blocks plus a "Get Started" button |
| changesets | GitHub README only | none | n/a | no website, the README is the product page |
| towncrier | Sphinx docs theme | theme default | text-heavy | no marketing surface at all |
| release-please | GitHub README | none | n/a | lives inside GitHub |
| Astral (uv, ruff) docs | Material for MkDocs | purple brand | dense docs | polished docs, a generic marketing grid |
| Typical 2025-26 dev-tool landing | Inter + JetBrains Mono | blue or purple gradient | airy | glow blobs, three cards, a fake terminal with traffic-light dots |

**Convergence:** framework-default docs, a sans plus mono pairing with Inter, a blue or purple accent, airy hero, three-card feature rows, and a mocked terminal.
**Gap:** nobody in the changelog category shows the *artifacts* (the entry, the diff, the rendered changelog) as first-class design objects. Nobody uses a warm paper ground or a non-blue accent. Nobody treats the terminal as real output with real exit codes.

---

## 2. Typography

| Role | Font | Weights | Notes |
| --- | --- | --- | --- |
| Display and headings (home H1/H2, docs H2/H3) | **Schibsted Grotesk** | 700 (display, H2), 400 to 600 | A sharp, slightly condensed news grotesk designed for a media group. A changelog is release news. Tight negative tracking at size. |
| Body and prose | **Schibsted Grotesk** | 400, 600 | 16px/1.65, measure capped at 70ch. |
| Mono: code, terminal, and **all UI chrome** (nav, sidebar CLI items, buttons, labels, table heads, tags, TOC label, breadcrumbs, docs H1) | **IBM Plex Mono** | 400, 500, 600, italic 400 for comments | Plex Mono has real character: slab-serifed `i`/`l`/`1`, and a `0` distinguishable from `O`. That matters for YAML, versions, and hashes. Italic comments are distinctive in code. |

**Monospace-forward** means every piece of navigation and metadata is mono, so the interface itself reads like a terminal. The grotesk is reserved for things a human reads as sentences: headlines, ledes, and prose.

Docs H1 is mono (`logcraft check`) because on reference pages the title *is* a command. Guide pages use the same mono H1 style for consistency.

### Licences and sources (both free and self-hostable)

| Font | Licence | Source | Self-host package |
| --- | --- | --- | --- |
| IBM Plex Mono | SIL Open Font License 1.1 | github.com/IBM/plex · Google Fonts | `@fontsource/ibm-plex-mono` (400, 500, 600, 400 italic) |
| Schibsted Grotesk | SIL Open Font License 1.1 (Bakken & Bæck, Henrik Kongsvoll; verified in google/fonts `METADATA.pb`) | github.com/schibsted/schibsted-grotesk · Google Fonts | `@fontsource-variable/schibsted-grotesk` (wght 400 to 900) |

Production: self-host WOFF2, subset to Latin, Latin-1, General Punctuation, Arrows, and Box Drawing (`├──` `└──` render in Plex Mono). Use `font-display: swap`, preload the 400 mono and 700 sans files only. The preview loads both from Google Fonts with system fallbacks: `"Helvetica Neue", Arial, system-ui` and `ui-monospace, SFMono-Regular, Menlo, Consolas`.

**Pitfall found while building:** Plex Mono has no `✓`, `↗` or `↵`. They render as tofu. Draw those as SVG icons; never type them as text in mono contexts.

### Type scale

The scale is tuned per step rather than strictly modular, because mono UI needs 11, 12 and 13px steps that a 1.25 ratio skips.

| Token | px | Used for | Family / weight / line-height / tracking |
| --- | --- | --- | --- |
| `--text-display` | clamp 40 → 68 | home H1 | sans 700 / 1.02 / −0.038em |
| `--text-3xl` | 46 | home H2 (≥960px) | sans 700 / 1.15 / −0.022em |
| `--text-2xl` | 34 | docs H1 (mono 600, −0.03em), home H2 below 960px, 404 title | |
| `--text-xl` | 26 | docs H2 | sans 700 / 1.15 / −0.022em |
| `--text-lg` | 21 | docs lede, loop command titles (mono 600) | |
| `--text-md` | 18 | home lede, docs H3 | |
| `--text-base` | 16 | prose | sans 400 / 1.65 |
| `--text-code` | 14 | code blocks, terminal, tables | mono 400 / 1.6, ligatures off |
| `--text-sm` | 13 | nav, sidebar, buttons, TOC | mono 400 to 500 |
| `--text-xs` | 12 | labels, table heads, code-block bars, meta | mono 400 to 500 |
| `--text-2xs` | 11 | line numbers, kbd, tags | mono 500 |

Labels are **lowercase mono, never uppercase with letterspacing**: `on this page`, `cli reference`, `approach`. Wide-tracked uppercase eyebrows are a template tell.

---

## 3. Colour

One accent (marker yellow). Everything else is a warm, very slightly olive neutral ramp, plus three semantic hues that never double as brand.

### Light: paper and ink

| Token | Hex | Use |
| --- | --- | --- |
| `--color-bg` | `#F6F5F0` | page (paper) |
| `--color-bg-subtle` | `#EDECE5` | code-block bars, table heads, inline code, note callout |
| `--color-surface` | `#FFFFFF` | tables, rendered artifacts, search dialog, install field |
| `--color-code-bg` | `#FBFAF7` | file code blocks |
| `--color-border` | `#DAD8CF` | hairlines (decorative) |
| `--color-border-strong` | `#858278` | button and input borders (3.52:1 on bg, meets 1.4.11) |
| `--color-text` | `#16150F` | ink |
| `--color-text-muted` | `#57554D` | ledes, secondary |
| `--color-text-faint` | `#6B6961` | labels, line numbers, meta |
| `--color-accent` | `#FFD400` | **marker**: primary button fill, highlight, `<mark>`, selection |
| `--color-accent-hover` | `#F0C400` | primary hover |
| `--color-on-accent` | `#16150F` | text on marker |
| `--color-accent-ink` | `#735C00` | text-safe accent: `help:` label, link underline |
| `--color-accent-wash` | `#FFF3B0` | active sidebar row, "our" table row, help callout, selected search hit |
| `--color-indicator` | `#16150F` | current-page bars (nav, sidebar, TOC). Ink in light mode. |
| `--color-success` / `-wash` | `#1B7A3A` / `#E3F2E6` | pass, diff add, `none` in the compare table |
| `--color-danger` / `-wash` | `#B42318` / `#FBE7E4` | fail, diff delete, conflict markers |
| `--color-warning` / `-wash` | `#A2440B` / `#FBEBDD` | warning callout, exit 2 |
| `--syntax-key` / `-string` / `-number` / `-comment` | `#1F5C99` / `#1B7A3A` / `#9A3412` / `#6B6961` | YAML and JSON in file blocks |
| `--term-*` | see `tokens.css` | the terminal is an ink slab `#191A16` in light mode |

### Dark: not an inversion

| Token | Hex | What changes, and why |
| --- | --- | --- |
| `--color-bg` | `#10110E` | Warm near-black, not `#000`. |
| `--color-bg-subtle` / `surface` / `surface-raised` | `#161713` / `#1B1C18` / `#23241F` | **Elevation is lightness.** Higher surfaces get lighter. |
| `--color-border` / `-strong` | `#2C2D28` / `#6A6B62` | Borders replace shadows. The overlay shadow becomes a 1px ring. |
| `--color-text` / `-muted` / `-faint` | `#ECEBE3` / `#A6A49A` / `#8B897F` | Off-white, so it never glows. |
| `--color-accent` | `#F2CC1D` | Slightly deeper yellow so it does not vibrate on black. |
| `--color-accent-ink` | `#F2CC1D` | **The accent becomes a text colour.** `help:` labels, link underlines, and current-page bars all turn yellow. |
| `--color-indicator` | `#F2CC1D` | Ink bars become marker bars. |
| `--term-bg` | `#0A0B09` | **The terminal recedes** below the page instead of sitting on it, with a 1px border. In light mode it is a raised ink slab. |
| `.hl` highlight | full block | In light mode the H1 highlight is a marker swipe under the lower 36% of the glyphs. In dark mode it is a full selection block with ink text, like a terminal selection. The swipe on dark would put light text on yellow. |

Semantic hues shift to lighter, less saturated values (`#62C984`, `#FF7A6B`, `#F2A15C`), and syntax colours with them.

### WCAG AA contrast: every text and background pair used

Computed with the WCAG 2.x relative-luminance formula. Text needs 4.5:1 (all text is treated as normal size, even display headings). Non-text UI (borders, focus) needs 3:1.

| theme | foreground | background | used for | ratio | result |
|---|---|---|---|---|---|
| light | `text` #16150F | `bg` #F6F5F0 | body, headings | **16.75:1** | AA |
| light | `text-muted` #57554D | `bg` #F6F5F0 | secondary text | **6.84:1** | AA |
| light | `text-faint` #6B6961 | `bg` #F6F5F0 | labels, line numbers, meta | **5.04:1** | AA |
| light | `text` #16150F | `bg-subtle` #EDECE5 | body, headings | **15.44:1** | AA |
| light | `text-muted` #57554D | `bg-subtle` #EDECE5 | secondary text | **6.31:1** | AA |
| light | `text-faint` #6B6961 | `bg-subtle` #EDECE5 | labels, line numbers, meta | **4.64:1** | AA |
| light | `text` #16150F | `surface` #FFFFFF | body, headings | **18.29:1** | AA |
| light | `text-muted` #57554D | `surface` #FFFFFF | secondary text | **7.47:1** | AA |
| light | `text-faint` #6B6961 | `surface` #FFFFFF | labels, line numbers, meta | **5.50:1** | AA |
| light | `text` #16150F | `code-bg` #FBFAF7 | code | **17.52:1** | AA |
| light | `text-faint` #6B6961 | `code-bg` #FBFAF7 | line numbers, comments | **5.27:1** | AA |
| light | `on-accent` #16150F | `accent` #FFD400 | primary button, marker, mark | **12.78:1** | AA |
| light | `on-accent` #16150F | `accent-hover` #F0C400 | primary button hover | **10.97:1** | AA |
| light | `text` #16150F | `accent-wash` #FFF3B0 | active sidebar row, our table row | **16.28:1** | AA |
| light | `text-muted` #57554D | `accent-wash` #FFF3B0 | muted text in highlighted row | **6.65:1** | AA |
| light | `text-faint` #6B6961 | `accent-wash` #FFF3B0 | version badge in active sidebar row | **4.90:1** | AA |
| light | `accent-ink` #735C00 | `bg` #F6F5F0 | help: label, link underline | **5.90:1** | AA |
| light | `accent-ink` #735C00 | `accent-wash` #FFF3B0 | help: callout label | **5.74:1** | AA |
| light | `success` #1B7A3A | `bg` #F6F5F0 | success text, tags | **4.94:1** | AA |
| light | `success` #1B7A3A | `surface` #FFFFFF | success in tables | **5.40:1** | AA |
| light | `success` #1B7A3A | `success-wash` #E3F2E6 | diff add line | **4.65:1** | AA |
| light | `text` #16150F | `success-wash` #E3F2E6 | diff add body | **15.77:1** | AA |
| light | `danger` #B42318 | `bg` #F6F5F0 | danger text, tags | **6.02:1** | AA |
| light | `danger` #B42318 | `surface` #FFFFFF | danger in tables | **6.57:1** | AA |
| light | `danger` #B42318 | `danger-wash` #FBE7E4 | error: label, diff del line | **5.53:1** | AA |
| light | `text` #16150F | `danger-wash` #FBE7E4 | error callout body | **15.37:1** | AA |
| light | `warning` #A2440B | `bg` #F6F5F0 | warning text, tags | **5.71:1** | AA |
| light | `warning` #A2440B | `surface` #FFFFFF | warning in tables | **6.24:1** | AA |
| light | `warning` #A2440B | `warning-wash` #FBEBDD | warning: label | **5.35:1** | AA |
| light | `text` #16150F | `warning-wash` #FBEBDD | warning callout body | **15.70:1** | AA |
| light | `syntax-key` #1F5C99 | `code-bg` #FBFAF7 | YAML keys | **6.60:1** | AA |
| light | `syntax-string` #1B7A3A | `code-bg` #FBFAF7 | strings | **5.17:1** | AA |
| light | `syntax-number` #9A3412 | `code-bg` #FBFAF7 | numbers | **7.00:1** | AA |
| light | `border-strong` #858278 | `bg` #F6F5F0 | input/button borders | **3.52:1** | AA (3:1 non-text) |
| light | `border-strong` #858278 | `bg-subtle` #EDECE5 | input borders on subtle | **3.25:1** | AA (3:1 non-text) |
| light | `focus` (ink) #16150F | `bg` #F6F5F0 | focus ring | **16.75:1** | AA (3:1 non-text) |
| dark | `text` #ECEBE3 | `bg` #10110E | body, headings | **15.84:1** | AA |
| dark | `text-muted` #A6A49A | `bg` #10110E | secondary text | **7.58:1** | AA |
| dark | `text-faint` #8B897F | `bg` #10110E | labels, line numbers, meta | **5.40:1** | AA |
| dark | `text` #ECEBE3 | `bg-subtle` #161713 | body, headings | **15.06:1** | AA |
| dark | `text-muted` #A6A49A | `bg-subtle` #161713 | secondary text | **7.20:1** | AA |
| dark | `text-faint` #8B897F | `bg-subtle` #161713 | labels, line numbers, meta | **5.13:1** | AA |
| dark | `text` #ECEBE3 | `surface` #1B1C18 | body, headings | **14.32:1** | AA |
| dark | `text-muted` #A6A49A | `surface` #1B1C18 | secondary text | **6.85:1** | AA |
| dark | `text-faint` #8B897F | `surface` #1B1C18 | labels, line numbers, meta | **4.88:1** | AA |
| dark | `text` #ECEBE3 | `surface-raised` #23241F | body, headings | **13.07:1** | AA |
| dark | `text-muted` #A6A49A | `surface-raised` #23241F | secondary text | **6.25:1** | AA |
| dark | `text-faint` #8B897F | `surface-raised` #23241F | **not allowed** | **4.45:1** | FAIL: use `text-muted` on raised |
| dark | `text-faint` #8B897F | `accent-wash` #2B2712 | **not allowed** | **4.27:1** | FAIL: active-row badge uses `text-muted` (5.99:1) |
| dark | `accent` #F2CC1D | `bg` #10110E | help: label, current-page bars, link underline | **12.12:1** | AA |
| dark | `accent` #F2CC1D | `surface` #1B1C18 | accent text on surfaces | **10.96:1** | AA |
| dark | `on-accent` #16150F | `accent` #F2CC1D | primary button, marker, mark | **11.70:1** | AA |
| dark | `on-accent` #16150F | `accent-hover` #FFD83D | primary button hover | **13.19:1** | AA |
| dark | `text` #ECEBE3 | `accent-wash` #2B2712 | active sidebar row, our table row | **12.53:1** | AA |
| dark | `accent` #F2CC1D | `accent-wash` #2B2712 | help: callout label | **9.58:1** | AA |
| dark | `text-muted` #A6A49A | `accent-wash` #2B2712 | muted text in highlighted row | **5.99:1** | AA |
| dark | `success` #62C984 | `bg` #10110E | success text, tags | **9.21:1** | AA |
| dark | `success` #62C984 | `surface` #1B1C18 | success in tables | **8.33:1** | AA |
| dark | `success` #62C984 | `success-wash` #15261A | diff add line | **7.71:1** | AA |
| dark | `text` #ECEBE3 | `success-wash` #15261A | diff add body | **13.26:1** | AA |
| dark | `danger` #FF7A6B | `bg` #10110E | danger text, tags | **7.44:1** | AA |
| dark | `danger` #FF7A6B | `surface` #1B1C18 | danger in tables | **6.73:1** | AA |
| dark | `danger` #FF7A6B | `danger-wash` #2E1714 | error: label, diff del line | **6.60:1** | AA |
| dark | `text` #ECEBE3 | `danger-wash` #2E1714 | error callout body | **14.06:1** | AA |
| dark | `warning` #F2A15C | `bg` #10110E | warning text, tags | **9.05:1** | AA |
| dark | `warning` #F2A15C | `surface` #1B1C18 | warning in tables | **8.18:1** | AA |
| dark | `warning` #F2A15C | `warning-wash` #2E1F12 | warning: label | **7.59:1** | AA |
| dark | `text` #ECEBE3 | `warning-wash` #2E1F12 | warning callout body | **13.29:1** | AA |
| dark | `syntax-key` #8DB8E8 | `code-bg` #161713 | YAML keys | **8.71:1** | AA |
| dark | `syntax-string` #62C984 | `code-bg` #161713 | strings | **8.75:1** | AA |
| dark | `syntax-number` #F2A15C | `code-bg` #161713 | numbers | **8.60:1** | AA |
| dark | `syntax-comment` #8B897F | `code-bg` #161713 | comments | **5.13:1** | AA |
| dark | `border-strong` #6A6B62 | `bg` #10110E | input/button borders | **3.51:1** | AA (3:1 non-text) |
| dark | `border-strong` #6A6B62 | `surface` #1B1C18 | input borders on surface | **3.18:1** | AA (3:1 non-text) |
| dark | `focus` (accent) #F2CC1D | `bg` #10110E | focus ring | **12.12:1** | AA (3:1 non-text) |
| terminal / light | `term-text` #E9E8E1 | `term-bg` #191A16 | commands, output | **14.24:1** | AA |
| terminal / light | `term-muted` #A09E95 | `term-bg` #191A16 | plain output | **6.51:1** | AA |
| terminal / light | `term-faint` #8B897F | `term-bg` #191A16 | `# Changelog`, comments | **4.98:1** | AA |
| terminal / light | `term-ok` #6FD08C | `term-bg` #191A16 | success lines, strings | **9.23:1** | AA |
| terminal / light | `term-err` #FF7A6B | `term-bg` #191A16 | errors | **6.87:1** | AA |
| terminal / light | `term-warn` #F5A25D | `term-bg` #191A16 | numbers, exit 2 | **8.50:1** | AA |
| terminal / light | `term-key` #8DB8E8 | `term-bg` #191A16 | branch, JSON keys | **8.46:1** | AA |
| terminal / light | `term-prompt` #FFD400 | `term-bg` #191A16 | `$` prompt, cursor | **12.22:1** | AA |
| terminal / light | `term-muted` #A09E95 | `term-bar` #22231E | title bar text | **5.89:1** | AA |
| terminal / light | `term-text` #E9E8E1 | `term-bar` #22231E | cwd in title bar | **12.88:1** | AA |
| terminal / light | `term-key` #8DB8E8 | `term-bar` #22231E | branch in title bar | **7.65:1** | AA |
| terminal / dark | `term-text` #E9E8E1 | `term-bg` #0A0B09 | commands, output | **16.06:1** | AA |
| terminal / dark | `term-muted` #A09E95 | `term-bg` #0A0B09 | plain output | **7.34:1** | AA |
| terminal / dark | `term-faint` #8B897F | `term-bg` #0A0B09 | `# Changelog`, comments | **5.62:1** | AA |
| terminal / dark | `term-ok` #6FD08C | `term-bg` #0A0B09 | success lines, strings | **10.40:1** | AA |
| terminal / dark | `term-err` #FF7A6B | `term-bg` #0A0B09 | errors | **7.75:1** | AA |
| terminal / dark | `term-warn` #F5A25D | `term-bg` #0A0B09 | numbers, exit 2 | **9.59:1** | AA |
| terminal / dark | `term-key` #8DB8E8 | `term-bg` #0A0B09 | branch, JSON keys | **9.54:1** | AA |
| terminal / dark | `term-prompt` #F2CC1D | `term-bg` #0A0B09 | `$` prompt, cursor | **12.61:1** | AA |
| terminal / dark | `term-muted` #A09E95 | `term-bar` #151612 | title bar text | **6.77:1** | AA |
| terminal / dark | `term-text` #E9E8E1 | `term-bar` #151612 | cwd in title bar | **14.80:1** | AA |
| terminal / dark | `term-key` #8DB8E8 | `term-bar` #151612 | branch in title bar | **8.79:1** | AA |

**Rules that come out of the table:**

- `--color-accent` is never a text colour in light mode: yellow on paper is 1.4:1. As text, use `--color-accent-ink`.
- Yellow is never the only signal of state. The current page also gets weight 600 and full-ink text. The focus ring is ink in light mode, with a yellow halo as decoration.
- `--color-text-faint` is allowed on `bg`, `bg-subtle`, `surface`, and `code-bg` only.

---

## 4. Spacing

Base unit **4px**. Mono UI aligns to an 8px row rhythm; prose uses 4px steps.

| Token | px | Typical use |
| --- | --- | --- |
| `--space-1` | 4 | icon gap, tag padding |
| `--space-2` | 8 | button icon gap, sidebar group label padding |
| `--space-3` | 12 | table cell vertical, nav link horizontal |
| `--space-4` | 16 | code padding, card padding |
| `--space-5` | 20 | prose paragraph gap |
| `--space-6` | 24 | grid gap, docs H2 top padding |
| `--space-8` | 32 | loop row padding |
| `--space-10` | 40 | section header to content |
| `--space-12` | 48 | footer top |
| `--space-16` | 64 | hero top, docs H2 top margin |
| `--space-20` / `24` / `32` | 80 / 96 / 128 | hero bottom, section ends |

`--section-gap` is `clamp(64px, …, 128px)`. `--page-gutter` is `clamp(16px, …, 32px)`.

---

## 5. Grid and breakpoints

- **Marketing:** 12 columns, 24px gap, max 1280px. Home sections use **2 columns of gutter plus 10 columns of body**. Inside the body there is a 10-column sub-grid with splits of 5/5, 4/6 and 6/4.
- **Docs:** `sidebar 256px | content 1fr (inner max 736px, centred) | TOC 216px`, max 1440px. Nav height 56px.

| Name | Min width | Change |
| --- | --- | --- |
| base | 360 | single column. Section gutter becomes an inline label (`02 / the loop`). Nav collapses to search icon, GitHub, theme, and `Menu`. Docs sidebar becomes a closed `Docs menu` disclosure. Terminal copy label goes visually hidden but keeps its accessible name. |
| `sm` | 640 (40rem) | search trigger shows its label and `/` |
| `md` | 960 (60rem) | gutter column appears, the hero splits, nav links show, docs sidebar is persistent |
| `lg` | 1200 (75rem) | hero goes 5/7, the docs TOC column appears (below this it is an inline `On this page` disclosure) |
| `xl` | 1440 (90rem) | docs frame max |

Overflow policy: the page never scrolls horizontally (verified at 360, 1024 and 1440). Tables and `pre` scroll inside a focusable region (`tabindex="0"`, labelled). **Terminal output soft-wraps** (`pre-wrap`), as a real terminal does at its width: scrolling hid the end of long remedy lines in the hero, which misrepresents the output more than a wrap does. Soft wraps add no newlines to copied text. File blocks still scroll.

---

## 6. Radius, borders, elevation

| Token | Value | Use |
| --- | --- | --- |
| `--radius-0` | 0 | tables inside wrappers, rules |
| `--radius-sm` | 2px | buttons, inputs, tags, kbd, sidebar rows |
| `--radius-md` | 4px | code blocks, terminals, callouts, table wrappers, pager |
| `--radius-lg` | 6px | overlays (search dialog) only |

Near-square on purpose: the shapes echo a terminal grid, not a phone app.

- **Borders do the structural work.** Use 1px `--color-border` for hairlines and 1px `--color-border-strong` for interactive edges. Use 2px `--color-indicator` for current-page markers and `--color-text` for the rule above footer and spec lists.
- **One shadow level**, overlays only (search dialog, menu panel): `--shadow-overlay`. In dark mode it becomes a 1px ring plus a deep soft shadow. There is no ambient card shadow anywhere. The nav is opaque, with no blur.
- **Focus:** 2px `--color-focus` outline, 2px offset, plus a 4px `--shadow-focus` halo (yellow in light mode, translucent yellow in dark).

---

## 7. Motion

**Principle: minimal and functional.** Motion confirms an action and never decorates.

| Token | Value | Use |
| --- | --- | --- |
| `--duration-instant` | 80ms | button press (1px translate) |
| `--duration-fast` | 140ms | hover fills, link marker, heading anchor reveal |
| `--duration-base` | 200ms | disclosure, dialog fade |
| `--duration-slow` | 320ms | reserved |
| `--ease-out` | `cubic-bezier(0.2, 0, 0, 1)` | default |
| `--ease-steps` | `steps(1, end)` | terminal cursor blink (1.1s) |

- The copy button swaps its icon and label (`copy` → `copied`, success colour) for 1.6s and announces "Copied to clipboard" in a polite live region. If the copy fails, the label reads `press ctrl+c`.
- **No typing animation** in the hero. The transcript is real, so it is shown whole. The blinking block cursor is the only ambient motion.
- **`prefers-reduced-motion: reduce`** sets every duration token to 0ms, stops the cursor blink (it stays as a solid block), and turns off smooth scroll.

---

## 8. Iconography

- **Lucide** geometry (ISC licence), inlined as SVG, 16px, 1.75 stroke, `currentColor`. The set is small on purpose: search, copy, check, sun, moon, external-arrow, and the GitHub mark (from GitHub's brand assets).
- Text glyphs that Plex Mono *does* have are used as typography: `→ ← ↑ ·`, `$` prompts, and the `├── └──` tree. Glyphs it lacks (`✓ ↗ ↵`) are always SVG.
- No illustration, no emoji, no decorative icons beside features. An icon appears only on a control.

---

## 9. Wordmark and mark

- **Wordmark:** `logcraft`, lowercase, IBM Plex Mono 600, 17px in the nav, tracking −0.03em. Lowercase because it is the binary name you type.
- **Mark:** a 24×24 ink tile (radius 3) holding three left-aligned bars. The top bar is marker yellow and slightly longer (the new entry, `14 × 3.5`). The two below are paper-coloured, shorter, and uneven (`10 × 3`, `12 × 3`): released lines in a changelog. It reads as "a list with one new line highlighted", which is exactly what `bundle` produces.
- The tile stays ink in **both** themes, so the yellow bar always sits on a dark ground. In dark mode it gains a 1px `--color-border-strong` stroke to separate it from the page. It works as a favicon at 16px (the preview ships it as an inline SVG favicon).
- Clear space is the height of one bar (3px at 24px) on all sides. Never recolour the yellow bar. Never set the wordmark in the grotesk.

---

## 10. Components

Each spec gives anatomy, states, and accessibility. All are implemented in `preview.html`.

### Top nav
- Sticky, 56px, opaque `--color-bg`, 1px bottom border. Left to right: mark plus wordmark (link home), version chip `v0.2.0` (links to that release on the changelog page), primary links (mono 13, muted), then on the right the search trigger, GitHub, and theme toggle.
- Current section: full-ink text plus a 2px `--color-indicator` bar on the nav's bottom edge, and `aria-current="page"`.
- Below 960px the links move into a `<details>` `Menu` panel (no JS). Each item gets a mono hint on the right (`8 cmds`, `0.2.0`).
- Theme toggle: an icon button whose `aria-label` names the action ("Switch to dark theme"). The choice is stored in `localStorage` (`logcraft-theme`) and applied before first paint. Without a stored choice the OS preference applies. Without JS the toggle is hidden and the OS preference still works.

### Docs sidebar
- 256px, sticky, its own scroll, 1px right border. A version box sits on top (`docs for v0.2.0 · latest`).
- Groups have lowercase mono labels: `start here`, `guides`, `cli reference`, `configuration`, `reference`.
- Items are 13px. **CLI commands are mono and drop the `logcraft` prefix** (`check`). Guides are sans. A right-aligned mono badge marks recently added pages (`0.2.0`).
- Current item: `--color-accent-wash` fill, weight 600, full ink, a 2px `--color-indicator` bar at the left edge, and `aria-current="page"`. Hover: `bg-subtle`.
- Below 960px it becomes a closed `<details>` titled `Docs menu · <section> / <page>`, so the reader sees where they are without opening it.

### TOC (on this page)
- 216px right column at 1200px and up, sticky. Label `on this page`. Items are sans 13px and H3 children are indented at 12px. A 1px rail sits on the left, and the current item gets a 2px `--color-indicator` segment on the rail plus weight 600.
- Below that is a short utility list: the relevant ADR, and `Back to top ↑`.
- Below 1200px it becomes an inline `On this page` disclosure under the page meta.
- Production: scroll-spy sets `aria-current="true"` on the item whose heading is nearest the top.

### Code block (a file)
- `figure.code` with a `figcaption` bar: **filename** (ink, truncates with ellipsis), language (faint), and a copy button on the right. Body: `--color-code-bg`, 14px Plex Mono, line-height 1.6, 16px padding. It scrolls horizontally and never wraps.
- `data-lines` adds CSS-counter line numbers (faint, 12px, not selectable, not copied).
- Diff and conflict lines are full-bleed tinted bands (`diff-add`, `diff-del`), with conflict markers in danger 600.
- Copy copies the file's text exactly: no line numbers, with newlines preserved.

### Terminal block (a session)
- `figure.term`: always dark. A title bar shows `cwd`, then `on <branch>` in `--term-key`, then optional context such as `stdin: /dev/null`, then the copy button.
- **No traffic-light dots.** Lines are a `$ ` prompt (yellow, `aria-hidden`, not selectable) and the command (weight 500), followed by output. Output colours: muted for plain, green for success, red for errors, orange for numbers or exit 2, faint for markdown `#` heads.
- **Copy copies only the commands** (`data-copy`, newline-joined), labelled `copy commands`. Output is never copied.
- A session whose commands must not be pasted into a real repository as a script (the hero ends in `bundle`) has no copy button. The conflict before/after has none either.
- A caption under hero-level terminals states provenance ("Unedited output of logcraft 0.2.0…"). Never show output the binary does not print.

### Inline code and kbd
- Inline code: mono 0.875em, `bg-subtle`, 1px border, radius 2, `nowrap` (so flags like `--type` never split at the hyphen). Inside tables it drops the chip and is plain mono. In the hero lede it is plain mono so the sentence stays a sentence.
- `kbd`: mono 11px, 1px border-strong with a 2px bottom edge, on surface.

### Callouts: named after rustc's diagnostic levels
`note:` (neutral, `bg-subtle`), `help:` (marker wash, `accent-ink` label), `warning:` (orange), and `error:` (red). The label is mono 600 with a trailing colon, optionally followed by a short title (`warning: shallow clones exit 2`). The body is sans. The box has a 1px border, radius 4, and `role="note"`. A Rust user recognises the levels on sight, and the four levels map one-to-one onto docs-framework aside types (note, tip, caution, danger).

### Tables
- Wrapped in a focusable, labelled scroll region with a 1px border, radius 4, on `surface`.
- Head: mono 12 lowercase, muted, on `bg-subtle`. Body: 14px (15px on reference tables). Rows are separated by 1px hairlines. No zebra stripes, no vertical rules.
- Reference tables: the first column shrinks to content, is `nowrap`, and holds mono 600 code. Description columns keep a 9rem minimum, so on a phone the table scrolls instead of squashing.
- Row emphasis (logcraft in the comparison) uses `accent-wash` with full-ink text.
- Status words inside cells (`none` / `every`) are mono 600 in success or danger *and* are words, so colour is never the only signal.

### Buttons
| Variant | Spec |
| --- | --- |
| Primary | `accent` fill, `on-accent` text, 1px ink border (light) or accent border (dark), mono 13/500, height 40, radius 2. Hover `accent-hover`. Press translates 1px. One per view. |
| Secondary | transparent, 1px `border-strong`. Hover: ink border, `bg-subtle` fill. |
| Ghost | text only, `bg-subtle` on hover. Used for tertiary actions. |
| Small | height 32, 12px. |
| Disabled | faint text, hairline border, `not-allowed`. Never lowered opacity, which would fail contrast. |

Labels are sentence case and verb-first where possible ("Quick start →", "Read the quick start →", "Search docs").

### Cards
There is **no generic card**, and that is deliberate. Content is grouped by grid and rules. The card-shaped components are all specific:
- **Artifact panel**: code, terminal, the rendered CHANGELOG with its `writes` footer, and the PR diff with its `checks` row.
- **Pager card**: previous and next. 1px `border-strong`, mono direction label (faint) over a mono title. Hover: ink border plus `surface` fill.
- **Release row** (changelog page): see section 11.

### Footer
- A 1px **ink** rule on top: the one heavy line on the page, closing the document.
- 12-column grid: brand block (4 columns: mark, wordmark, one-sentence positioning, licence, and "logcraft keeps its own changelog with logcraft"), then four link columns of 2 each: `docs`, `for agents`, `project`, `inspired by`. Column labels are lowercase mono. External links get the SVG arrow.
- Meta row: `v0.2.0 · 2026-12-07 · dc663ce` and `MIT · © 2026 Alexandre Joly`. The build stamp is real, generated at build time.

### Search
- Trigger: a field-shaped button in the nav (`Search docs` plus `/` kbd). Below 640px it shows the icon only, with an `aria-label`. Shortcuts are `/` and `Ctrl/⌘K`.
- Dialog: modal, `surface`, radius 6, the overlay shadow, max-width 640px, about 12vh from the top. The input row is mono 16, and its focus state is a 2px indicator underline (an outline inside a dialog is noise). Results are grouped by section with lowercase mono group labels. Each hit has a mono title (`check › Exit codes`) and a sans excerpt. Matches use `<mark>` with the full marker fill. The active hit gets `accent-wash` plus a 2px indicator. Footer hints: `↑ ↓ move · enter open · esc close · N results · v0.2.0`.
- Empty state: `No results for "<q>".` followed by links to the CLI reference and the glossary. Never a bare "No results".
- Engine: Pagefind (MIT, static, no server). It is the default in Starlight. The preview shows a static rendering only, so its search trigger scrolls to the mock.

### 404
- Title: `No page at this path.`, with a faint mono `404` above it.
- A small terminal shows the shell's own vocabulary, not a fake logcraft command: `$ cd /docs/cli/chek` → `cd: no such file or directory: /docs/cli/chek`.
- Then `Did you mean /docs/cli/check/?`, computed by the nearest slug at build time. Actions: `Search docs /` (secondary) and `Home` (ghost).

---

## 11. Page layouts

### Home (`/`), section by section
The copy is content book 3.1; this table is the layout. Revised on 2026-12-08
after a conversion review: the pain moved into the hero, the install command
moved into the hero, and the conflict became a real before/after.

| # | Section | Layout | Content |
| --- | --- | --- | --- |
| — | **Hero** | 5/7 split (6/6 at 960 to 1199, stacked below) | Mono eyebrow `single binary · no network calls · MIT` (no version: the nav badge has it). H1 "Five agents. Five pull requests. **Zero CHANGELOG.md conflicts.**" with the marker highlight, sized with the viewport so `CHANGELOG.md` fits the column. A benefit-first lede. The install field: tabs (`cargo`, `cargo binstall`, `prebuilt binary`), each a one-line dark command with copy, plus a note. Primary "Set it up with your agent" (copies a setup prompt), secondary "Try the quickstart", and a "Read the prompt" disclosure. Right: the real `check → gen → check → bundle` transcript, no copy button, with a provenance caption. |
| 01 | **the problem** | gutter + body, 5/5 | H2 "`CHANGELOG.md` is the one file every pull request edits." Two sentences of pain. Left, "Today: one shared file": a real merge that conflicts in `CHANGELOG.md`, markers in red. Right, "With logcraft: one file per change": the same two changes merging clean, then `ls .changelogs/`. One paragraph under both. The same pair is the social card `og.png`. |
| 02 | **how it works** | three spec rows of 4/6 | `gen` beside the entry file, `check` beside the config, `bundle --dry-run` beside nothing else. Three different artifacts, not three cards. |
| 03 | **alternatives** | full body | H2 "When another tool fits better." Four rows of situation → tool (changesets, release-please or git-cliff, towncrier, logcraft); the logcraft row is in marker wash. Link to the full Why page. |
| 04 | **coding agents** | 4/6 | Prose and a spec list of the contract. Right: `logcraft gen` with no flags naming both missing flags, then `echo $?` → `2`; then `status --format json`. |
| 05 | **reviewers** | 4/6 | H2 left, prose right. |
| 06 | **versions** | 4/6 | Prose left, the manifest table right. |
| 07 | **proof** | full body | logcraft releases itself; links to the changelog and to the git history of `.changelogs/` (never empty, unlike the folder after a release). |
| 08 | **install** | 5/5 | crates.io and the release archive, side by side. |
| 09 | **questions** | 4/6 rows | Eight questions: the evaluator's question first, then existing changelog and sandbox safety. |
| — | **Call band** | full width | H2, one line, the three setup commands in a copyable file block, primary "Add logcraft to your project", secondary "Set it up with your agent", and a quickstart text link. |
| — | Footer | — | as specified above |

### Why / comparison (`/why/`)
The comparison table keeps its row labels sticky, and on wide screens the logcraft column too; a shadow on the right edge and a "Scroll the table sideways" hint (shown only while it overflows) say there is more.
The same gutter-section grammar as home. 01 the problem (the PRD's vision paragraph, verbatim in tone). 02 non-goals, as a two-column `dl` (no commit parsing, no LLM, no MCP server, no publishing). They are trust signals, so they are stated plainly. 03 the full comparison table with one row per tool (changesets, towncrier, git-cliff, release-please, hand-edited), with sources linked in a footnote column. 04 when *not* to use logcraft (multi-package versioning, #68).

### Install (`/install/`)
A docs-layout page, not marketing. A platform table (8 targets: target triple, archive, built on), checksum verification for sh and PowerShell, from-source instructions, and planned channels with issue links. A `help:` callout links to "Working with coding agents" for sandbox installs.

### Docs page (`/docs/cli/check/`)
Breadcrumb (mono 12) → **mono H1** (the command) → lede (21px, muted) → tags (`since 0.2.0`, `exit 0 · 1 · 2`, `never reads stdin`) → H2 sections separated by a hairline and 64px. A **synopsis line** (`logcraft check [--base <REF>] …`) comes before examples. Reference tables follow the order options, exit codes, problem codes. Config and CI snippets are file blocks with filenames. The JSON payload is a real terminal. Then callouts, the pager (`← previous: version` / `next →: agents`), and the page foot (`Edit this page`, `Updated <date> · <sha>`). Heading anchors (`#`) appear in the left margin on hover or focus, and are hidden on touch widths.

**Every CLI reference page follows this template**, which is what makes the docs agent-readable: Synopsis, Usage, Options, Exit codes, then command-specific sections, then JSON output.

### Changelog page (`/changelog/`)
Rendered at build time from the repo's `CHANGELOG.md`, which logcraft itself writes. Each release is a row: a **sticky left column of 12rem** holding the version (mono 26/600, which links to its anchor), the date (mono, faint), and a bump tag (`minor`, with `latest` on the newest). The right column holds sections (`Features`, `Bug Fixes`, …) as mono 12 labels over hairlines. Each line is the entry title (sans), with the issue link and author right-aligned in mono faint. The newest release has an ink rule above it and older releases have hairlines. Below 960px the meta becomes one inline row and the refs drop under each title. A right rail (from 1200px) lists versions for jumping. There is an RSS/Atom link (`/changelog.xml`).

---

## 12. Creative risks taken

1. **A highlighter-yellow accent, and no blue anywhere.** Links are ink with a 2px ochre underline (yellow in dark mode), and hover lays the marker behind them. *Why it works:* it is the reviewer's marker on a printed changelog, it is unlike every blue or purple dev tool, and yellow on near-black is also the terminal's own selection colour. *What it costs:* links are less conventional to spot, so they always carry an underline. Yellow can never be text on paper, which is why `accent-ink` exists. Yellow sits near "warning", so warnings are pushed to orange.
2. **Real output as the hero artifact, captioned with its provenance.** *Why:* the agent and maintainer personas trust exact output over claims. *Cost:* the hero is denser and less "designed" than a headline-only hero, and the copy must be regenerated when output changes. This is a build step, not hand-editing (see section 14).
3. **rustc diagnostic levels as callout names** (`note:` `help:` `warning:` `error:`). *Why:* a Rust tool's docs speak its users' compiler dialect. *Cost:* a tiny learning curve for non-Rust readers. The colours and words still carry the meaning.

---

## 13. Anti-slop self-review

| Default to avoid | Status |
| --- | --- |
| Purple or blue gradient blobs | None. No gradients at all, except the preview-only hatched divider. |
| Glassmorphism, blurred nav | None. The nav is opaque. |
| Floating 3D shapes, illustrations | None. |
| Emoji feature grids | None. No emoji anywhere. |
| "Supercharge your workflow" copy | None. Copy is concrete and taken from the PRD and README ("Changelogs that never conflict.", "Empty config. Sensible defaults."). |
| Three identical cards | None. The loop is three rows with three *different* artifacts. **Closest call:** the hero's three-up `runtime / network / prompts w/o TTY` spec strip. It stays because it is three facts in one row of a spec sheet, not three marketing cards. Cut it if the review disagrees. |
| Fake terminal with traffic-light dots | None. The title bar shows cwd and branch, and the output is real. |
| Uppercase wide-tracked eyebrows | None. Labels are lowercase mono. |
| Typing animation | None. |
| Inter + JetBrains Mono | Not used. |

Defects I found in my own output and fixed while building: the install command truncated in the hero (it now wraps). The synopsis line wrapped mid-option (now `pre`). `--type` split at its hyphen on mobile (inline code is now `nowrap`). Plex Mono tofu for `✓ ↗ ↵` (now SVG). Changelog refs squeezed the titles on phones (now stacked). The active sidebar badge failed contrast in dark mode (now muted).

---

## 14. Tokens and framework mapping

The full token set is in `tokens.css`: type, space, layout, radius, border, motion, z-index, and colour in light, dark, and OS-dark. The theme hook is `<html data-theme="light|dark">`, and `prefers-color-scheme` applies when the attribute is absent.

### Token table (CSS custom properties)

| Group | Tokens |
| --- | --- |
| Font | `--font-sans`, `--font-mono` |
| Size | `--text-2xs` 11 · `--text-xs` 12 · `--text-sm` 13 · `--text-code` 14 · `--text-base` 16 · `--text-md` 18 · `--text-lg` 21 · `--text-xl` 26 · `--text-2xl` 34 · `--text-3xl` 46 · `--text-display` clamp(40, 68) |
| Leading and tracking | `--leading-display` 1.02 · `--leading-heading` 1.15 · `--leading-snug` 1.35 · `--leading-prose` 1.65 · `--leading-code` 1.6 · `--tracking-display` −0.038em · `--tracking-heading` −0.022em · `--measure` 70ch |
| Weight | `--weight-regular` 400 · `-medium` 500 · `-semibold` 600 · `-bold` 700 · `-heavy` 800 |
| Space | `--space-px`, `--space-0` … `--space-32` (4px base) |
| Layout | `--page-max` 1280 · `--docs-max` 1440 · `--content-max` 736 · `--sidebar-width` 256 · `--toc-width` 216 · `--nav-height` 56 · `--grid-columns` 12 · `--grid-gap` 24 · `--page-gutter` · `--section-gap` |
| Shape | `--radius-0` · `-sm` 2 · `-md` 4 · `-lg` 6 · `--border-width` 1 · `--border-width-strong` 2 |
| Elevation | `--shadow-none` · `--shadow-overlay` · `--shadow-focus` |
| Motion | `--duration-instant` 80 · `-fast` 140 · `-base` 200 · `-slow` 320 · `--ease-out` · `--ease-in-out` · `--ease-steps` |
| Colour, surface | `--color-bg` · `-bg-subtle` · `-surface` · `-surface-raised` · `-code-bg` · `-border` · `-border-strong` |
| Colour, text | `--color-text` · `-text-muted` · `-text-faint` |
| Colour, accent | `--color-accent` · `-accent-hover` · `-on-accent` · `-accent-ink` · `-accent-wash` · `-link-decoration` · `-indicator` · `-focus` · `-focus-halo` · `-selection-bg` · `-selection-text` |
| Colour, semantic | `--color-success` / `-wash` · `--color-danger` / `-wash` · `--color-warning` / `-wash` · `--color-diff-add-bg` / `-fg` · `--color-diff-del-bg` / `-fg` |
| Syntax | `--syntax-key` · `-string` · `-number` · `-comment` · `-punct` |
| Terminal | `--term-bg` · `-bar` · `-border` · `-text` · `-muted` · `-faint` · `-prompt` · `-ok` · `-err` · `-warn` · `-key` |

### Mapping sketch onto a docs framework

The draft [ADR-020](../../adr/ADR-020-static-website.md) and [`tech-stack.md`](../tech-stack.md), written in parallel, choose **Astro + Starlight 0.43** with Expressive Code and Pagefind. This system was designed to fit that choice. The mapping is mechanical; verify the variable names against the pinned version, because Starlight 0.x minors rename things. Marketing pages (plain Astro) import `tokens.css` directly. The VitePress mapping is kept only as a fallback.

**Starlight (Astro)**: dark is `:root`, light is `:root[data-theme='light']`.

| Starlight | ← this system |
| --- | --- |
| `--sl-font`, `--sl-font-mono` | `--font-sans`, `--font-mono` |
| `--sl-color-bg`, `--sl-color-bg-nav`, `--sl-color-bg-sidebar` | `--color-bg` |
| `--sl-color-bg-inline-code` | `--color-bg-subtle` |
| `--sl-color-text`, `--sl-color-white` (text-strong) | `--color-text` |
| `--sl-color-gray-2` / `-3` | `--color-text-muted` / `--color-text-faint` |
| `--sl-color-hairline`, `--sl-color-hairline-light` | `--color-border` |
| `--sl-color-accent` | `--color-accent` |
| `--sl-color-accent-low` | `--color-accent-wash` |
| `--sl-color-accent-high`, `--sl-color-text-accent` | `--color-accent-ink` (light) / `--color-accent` (dark) |
| aside note / tip / caution / danger colour families | note → neutral grays, tip → `accent-wash` + `accent-ink`, caution → `warning`, danger → `danger`. Relabel the titles `note:` `help:` `warning:` `error:`. |
| `--sl-nav-height`, `--sl-sidebar-width`, `--sl-content-width` | `--nav-height`, `--sidebar-width`, `--content-max` |
| Expressive Code (code blocks) | frame `terminal` → `--term-*`. Frame `code` → `--color-code-bg` and syntax tokens. Turn off its window dots. |

**VitePress**: dark uses the `.dark` class. Map `--vp-c-bg` / `-bg-alt` / `-bg-soft` / `-bg-elv`, `--vp-c-text-1/2/3`, `--vp-c-divider`, `--vp-c-brand-1/2/3/soft` (brand-1 must be `accent-ink`, not raw yellow, because VitePress uses it as link text), `--vp-code-bg`, `--vp-font-family-base/mono`, and `--vp-c-tip-*` / `-warning-*` / `-danger-*` in the same way.

---

## 15. Open questions (not decided here)

- **Docs framework.** Settled outside this direction by the draft ADR-020 (Astro + Starlight). I recommend the same independently: Pagefind is built in, theming is CSS variables in cascade layers, and Expressive Code has terminal frames. If that ADR changes, avoid VitePress specifically: its brand colour doubles as link text colour, which fights rule 1 in section 3.
- **Hosting and domain.** Out of scope for a design direction.
- **Output regeneration.** The hero and docs transcripts should be produced by a build script that runs the released binary in a scratch repo (exactly as this preview was made), so they cannot drift from the real CLI. Implementation: about 3 days human / 1 day AI-assisted for the Starlight theme, home page, and transcript script.

### Observations about the product, made while capturing output
- `logcraft check` prints `OK: 1 entries checked` for a single entry, which is a pluralisation bug. The preview avoids the 1-entry case in the hero.
- With an empty `type_definitions`, the built-in heading for `fix` renders as `### Fixes`, while the README's "How It Works" sample shows `### Bug Fixes`. The README sample and the built-in default disagree.
- `docs/PRD.md` still lists `logcraft agents` (#102) and JSON Schemas (#101) as planned, but both shipped in 0.2.0.

---

## Not in scope

- The final docs content (only `/docs/cli/check/` is drafted), the Why and Install page bodies beyond their layout specs, OG images, the favicon set beyond the SVG, and analytics (the PRD's no-telemetry stance suggests none).
