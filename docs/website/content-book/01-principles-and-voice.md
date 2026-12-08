# 1. Principles and voice

[Back to the index](../content-book.md)

## 1.1 What the site must do

1. **Answer first.** Every page opens with one or two sentences that answer
   the question the page exists for. A reader, or an answer engine quoting
   the page, gets the answer before any context.
2. **Show the real thing.** Commands and output on the site are captured from
   a real run of the released binary, not typed from memory. If the output
   changes, the page changes.
3. **Claim only what the code does.** Every sentence about behaviour must be
   true of the latest release. Planned work is labelled `Planned (#NN)` or
   left out.
4. **Serve four readers.** Each page has one primary persona from
   [`docs/personas.md`](../../personas.md): the solo crate maintainer, the
   workspace maintainer, the coding agent in a worktree, and the reviewer of
   agent PRs. Copy is written for that reader's situation, not for "users".
5. **Treat the agent as a reader.** A coding agent fetches the Markdown twin of
   a page and acts on it. A section it retrieves alone must still be correct
   and complete.

## 1.2 Voice

logcraft sounds like a careful maintainer explaining their tool to a peer:
direct, specific, and a little dry. It states what happens, then stops.

| Do | Don't |
| --- | --- |
| Say what the command does: "`bundle` prepends one section to `CHANGELOG.md`." | Say how it feels: "Releases become a breeze." |
| Give the number or the name: "exits 2 and names every missing flag" | Wave at it: "helpful error messages" |
| Use the reader's words for the problem: "merge conflict in `CHANGELOG.md`" | Invent a category: "changelog orchestration platform" |
| Say what logcraft does not do, plainly: "No tag, no push." | Hide limits in a footnote or leave them out |
| Recommend another tool when it fits better | Pretend logcraft fits every repository |
| Write in the present tense, active voice, second person | Write "users can leverage the ability to…" |

### Tone by page type

| Page type | Tone |
| --- | --- |
| Home, Why logcraft | Confident, concrete, short sentences. One idea per section. |
| Tutorial (Quickstart) | Encouraging without cheerleading. "You will see", "Run". Every step has its expected output. |
| How-to guides | Imperative. Assume competence. No background the task does not need. |
| Reference | Neutral, complete, terse. Tables over prose. No advice. |
| Explanation | Reasoned, first person plural is fine ("we chose files over commits because…"). Links to the ADR. |
| Errors and microcopy | Name the problem, then the fix. Never blame the reader. |

## 1.3 Banned words and patterns

Generic AI-marketing copy is a defect. A reviewer rejects a page that contains
any of these, unless the word is inside quoted CLI output.

### Banned words

`seamless`, `seamlessly`, `effortless`, `effortlessly`, `blazing`,
`blazingly`, `lightning-fast`, `powerful`, `robust`, `cutting-edge`,
`next-gen`, `next-generation`, `revolutionize`, `game-changer`,
`supercharge`, `turbocharge`, `unlock`, `unleash`, `empower`, `elevate`,
`harness`, `leverage` (as a verb), `streamline`, `delve`, `world-class`,
`best-in-class`, `enterprise-grade`, `state-of-the-art`, `magic`,
`magically`, `AI-powered`, `intelligent`, `smart` (about logcraft),
`simply`, `just` (as in "just run"), `easy`, `easily`, `painless`,
`hassle-free`, `delightful`, `beautiful` (about output), `modern`,
`ecosystem`, `solution`, and `platform` (about logcraft; "Rust ecosystem" and "your platform" for an OS are fine), `journey`.

### Banned patterns

- **Opening clichés**: "In today's fast-paced world", "Say goodbye to",
  "Meet logcraft", "Introducing", "Tired of…?", "What if…?"
- **Empty triplets**: "Fast, simple, and reliable." Three adjectives with no
  fact behind them.
- **Speed claims without a measurement.** logcraft publishes no benchmarks.
  "Written in Rust" is a fact; "blazing fast" is not.
- **Implied scale or adoption.** No "trusted by", "loved by developers",
  "thousands of teams", star counts, or logo walls.
- **Implying logcraft writes entries.** It never does. No "auto-generated
  changelogs" and no "AI writes your release notes".
- **Exclamation marks**, emoji, and "🚀".
- **"Get started"** as a button label. Name the action: "Install logcraft",
  "Try the quickstart".
- **Future tense for shipped behaviour** ("logcraft will create…"). Use the
  present.
- **"Simply"/"just" before a command.** If the step is short, the reader sees
  that.
- **Unlabelled roadmap.** Any mention of unshipped work carries
  `Planned (#NN)`.

### Words that need care

