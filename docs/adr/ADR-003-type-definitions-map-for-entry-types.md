# ADR-003: `type_definitions` map as the single type extension point

**Date**: 2026-08-22 (retroactive — decision made in `e63368f`)
**Status**: Accepted
**Deciders**: Project maintainer

## Context

Entry types started as a closed set — `feat`, `fix`, `breaking`, `chore`,
`docs` — with hardcoded section headings, hardcoded ordering, and a hardcoded
default bump each. Three demands arrived at once and all of them were per-
project:

- Section naming: some projects want "Bug Fixes", not "Fixes".
- New types: `security`, `perf`, `refactor` — with their own placement, since a
  `security` section belongs above `feat`.
- Suppression: `chore` and `docs` entries should still influence the version
  bump, but not appear in the CHANGELOG.

Solving these as three separate config keys (`types`, `headings`, `omit`, plus
something for ordering) would mean four lists that have to be kept in sync by
hand, with no way for the tool to tell whether an entry in one is missing from
another.

## Options Considered

### Option 1: Parallel config keys — `types`, `headings`, `order`, `omit`

- Pros: each key is trivially simple; a project that only wants to rename one
  heading writes one line.
- Cons: four keys keyed by the same identifier with no structural link. A typo
  in one silently desynchronises the set, and every consumer must cross-
  reference four lookups.

### Option 2: A single `type_definitions` map, type ID → `{heading, bump, order, omit}`

- Pros: one entry per type, all its behaviour in one place; adding a facet later
  means adding a field, not a top-level key. Insertion order is available for
  free as prompt order. All fields optional, so overriding one facet of a
  built-in type is one line.
- Cons: needs an order-preserving map (`IndexMap`) rather than the standard
  `HashMap` or `BTreeMap`; every consumer needs a resolver rather than a direct
  read.

### Option 3: Keep types closed; add facets only for the five built-ins

- Pros: smallest surface; no custom-type handling anywhere.
- Cons: fails the actual requirement — `security` and `perf` are the motivating
  cases. Would push projects to abuse `chore` for everything unlisted.

## Decision

**Chosen**: Option 2 — a single ordered `type_definitions` map.

Grouping a type's facets under its identifier makes desynchronisation
impossible to express, which is the failure mode Option 1 invites. `IndexMap`
turns YAML authoring order into prompt order, so the config file reads as the
UI a contributor sees. Built-in types remain as a fallback layer rather than
being replaced, so an empty config keeps working unchanged.

`EntryType` gains a `Custom(String)` variant with `#[serde(untagged)]`, which
makes any unrecognised type string parse successfully instead of erroring — the
open set that `security` and `perf` require.

## Consequences

### Positive

- Arbitrary types work with no code change; unknown types fall back to the raw
  name as the heading and `order` 99, placing them last.
- Overriding one facet of a built-in is one line — the other facets keep their
  built-in values.
- Omitted types still count toward bump resolution, which is what makes it safe
  to hide `chore` and `docs` from the CHANGELOG. `gen` prints a note when an
  omitted type is selected, so the behaviour is not a surprise.
- `logcraft list` shows the resolved heading and an `[omit]` marker, so the
  config's effect is visible before a release.

### Negative / Trade-offs

- Four resolver functions (`resolve_heading`, `resolve_default_bump`,
  `resolve_order`, `resolve_omit`) exist purely to implement the fallback
  chain; every new facet adds a fifth.
- `EntryType::Custom` makes typos silent: `feet` becomes a valid custom type
  with a "feet" section rather than an error.
- Two sources of truth for built-in behaviour — the `impl EntryType` methods
  and the config map — kept coherent only by the resolvers.

## Implementation Notes

- Resolution order is always `type_definitions[id].<facet>` → built-in
  `EntryType` method → hardcoded fallback. Never read `type_definitions`
  directly from a consumer; go through the resolver.
- `type_definitions` must stay an `IndexMap`. Switching to `HashMap` or
  `BTreeMap` silently breaks `prompt_types()` ordering.
- An empty `type_definitions` falls back to the built-in list in
  `Config::prompt_types()` — this is the backward-compatibility path and is
  covered by `test_config_without_type_definitions_is_backward_compatible`.

## Amendment (2026-08-23)

`omit` was removed. See [ADR-010](./ADR-010-every-pending-entry-renders.md).

The claim above that omitted types "still count toward bump resolution, which
is what makes it safe to hide `chore` and `docs`" is false under `max()` with
a patch default: a patch entry cannot move a maximum that already contains
anything, and an all-omitted release produced a version heading with no body.
`omit` is no longer a facet of `TypeDef`. A config that still sets `omit:`
keeps loading; the key is ignored.

## Amendment (2026-11-18)

`logcraft check` makes the typo risk above checkable. See
[ADR-014](./ADR-014-logcraft-check.md).

An entry whose type is neither built-in nor a key of `type_definitions` fails
`check` with `unknown_type`. Defining the type under `type_definitions` fixes
it; the definition may be empty (`security: {}`). Matching is exact, so `Feat`
is unknown. Every other command still accepts any type string: `list`,
`status`, and `bundle` render an undefined type under its raw name and sort it
last. The `Custom(String)` variant and the "unknown types fall back to the raw
name" behaviour are unchanged; only `check` is stricter.

A type with a configured bump also gets a floor: `check` fails an entry whose
`bump` is lower than that default. A defined custom type with no `bump` has no
floor.
