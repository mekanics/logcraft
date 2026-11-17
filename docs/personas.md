# Personas

_Who this product is for. Loaded by review-design, plan-design-review, and qa.
Keep terse — this is agent context, not a PM document._

## Alexandre — solo crate maintainer

- **Context:** Saturday, `mekanics/logcraft`, one-tech Rust crate, laptop. He is the only GitHub collaborator. He runs `logcraft gen` on a change and `logcraft bundle` when he tags. Canonical file is already `CHANGELOG.md` at the repo root.
- **Goals:** (1) Record a change in one `gen` and keep coding. (2) Cut a release with `bundle` that writes `CHANGELOG.md` without hand-edits. (3) Never open config unless this repo already disagrees with defaults.
- **Frustrations / anti-goals:** No init interview, no layout questions, no extra flags at release. A prompt he didn't ask for is a defect. Hand-editing `CHANGELOG.md` is out.
- **Design implications:** Defaults are the UI. `init` does not interview. `bundle` never prompts. Commands that write a file print the path they used. Help fits one screen.

## Alexandre — workspace maintainer

- **Context:** `mekanics/n8n-nodes-harvest`, pnpm + Turborepo. Changelog already lives at `apps/n8n-nodes-harvest/CHANGELOG.md`. He is still the only collaborator today; the team is future contributors who must not have to know that path. He wants one `logcraft bundle` from the repo root to version every package. This reopens the PRD non-goal of [monorepo / multi-package versioning](./PRD.md#non-goals).
- **Goals:** (1) One root command versions every package. (2) Nested canonical files stay where they are. (3) Convention lives in config so contributors never type a path.
- **Frustrations / anti-goals:** `cd apps/foo && logcraft bundle` N times at release. Contributors editing nested `CHANGELOG.md` by hand. One root changelog that mixes packages. Moving files so the tool is happy.
- **Design implications:** Home is the repo root, not `cd` into a package. Each package keeps its own changelog file where it already lives. Never merge them. Config teaches the team the paths; contributors only `gen`. `changelog_path` is one package's file — a workspace is N of those, not a different file format.

## Coding agent in a worktree

- **Context:** One of several agents, each in its own git worktree, each opening a PR from a task Alexandre handed off. No TTY on stdin. Throwaway sandbox: logcraft may be installed by `cargo binstall`, `npx`, or `uvx` minutes before use, and often only a repo-local `git config user.name` is set. It knows what `logcraft --help`, `AGENTS.md`, and the committed `docs/` tell it, nothing more.
- **Goals:** (1) Decide whether this change needs an entry, and pick the right type and bump. (2) Create the entry in one non-interactive command. (3) Confirm from output it can parse that the entry is picked up and the next version is what it expects.
- **Frustrations / anti-goals:** A prompt that blocks forever, or fails with an error that doesn't name the missing flag. A silently wrong value (an empty author) that only a human spots later. Output it has to scrape. Rules that exist only as prose, so it has to guess.
- **Design implications:** Every input has a flag, and a missing one without a TTY is an error naming that flag. Every read command has `--format json`. Policy (which changes need an entry) lives in config and is enforced by `logcraft check`, not by `AGENTS.md` prose. Fail closed: an agent can't tell when a guess was wrong.

## Alexandre — reviewer of agent PRs

- **Context:** Reviews the PRs the agents above open, several a day, often on a phone between other work. The diff is long; the entry is the one line that says what changed for users.
- **Goals:** (1) Read the entry and know what the change means for users, without reading the code. (2) Trust that a PR with no entry needed none. (3) Never fix a changelog line at release time.
- **Frustrations / anti-goals:** A missing entry found at `bundle`. A `breaking` change filed as a `patch`. Entry wording that restates the commit instead of the user-facing effect.
- **Design implications:** The entry is part of what gets reviewed: one YAML file, readable in a diff. CI enforces whether an entry is present and well-formed, so review covers only wording and judgment. logcraft never writes the wording itself: the author writes it and the reviewer approves it.
