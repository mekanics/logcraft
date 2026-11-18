# Agent notes

## Product context

Read these before changing behaviour. They are the source of truth for scope:

- [`docs/PRD.md`](docs/PRD.md): vision, goals, non-goals. Coding agents are a target user ([ADR-013](docs/adr/ADR-013-agents-are-first-class-users.md)).
- [`docs/personas.md`](docs/personas.md): who each change is for, including the coding agent persona.
- [`docs/SAD.md`](docs/SAD.md) and [`docs/adr/`](docs/adr/): architecture and the decisions behind it. A change that contradicts an ADR needs a new or amended ADR in the same pull request.
- [`docs/glossary.md`](docs/glossary.md): use these terms in code, docs, and CLI output.

Every new command or flag must run with stdin not a TTY and fail by naming any missing flag (ADR-013).

## Changelog entries

Changelog entries are for user-visible changes only. The types live in `.changelogs/config.yml`: `feat`, `fix`, `breaking`, and `docs` or `chore` when a user of the published tool would notice the change.

Many pull requests need no entry. Skip one for dependency bumps (including Renovate), CI or tooling-only changes, refactors, internal docs, and tests-only changes.

Rule of thumb: if someone using the published `logcraft` binary would not notice the change, do not add an entry.

When an entry is needed, create it with this repo's binary. `--title` and `--type` are required; `--bump` defaults to the type's bump, so pass it only to override it or for a custom type with no configured bump. Without a terminal, `gen` never prompts: it exits 2 and names every missing flag.

```sh
cargo run -- gen --title "Fix the version parser" --type fix --issue "#93"
```

The default bump follows the type in `.changelogs/config.yml`: `major` for `breaking`, `minor` for `feat`, `patch` for `fix`, `chore`, and `docs`. When `--author` is omitted, `gen` reads `default_author`, then `GIT_AUTHOR_NAME`, then the effective `git config user.name`. A blank value from any of these counts as unset. With `require_author` left false, no name and no terminal writes the entry with no author; at a terminal, `gen` asks once and an empty answer leaves the author unset. With `require_author: true`, no name and no terminal exits 2 and names `--author`, and at a terminal `gen` asks until the answer is non-blank. `--issue` takes a reference such as `"#93"` or `PROJ-101`. When omitted, it is detected from a branch named like `fix/93-...`.

Commit the new `.changelogs/*.yml` file in the same pull request as the change. Never edit `CHANGELOG.md` directly and never bump the `version` in `Cargo.toml` by hand. Only `logcraft bundle` does that at release time.

Confirm the entry is picked up:

```sh
cargo run -- status
```

Before you push, run the same gate CI and the pre-push hook run. It exits 0 when release-ready, 1 when an entry is invalid or a change to `src/**` or `Cargo.toml` has no entry (the output names the paths and the `gen` command), and 2 when it could not check, for example a base that is missing or a shallow clone. Add `--format json` to read the result without scraping text.

```sh
cargo run -- check --base origin/main
```

A change that needs no entry passes with a `Changelog: skip` trailer as the last paragraph of a commit message. Never add the trailer to a change a user would notice.

## Quality gates

```sh
make check
make typecheck
make test
```