| Word | Rule |
| --- | --- |
| "automatic", "auto-" | Allowed only for what logcraft computes: the bump, the next version, the issue reference from the branch, the author from git. Never for the entry's wording. |
| "conflict-free" | Allowed for entries ("entries never conflict") and for changelog contribution. Not for the whole release process. |
| "CI" | Allowed. Say which command runs there (`logcraft check --base origin/main`). |
| "agent" | Means a coding agent (a program that edits code and opens pull requests). Not "AI agent" in marketing copy. |
| "release" | logcraft bundles; it does not tag, publish, or push. Write "cut a release" only next to "you tag and publish". |

## 1.4 Terminology

Use these terms, from [`docs/glossary.md`](../../glossary.md), in site copy,
headings, and alt text. The glossary wins over this table; when they disagree,
fix this table.

| Use | Not | Meaning (short) |
| --- | --- | --- |
| **entry** | fragment, changeset, news fragment, change file, note | One YAML file in `.changelogs/` describing one change: `title`, `type`, `bump`, `author`, `issue_ref`. "Fragment" is allowed only when explaining the general technique or comparing with towncrier. |
| **pending entry** | unreleased entry (in prose) | An entry not yet bundled. The CLI prints "Unreleased entries"; quote it as-is in output, use "pending" in prose. |
| **entry directory** | changelog folder, changes dir | `.changelogs/`. Not configurable. |
| **entry type** | category, kind, label | `feat`, `fix`, `breaking`, `chore`, `docs`, or a custom type. |
| **built-in type** | default type | One of the five types logcraft knows without config. |
| **custom type** | user type | Any other type name, such as `security`. Needs a type definition to pass `check`. |
| **type definition** | type config | A `type_definitions.<type>` block: `heading`, `bump`, `order`. |
| **bump level** | bump type, release type | `patch`, `minor`, or `major`. |
| **bump resolution** | version calculation | The release bump is the highest bump level among pending entries. |
| **current version** | old version | The version the next release is computed from. |
| **next version** | new version, upcoming version | The current version incremented by the resolved bump level. |
| **version file** | manifest (alone), package file | A listed manifest logcraft reads and writes: `package.json`, `Cargo.toml`, and so on. "Manifest" is allowed as a plain-English gloss. |
| **version field** | version string | The exact location of the version inside a version file. |
| **changelog file** | changelog (when the file is meant) | The file `bundle` writes, `CHANGELOG.md` by default (`changelog_path`). |
| **file heading** | title, H1 | The `# Changelog` line at the top of the changelog file. |
| **section** / **section heading** | category heading | One `### Heading` block in a release. |
| **bundle** | build, compile, release, merge | The release operation, and the section it writes. |
| **dry run** | preview mode | `bundle --dry-run`. Writes nothing. |
| **check** | lint, validate (as a name) | `logcraft check`. "Validate" is fine as a verb. |
| **entry requirement** | changelog policy (alone) | The rule that a change touching `entry_required.paths` must add an entry. |
| **`Changelog: skip` trailer** | skip tag, skip label | The git commit trailer that skips the entry requirement. The `skip-changelog` PR label is a CI convention in this repo, not a logcraft feature. |
| **agent instructions** | agent prompt, rules file | What `logcraft agents` prints for `AGENTS.md`. |
| **entry schema** | spec | `schemas/entry.schema.json` and `schemas/config.schema.json`. |
| **release archive** | binary, download | `logcraft-<target>.tar.gz` or `.zip` on a GitHub Release. |
| **issue reference** | ticket, issue ID | `issue_ref`, such as `#123` or `PROJ-101`. |
| **output format** | output mode | `--format text` or `--format json`. |
| **dogfooding** | self-hosting | logcraft releases itself with logcraft. |
| **prepend** | append, insert | How `bundle` writes: after the file heading, before older releases. |
| **coding agent** | AI, bot, LLM (as the actor) | A program that edits code and opens pull requests. |

Product name: **logcraft**, always lowercase, also at the start of a sentence
and in titles. In code formatting (`logcraft`) only when it is the command.

## 1.5 Formatting rules

### Headings

- One H1 per page, equal to the page title without the site suffix.
- Headings are sentence case: "Enforce entries in CI", not "Enforce Entries In CI".
- Task headings start with a verb: "Create an entry", "Skip a change".
- Reference headings are the thing itself: "`logcraft check`", "`entry_required`".
- Concept headings may be questions when the page answers one: "Why entries and not commit messages?"
- Never skip a level (H2 to H4). Never put a link or code-only text in an H2 unless the H2 names a command or key.
- **Headings are stable.** A heading's slug is an anchor that agents, other pages, and search results link to. Renaming a heading needs a redirect entry in the anchor map (see [Maintenance](09-maintenance.md#95-stable-urls-and-anchors)).

### The release version

