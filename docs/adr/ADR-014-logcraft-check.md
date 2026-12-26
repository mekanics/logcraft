# ADR-014: `logcraft check` enforces entry validity and the entry requirement

**Date**: 2026-11-18
**Status**: Accepted
**Deciders**: Project maintainer
**Amended by**: [ADR-016](./ADR-016-entry-files-fail-closed-and-yaml-is-an-entry-extension.md) — `.yaml` is an entry extension, `wrong_extension`
becomes `misnamed_config`, and the other commands fail on an unreadable entry

## Context

Whether a change needs an entry was prose in `AGENTS.md` and `CONTRIBUTING.md`; nothing enforced it ([ADR-013](./ADR-013-agents-are-first-class-users.md)). The failure is found at release time, if at all: with several agents opening PRs at once, the one that forgot its entry merges unnoticed. A second gap is worse. `load_entries` skips an unparseable entry with a stderr warning, so `bundle` releases without it.

Existing tools already fail a change that has no fragment (changesets `status --since`, towncrier `check --compare-with`). What they lack, and ADR-013 requires, is path policy in config, an opt-out that lives in git so it works on any forge, machine-readable output with the exact remedy, and exit codes that separate "fix the change" from "could not check".

## Options Considered

### Option 1: Keep the policy in prose

- Pros: no code. Works when every author reads `AGENTS.md`.
- Cons: policy that is not enforced is not followed. Every adopting repository re-writes the same prose.

### Option 2: A `check` command with path policy in config

- Pros: one non-interactive, machine-readable gate that serves CI, the pre-push hook, and an agent's own loop. Fails closed.
- Cons: a new config key and a `git` dependency for one command.

### Option 3: Infer from the diff whether the bump fits

- Pros: catches a wrong bump.
- Cons: the tool guesses. ADR-013 rules this out; the reviewer judges wording and bump.

## Decision

**Chosen**: Option 2.

```
logcraft check [--base <REF>] [--allow-missing] [--format text|json]
```

### Entry validation (always)

Every pending entry is validated, not only added ones. A file fails with one problem per rule it breaks:

| Code | Fails when |
| --- | --- |
| `unparseable` | the YAML is not a valid entry, including a missing `title`, `type`, or `bump` key. Never skipped with a warning. |
| `wrong_extension` | a non-hidden `.yaml` file is in `.changelogs/` (logcraft reads only `.yml`). |
| `empty_title` | `title` is empty or whitespace. |
| `missing_author` | `author` is absent and `require_author: true` is set. Without the key, a missing author is valid. |
| `unknown_type` | the type is neither built-in nor a key of `type_definitions`. Matching is exact: `Feat` is unknown. See the ADR-003 amendment. |
| `bump_below_default` | `bump` is lower than the type's default, resolved as `type_definitions[id].bump`, then the built-in bump. A higher bump is valid. A defined custom type with no `bump` has no default and accepts any bump. |

A project that means something else by a type redefines its default, for example `type_definitions.breaking.bump: minor` before 1.0.

### The entry requirement (with `--base`)

```yaml
entry_required:
  paths: ["src/**", "Cargo.toml"]   # empty or absent = never required
```

`--base <REF>` compares `git diff --name-status --no-renames -z --relative <REF>...HEAD`. A change matching `entry_required.paths` needs an **added** `.changelogs/<name>.yml` in the range. First match wins:

| Status | When |
| --- | --- |
| `not_required` | no `entry_required.paths`, or no changed path matches (an empty range is this) |
| `satisfied` | an entry file was added in the range |
| `skipped` (`trailer`) | a commit in `<REF>..HEAD` has a `Changelog: skip` trailer |
| `skipped` (`allow_missing`) | `--allow-missing` was passed |
| `missing` | otherwise; lists the matched paths and the `logcraft gen` command |

Only an added entry satisfies the rule. Modifying or deleting an existing entry does not, and neither does `config.yml` or a hidden file. A rename is a delete plus an add, and both paths are matched. Paths are relative to the current directory and changes outside it are ignored ([ADR-006](./ADR-006-cwd-relative-changelog-path.md)).

With `--base`, git always runs, even when `entry_required` is absent, so a misconfigured CI fails on day one. `--allow-missing` requires `--base` and skips only this rule; entries are still validated.

### The `Changelog: skip` trailer

The opt-out lives in git so it works on any forge. git parses the trailer (`%(trailers:key=Changelog,valueonly)`, git 2.22 or later), so the key is case-insensitive and `Changelog: skip` in the middle of a message body is prose, not a trailer. The value is compared trimmed and case-insensitively. A trailer on any commit in `<REF>..HEAD` skips the requirement. If a commit with the trailer and an added entry are both present, the entry wins (`satisfied`).

