---
title: Why entries and not commit messages
description: 'Commit messages are written for maintainers and changelogs for users, so logcraft asks for a deliberate entry instead of deriving one from commits.'
type: explanation
sidebar:
  label: Why entries and not commit messages
  order: 2
next:
  link: ../built-for-agents/
  label: Designed for callers without a terminal
---

A commit message is written for the people who maintain the code; a changelog is written for the people who use it, so logcraft asks for a separate, deliberate entry instead of deriving one from commits.

## Two audiences

A commit message answers "what did this change in the code, and why?" for the next person who reads `git log`. A changelog line answers "what is different for me?" for someone who upgrades. The two often differ. "Refactor session middleware" is a good commit message. The changelog line for the same commit is "Fix the login redirect loop after a session expires", or nothing at all if users see no difference.

Tools that build the changelog from commits, such as those built on Conventional Commits, ask the commit to serve both readers. That works well for teams that write every commit subject for users and keep one commit per change. When it holds, those tools are a good fit, and [Why logcraft](../../../why/) says when to pick them.

## What squash and rebase do to commit-derived changelogs

A commit-derived changelog depends on the commit history that reaches the main branch. Squash merges replace a branch's commits with one message that whoever merges writes, often from the pull request title. Rebases and fixup commits rewrite or remove the messages the changelog would have used. The changelog then reflects how the branch was merged, not what changed.

An entry is a file in the pull request. It survives a squash, a rebase, or a merge commit unchanged, because it is content, not history.

## Why agent-written commits widen the gap

Coding agents commit often and describe each step of their work: "Add test for parser edge case", "Fix lint", "Address review comments". Those messages are accurate for the code and useless to a user. A changelog derived from them grows longer and says less. With an entry, the agent writes one line for users per change, once, and a reviewer approves it in the same pull request. See [Designed for callers without a terminal](../built-for-agents/).

## Why logcraft does not write the entry

logcraft has no LLM in it and makes no network calls, at run time or behind a flag. It does not summarise the diff into an entry. The author of the change, a person or an agent, already has the best context about what changed for users; a summary written later from the diff has less. logcraft's job is to check what the author wrote, not to write it.

This also keeps logcraft a single binary that works offline, in CI, and in a sandbox, with output that does not change from one run to the next. See [ADR-013: Coding agents are first-class users of the CLI](https://github.com/mekanics/logcraft/blob/main/docs/adr/ADR-013-agents-are-first-class-users.md).

## The cost: one more file per change

An entry is one more file in every user-visible pull request, and someone has to write its title. That is the price of a changelog written for users.

The risk is that the file is forgotten. `logcraft check --base origin/main` in CI removes that risk: it fails a pull request that changes a path listed in `entry_required.paths` and adds no entry, and prints the exact `logcraft gen` command to run. A change that needs no entry passes with a `Changelog: skip` trailer, which a reviewer sees. See [Require entries in CI and git hooks](../../guides/enforce-in-ci/).