Never type the current release version by hand. Write `{version}`, in prose,
inline code, and code blocks alike (`logcraft {version}`,
`LOGCRAFT_VERSION: {version}`, `…/v{version}/schemas/…`); the build fills in
the version from `Cargo.toml` at the release tag. Keep a version literal only
when it is history ("added in 0.2.0") or belongs to an example project (the
Quickstart's `0.1.0` → `0.2.0`).

### Code blocks

- Every block has a language: `sh` for commands, `console` for a session
  that mixes commands and output, `yaml`, `json`, `toml`, `markdown`, `text`
  for plain output.
- **Commands people copy**: `sh` blocks, no `$` prompt, one command per line,
  comments with `#` above the line they explain. The copy button copies the
  whole block.
- **Sessions that show output**: `console` blocks, `$ ` before each command,
  output unprefixed. The copy button copies only the lines that start with
  `$ `, with the prompt removed.
- **Output alone**: `text` (or `json`) block, introduced by "The output is:"
  or "logcraft prints:".
- **Placeholders**: `<angle-brackets>` in lowercase with hyphens, such as
  `<what-changed-for-users>`, explained in the sentence before the block.
  Exception: when quoting logcraft's own output, keep its placeholder
  (`"<what changed for users>"`, `<feat|fix|breaking|chore|docs>`).
- **Never edit captured output** except to replace a timestamp in a filename
  with `<timestamp>` where the reader's will differ, and say so.
- Wrap command lines at 80 characters with `\`, only when necessary.
- No partial snippets that depend on an earlier block. If a block needs a
  previous step, repeat the step or link to it in the sentence above.

### Callouts

Four kinds, used sparingly (at most two per page):

| Callout | Use for | Label |
| --- | --- | --- |
| Note | A fact the reader might miss that changes nothing if missed | **Note** |
| Important | A fact that makes the task fail if missed (for example `fetch-depth: 0`) | **Important** |
| Planned | Behaviour that is not shipped, with its issue | **Planned (#NN)** |
| Next release | Behaviour on `main` but not in the latest release | **Next release** |

No "Tip", "Pro tip", "Warning" variants. Callout text is plain Markdown
blockquote with the bold label first, so it survives the Markdown twin:

```markdown
> **Important** — `check --base` needs the merge base. In GitHub Actions, set
> `fetch-depth: 0` on `actions/checkout`.
```

### Links

- Link text names the destination: "see [Exit codes](/docs/reference/exit-codes)",
  never "click here", "this page", or a bare URL.
- Link to a heading when the answer is in a section: `/docs/reference/config#entry_required`.
- Link an ADR by number and title the first time on a page:
  "[ADR-014: `logcraft check`](https://github.com/mekanics/logcraft/blob/main/docs/adr/ADR-014-logcraft-check.md)".
- Issue references are links: [#68](https://github.com/mekanics/logcraft/issues/68).
- External links (competitors, specs) open in the same tab and carry no icon.

### Lists, tables, numbers

- Numbered lists for steps that must happen in order; bullets otherwise.
- Tables for anything with two or more attributes per item (flags, keys,
  exit codes, problem codes).
- Numerals for all numbers ("2 problems", "exit 2").
- Dates as ISO `2026-12-07`, the same format `bundle` writes.

### Accessibility

- Every page has a unique `<title>` and one H1.
- Images and recordings: the terminal demo is real text in a `<pre>`, not an
  image or a GIF. If an animated recording is ever added, the text version
  is next to it and the animation respects `prefers-reduced-motion`.
- Colour is never the only signal in output styling (red for exit 1 also
  shows `[exit 1]` as text).
- Tables have header rows. No layout tables.
- Reading level: aim for short sentences (under 25 words) and common words.
  Technical terms come from the glossary and are linked on first use.

## 1.6 Writing for agents

A coding agent reads the site through the Markdown twin of a page, often one
section at a time after retrieval. These rules make that work; they help
human skimmers too.

1. **Self-contained sections.** Each H2 section names its subject in full in
   its first sentence. Write "`logcraft check` exits 2 when…", not "It exits 2
   when…". No "as mentioned above", "this", or "the previous step" across a
   heading.
2. **Exact commands, complete.** A command an agent may run is in a code
   block, with every required flag, in the form that works without a
   terminal: `logcraft gen --title "<what-changed-for-users>" --type feat`.
   Never show the interactive form (`logcraft gen` alone) in an agent-facing
   section.
3. **State the contract, not the vibe.** Exit codes, JSON field names, and
   problem codes are given exactly, in tables. Say what is a contract
   (field names, `code` values, exit codes) and what is not (`message` text).
4. **Say "never" and "must" when the rule is absolute.** "Never edit
   `CHANGELOG.md` directly." Agents weight explicit words.
5. **Put the rule before the reason.** First line: what to do. Then why.
6. **One term per concept.** Use the terminology table. An agent that sees
   "fragment" on one page and "entry" on another may treat them as two things.
7. **No content hidden behind interaction.** Tabs and accordions render all
   their content in the HTML. The Markdown twin has every tab as a sub-heading.
8. **Point to the machine-readable source.** When a page describes a format,
   link the JSON Schema or the `--help` output it comes from.
9. **Name the version.** Agent-facing pages carry "Applies to logcraft {version}"
   under the H1, generated from the release tag.