### Glob semantics

`entry_required.paths` uses [`globset`](https://docs.rs/globset) with `literal_separator(true)`:

- `*` matches within one directory and never crosses `/`: `src/*.rs` does not match `src/a/b.rs`.
- `**` crosses directories: `src/**` matches `src/a.rs` and `src/a/b/c.rs`.
- `Cargo.toml` matches only the file at the current directory root.
- Patterns are CWD-relative. An absolute pattern, one containing `..`, or an invalid glob exits 2 and names the pattern.
- Paths under `.changelogs/` never match, whatever the pattern, so a requirement can never be circular.

### Exit codes

| Code | Meaning | stdout |
| --- | --- | --- |
| 0 | release-ready | the report |
| 1 | a rule failed; fix the change | the report. In text it ends with `FAILED: N problem(s)` and stderr is empty; with `--format json`, `Error: check failed: N problem(s)` on stderr (#121) |
| 2 | could not check: invalid config or pattern, no `git`, not a repository, unknown base, no merge base (shallow clone), or a usage error such as `--allow-missing` without `--base` | empty; the reason on stderr |

`check` fails closed: if it cannot compute the diff it never passes. In a shallow clone with no merge base the message says to fetch full history (`fetch-depth: 0` in GitHub Actions). Only `check` uses this 0/1/2 split; other commands keep their exit codes. It never reads stdin.

### JSON

`--format json` prints exactly one value to stdout. Field names and `code` values are the contract (ADR-013 rule 2); `message` text is not.

```json
{
  "ok": false,
  "entries": [
    { "file": ".changelogs/x.yml", "problems": [ { "code": "unknown_type", "message": "…" } ] }
  ],
  "entry_required": {
    "base": "origin/main",
    "status": "missing",
    "matched_paths": ["src/main.rs"],
    "skipped_by": null
  },
  "remedy": "logcraft gen --title \"<what changed for users>\" --type <feat|fix|breaking|chore|docs>"
}
```

- `entries` lists only files with problems; it is empty when every entry is valid.
- `entry_required` is `null` without `--base`. `status` is one of `not_required`, `satisfied`, `skipped`, `missing`. `skipped_by` is `trailer`, `allow_missing`, or `null`. `matched_paths` is filled only when `status` is `missing`.
- `remedy` is non-null only when `status` is `missing`. It lists the built-in types and every key of `type_definitions`.
- Problem codes: `unparseable`, `wrong_extension`, `empty_title`, `missing_author`, `unknown_type`, `bump_below_default`.

## Consequences

### Positive

- A PR that needs an entry and has none fails in CI, in the pre-push hook, and in an agent's own loop, with the exact command that fixes it.
- An invalid entry can no longer be dropped silently at release time.
- Renovate states its skip in git: `renovate.json` sets `"commitBody": "Changelog: skip"`.
- `--allow-missing` lets CI map a `skip-changelog` label to the opt-out, which a reviewer on a phone can add and cannot amend a commit.

### Negative / Trade-offs

- `check` needs `git` 2.22 or later, a hard error without it. An older git that rejects the trailer format makes `check --base` exit 2, never pass.
- In a pre-push hook a stale local `origin/main` widens the range: it can over-require, or pick up another commit's trailer. CI fetches fresh and is the gate.
- The glob contract (`*`, `**`, `literal_separator`), the trailer string, the `entry_required.paths` key, and the exit codes are one-way doors: changing them breaks adopting repositories' CI.
- A misspelt config key (`entry_requried:`) is silently ignored and disables the rule. Tracked in #110, alongside the JSON Schemas (#101).
- `bundle` still warns and skips an unparseable entry. Tracked in #109.

## Implementation Notes

- Rules live in `src/check.rs` and are pure: `entry_problems`, `PathPolicy`, `requirement`, `remedy`. Git semantics live in `git::range_changes`. `commands/check.rs` computes the whole `CheckOutput` first and prints it once, so stdout is valid JSON or empty.
- `entry::scan_entries` is strict; `load_entries` is rebuilt on it and keeps its warn-and-skip behaviour for `bundle`, `list`, and `status`.
- In CI, `actions/checkout` needs `fetch-depth: 0` so `origin/<base>` and the merge base exist.
- This repository adopts it in the same change ([ADR-005](./ADR-005-dogfood-logcraft.md)): `entry_required.paths: ["src/**", "Cargo.toml"]`, `.github/workflows/changelog.yml`, a lefthook `pre-push` command named `changelog`, and the Renovate `commitBody`.
- Out of scope: judging whether a bump fits the diff, making `bundle` fail on unparseable entries, a GitHub Action (#58), exclude patterns, and detecting the base from CI environment variables.
