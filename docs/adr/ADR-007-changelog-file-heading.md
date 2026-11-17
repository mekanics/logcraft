# ADR-007: Changelog files open with `# Changelog`

**Date**: 2026-08-22
**Status**: Accepted
**Deciders**: Project maintainer

## Context

Markdown `bundle` concatenates the new release at byte 0 of the changelog
file. The file therefore starts with `## [version] - date`. GitHub's common
default, [Keep a Changelog](https://keepachangelog.com/), and
[Common Changelog](https://common-changelog.org/) all require a first-level
heading:

```markdown
# Changelog
```

Changesets uses `# <package-name>` instead. logcraft is a one-changelog-file
tool ([ADR-006](./ADR-006-cwd-relative-changelog-path.md)), not a
per-package publisher, so the GitHub/Common Changelog title is the one that
fits.

Putting `# Changelog` inside `render_markdown` would repeat it on every
bundle. The heading is a property of the file, not of a release.

The SAD currently says existing changelog content is never parsed. Honouring
an H1 means recognizing it so the new release is inserted after it, not
above it. Prior `##` releases stay untouched — that is still the PRD
non-goal (no editing of released history).

## Options Considered

### Option 1: Hardcoded `# Changelog`; insert after the opening H1

Inject `# Changelog` when the file is new or has no ATX H1. Preserve a
custom H1 and any preamble before the first `##`. `render_markdown` still
emits only the release. No new config key.

- Pros: matches GitHub/Common Changelog; one deep compose **interface**;
  adopters who already wrote `# History` keep it; a hand-written Keep a
  Changelog preamble survives.
- Cons: prepend is no longer naive concatenation; a headingless file gains
  bytes at the top on the next bundle.

### Option 2: Keep a Changelog preamble on new files

Also write the two-paragraph "All notable changes…" blurb.

- Pros: closer to Keep a Changelog's "what goes at the top" page.
- Cons: marketing copy in every new file; the user asked for a file
  heading, not a preamble; a human can still add the blurb and option 1
  preserves it.

### Option 3: Configurable `changelog_heading`

- Pros: `docs/history.md` could open with `# History`; a monorepo package
  could mimic Changesets.
- Cons: a second layout knob next to `changelog_path` for a string that
  does not vary in this product; PRD goal 4 is about _section_ names, not
  the file title. Rejected in grilling.

### Option 4: Heading only when creating a new file; keep byte-0 prepend

- Pros: no parse.
- Cons: the second bundle places `## [next]` above `# Changelog`. The
  heading cannot survive without an insertion point.

## Decision

**Chosen**: Option 1 — hardcoded `# Changelog`; insert after the opening H1.

The compose **interface** is a pure function in `format` (`compose_changelog`).
`prepend_to_changelog` stays the write **adapter**. No config key. No
preamble generated. JSON and `init` unchanged.

## Consequences

### Positive

- New and headingless changelog files look like GitHub's default.
- Subsequent bundles cannot bury the H1.
- Custom titles and Keep a Changelog preambles are not destroyed.

### Negative / Trade-offs

- Prepend slightly parses the file: opening ATX H1, then the first line
  that is `##` or deeper. It does not parse or rewrite release bodies.
- A hand-maintained `## Unreleased` sits below the newly bundled release.
  logcraft does not generate Unreleased ([ADR-002](./ADR-002-flat-changelogs-directory.md));
  special-casing it is out of scope.
- Setext H1s (`Changelog\n=========`) are not recognized; the file is
  treated as headingless and gains an ATX `# Changelog` at the top.

## Implementation Notes

- `FILE_HEADING` is `"# Changelog"`. Not configurable.
- ATX H1 means a line that starts with `# ` (exactly one `#`, then a
  space). `##` is a release heading, not a file heading.
- Insertion point: after the H1 and any lines before the first ATX heading
  of level 2–6. If there is no H1, inject `FILE_HEADING` at the start of
  the file.
- `render_markdown` must not emit the file heading.
- `--dry-run` may prefix the printed release with `# Changelog` when that
  heading would be injected; it must not print the rest of the existing
  file.
- `--format json` still writes nothing.
- `init` still does not create the changelog file.
