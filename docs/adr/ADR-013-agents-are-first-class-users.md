# ADR-013: Coding agents are first-class users of the CLI

**Date**: 2026-11-17
**Status**: Accepted
**Deciders**: Project maintainer

## Context

Most changes to this repository are now written by coding agents, several at once, each in its own git worktree, each opening a PR for a human to review. Adopting repositories are moving the same way. The file-per-entry design ([ADR-001](./ADR-001-file-per-entry-changelog-fragments.md)) already suits that: N parallel PRs add N entry files and never conflict. The CLI around it was designed for one person at a terminal, and it shows. As of 2026-11-17 on `main`:

- `gen` asks for every missing value. With no TTY, a missing `--bump` fails with `IO error: IO error: not a terminal`, which names no flag. With a pseudo-terminal attached, it waits forever. `AGENTS.md` has to warn about this.
- `gen` reads only the global `git config user.name`. In a sandbox with only a repo-local name, the failed author prompt is swallowed and the entry is written with `author: ''`.
- Only `bundle` has `--format json`. `list`, `status`, and `version` print only human text.
- Whether a change needs an entry is prose in `AGENTS.md` and `CONTRIBUTING.md`. Nothing enforces it.
- The product docs (`docs/`) were excluded from git in one checkout, so agents in worktrees never saw the vision or the ADRs.

The personas listed CI as "a consumer, not a persona". Agents are different from CI: they make the judgment calls the format depends on (does this change need an entry, which type, which bump).

## Options Considered

### Option 1: Keep agents as a documentation concern

- Pros: no code change. `AGENTS.md` already works when every flag is passed.
- Cons: every adopting repo re-writes the same prose. Workarounds (`pass --author in a sandbox`) stay in docs instead of the tool. Policy that isn't enforced isn't followed, and the miss surfaces at release time.

### Option 2: Agent-native CLI — agents are a persona, and the tool owns entry policy

- Pros: one non-interactive, machine-readable contract that serves agents, CI, and scripts. "Does this change need an entry?" becomes config plus `logcraft check`, enforced in CI. Prose in `AGENTS.md` shrinks to what `logcraft agents` can generate.
- Cons: new config key and a new command to keep backward compatible. `check` depends on `git` diff semantics.

### Option 3: Agent-authoring — logcraft drafts entries from the diff with an LLM

- Pros: zero authoring effort.
- Cons: breaks the no-network constraint and the single-binary promise. Contradicts the "no commit parsing" non-goal, whose reason (a changelog's audience is not a commit log's audience) gets stronger when commits are agent-written. The agent that made the change already has better context than a post-hoc summary of the diff.

## Decision

**Chosen**: Option 2.

The format is already right for parallel agents. What fails is the interface. Making it non-interactive, machine-readable, and self-enforcing serves every non-human caller at once, and costs a human at a terminal nothing. Option 3 is rejected: logcraft **checks** what the author wrote; it does not write it.

## Consequences

### Positive

- A new persona ([coding agent in a worktree](../personas.md)) and a reviewer persona drive design reviews.
- CLI rules every command follows from now on:
  1. **No stdin without a TTY.** Collect every missing input, fail once, name each flag, exit 2.
  2. **stdout is a contract.** `--format json` output is valid JSON or empty; errors go to stderr with a non-zero exit code. Adding a JSON field is compatible. Renaming or removing a field, like changing a field's type (including making it nullable), is `breaking` once a release has shipped. Before the first release, the contract may still be corrected.
  3. **Policy in config, enforced by the tool.** Which paths require an entry is config; `logcraft check` enforces it.
  4. **Product docs are committed.** `docs/` is tracked so every worktree and agent reads the same PRD, SAD, and ADRs.
- Work is tracked in the agent-native CLI epic #104: #97, #98, #99, #100, #101, #102.

### Negative / Trade-offs

- `logcraft check` adds a `git` dependency for one command (like `commit: true`: a hard error there, still optional for `gen`).
- A new `entry_required` config key must stay optional and backward compatible ([ADR-005](./ADR-005-dogfood-logcraft.md)).
- Distribution priorities shift toward channels agents use in throwaway sandboxes (`cargo binstall`, `npx`, `uvx`, a GitHub Action) relative to system package managers.

## Implementation Notes

- Every new command or flag is reviewed against the coding agent persona: can it run with stdin not a TTY, and does it have a parseable output?
- No LLM calls and no network access, at run time or behind a flag.
- This repository adopts `logcraft check` in CI once it ships, and generates its `AGENTS.md` changelog section with `logcraft agents` (dogfooding, ADR-005).
