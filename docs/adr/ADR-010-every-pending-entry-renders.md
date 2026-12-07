# ADR-010: Every pending entry renders

**Date**: 2026-08-23
**Status**: Accepted
**Deciders**: Project maintainer
**Amends**: [ADR-003](./ADR-003-type-definitions-map-for-entry-types.md)
**Amended by**: [ADR-016](./ADR-016-entry-files-fail-closed-and-yaml-is-an-entry-extension.md) — an entry file that cannot be read stops
the command instead of rendering a subset

## Context

ADR-003 gave each entry type an `omit` facet: hide the section from
`CHANGELOG.md` while still counting the entries toward bump resolution.
The intended use was `chore` and `docs` — internal work that should bump a
patch without appearing in the public changelog.

Two reproductions against the built binary showed the facet does not do
that job:

1. **An omitted entry produces zero bytes in any mixed release.** `resolve_bump`
   is `max()` over `Patch < Minor < Major`, and `omit` is set on
   patch-defaulting types — the identity element. A patch chore next to a
   feat cannot move the version. The README's "entries still count toward
   the version bump" is true and worth nothing. `resolve_omit` is never
   consulted by `resolve_bump`.
2. **The one shape where it matters is a defect.** A chore/docs-only release
   writes `## [x.y.z] - date` and no body. `render_markdown` emits the `##`
   line before it skips groups. Untested, and reachable only because `omit`
   exists.

This repository has never rendered a changelog. Four of ten pending entries
were omitted types and would have been deleted at bundle having contributed
nothing. One of them (`unreleased_dir` removal) was a config-surface
breaking change typed `chore` and therefore invisible.

The honest design behind hidden entries is a policy/mechanism split:
contributors always `gen`, the repo decides what is public. That design
needs a CI gate ("every PR needs an entry") that logcraft does not have
and does not plan. Without the gate, "do not create the entry" is a
complete answer. The persona is a solo maintainer, so contributor and
policy-setter are the same person.

## Options Considered

### Option 1: Delete `omit`

- Pros: makes the empty-release shape unconstructible; removes a `TypeDef`
  facet whose best case is zero output; markdown and JSON then describe the
  same set.
- Cons: a config that set `omit: true` starts rendering chores with no
  signal (serde ignores unknown keys). No `logcraft check` gate can be
  satisfied with a no-op entry.

### Option 2: Keep `omit`; error when every entry is omitted

- Pros: cheapest code change.
- Cons: pays maintenance on a field whose mixed-release case is still a
  no-op.

### Option 3: Render omitted entries in a collapsed "Internal changes" block

- Pros: coherent destination for the entries.
- Cons: Keep a Changelog is for humans; internal churn does not belong
  there. New rendering surface for a need nobody has voiced.

### Option 4: Replace with Changesets' `bump: none` (visible, no bump)

- Pros: inverse semantics, useful if a required-entry CI gate appears.
- Cons: answers a problem logcraft does not have. Revisit only if
  `logcraft check` ships.

## Decision

**Chosen**: Option 1 — delete `omit`.

Every pending entry renders. Chores and docs either earn a changelog line
or are not written. `TypeDef` keeps `heading`, `bump`, and `order`.
`resolve_omit`, the `gen` note, and the `list` `[omit]` marker go with the
field.

Migration is silent: neither `Config` nor `TypeDef` uses
`#[serde(deny_unknown_fields)]`, so a config that still says `omit: true`
keeps loading and the key is dropped. That satisfies the PRD constraint
that an older config must keep loading. The cost, accepted: an adopter who
set `omit: true` gets chores in their changelog with no warning, and
ADR-003's silent-typo pitfall (`heding:`) stays open. Blast radius is one
known config — this repo — which is edited as part of this change.
logcraft is pre-1.0.

## Consequences

### Positive

- A chore-only release renders a Chores section instead of a bare version
  heading.
- Markdown `bundle` and `--format json` describe the same entry set.
- One fewer `TypeDef` facet and one fewer resolver.

### Negative / Trade-offs

- You cannot cut a release with an empty changelog section. `bundle` still
  errors on `NoEntries`, so a re-publish after a failed `cargo publish`
  means editing `Cargo.toml` by hand. That is correct: a release with
  nothing to tell users is not a changelog event.
- A config that still sets `omit: true` is ignored without a warning.
- Reintroducing suppression later is a second public reversal of the
  documented promise that every pending entry renders.

## Implementation Notes

- `omit` must not return as a `TypeDef` field. Unknown keys stay ignored
  (no `deny_unknown_fields`) so old configs keep loading.
- Tests pin both halves of silent ignore: a YAML file with `omit: true`
  loads, and a chore-only bundle of that config renders `### Chores`.
- `unreleased_dir` was removed earlier and typed `chore`; its pending
  entry is deleted rather than retyped `breaking`. That config-key
  removal therefore ships unannounced. Deliberate, same outcome `omit`
  would have produced, now a call rather than a side effect of a type
  label.
