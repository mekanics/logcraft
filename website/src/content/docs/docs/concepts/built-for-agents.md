---
title: Designed for callers without a terminal
description: 'No logcraft command waits for input without a terminal, read commands speak JSON, and check enforces the entry rule that lives in config.'
type: explanation
sidebar:
  label: Designed for callers without a terminal
  order: 3
next:
  link: ../../guides/coding-agents/
  label: Use logcraft from a coding agent
---

logcraft treats coding agents, CI, and scripts as first-class callers: no command waits for input without a terminal, read commands speak JSON, and the rule for which changes need an entry lives in config and is enforced by `check`.

The file-per-entry format already suits parallel work: ten pull requests from ten agents add ten files and never conflict. What an agent needs on top of that is an interface it can drive without a person at a keyboard. See [ADR-013: Coding agents are first-class users of the CLI](https://github.com/mekanics/logcraft/blob/main/docs/adr/ADR-013-agents-are-first-class-users.md).

## Four rules every command follows

1. **No prompt without a terminal.** Only `logcraft gen` prompts, and only when stdin and stderr are both terminals. Otherwise it collects every missing input, fails once, names each missing flag, and exits 2. A caller fixes its command in one retry instead of hanging or guessing.
2. **stdout is a contract.** `list`, `status`, `version`, `check`, and `bundle` take `--format json`. Their output is one JSON object or nothing; errors go to stderr with a non-zero exit code. Field names and `check`'s problem codes are stable: renaming or removing one is a breaking change in logcraft's own changelog. See [JSON output](../../reference/json-output/).
3. **Policy in config, enforced by the tool.** Which paths need an entry is `entry_required.paths` in `.changelogs/config.yml`, and `logcraft check` enforces it, in CI, in a git hook, and in the agent's own loop. `logcraft agents` turns the same config into instructions for `AGENTS.md`.
4. **Product docs are committed.** logcraft's own PRD, architecture, and decision records are in its repository, so every worktree and every agent reads the same rules.

Exit codes follow the same idea: 0 for success, 1 for a problem in the repository, 2 for a usage error or a `check` that could not decide. A caller can branch on the code without parsing text. See [Exit codes and errors](../../reference/exit-codes/).

## Why not an MCP server

logcraft has no MCP server or other agent-only interface. A command-line tool that never prompts without a terminal, prints JSON, and has stable exit codes is already an interface an agent can use: every coding agent can run a shell command. A second surface would be a second contract to keep in step with the first, and the two would drift. One interface serves agents, CI, scripts, and people at a terminal alike.

## Why policy is config and not prose

An `AGENTS.md` that says "add a changelog entry for user-visible changes" relies on the agent reading it and agreeing with it. Nothing checks that it did. The miss shows up at release time, when it is expensive to fix.

`entry_required.paths` turns the rule into something a program can check. `logcraft check --base origin/main` fails the pull request that needs an entry and has none, and prints the command that adds one. An agent can run the same check before it opens the pull request. The prose in `AGENTS.md` shrinks to what `logcraft agents` generates from the config, so the instructions and the check cannot disagree.

## What the reviewer still owns

`check` decides whether an entry is present and well-formed. It cannot decide whether the title says what changed for users, whether a `fix` is really `breaking`, or whether a `Changelog: skip` was the right call. Those judgments stay with the person who reviews the pull request, and logcraft never rewrites the wording they approve. See [Review entries in pull requests](../../guides/review-pull-requests/).
