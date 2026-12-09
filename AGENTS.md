# Agent notes

## Product context

Read these before changing behaviour. They are the source of truth for scope:

- [`docs/PRD.md`](docs/PRD.md): vision, goals, non-goals. Coding agents are a target user ([ADR-013](docs/adr/ADR-013-agents-are-first-class-users.md)).
- [`docs/personas.md`](docs/personas.md): who each change is for, including the coding agent persona.
- [`docs/SAD.md`](docs/SAD.md) and [`docs/adr/`](docs/adr/): architecture and the decisions behind it. A change that contradicts an ADR needs a new or amended ADR in the same pull request.
- [`docs/glossary.md`](docs/glossary.md): use these terms in code, docs, and CLI output.

Every new command or flag must run with stdin not a TTY and fail by naming any missing flag (ADR-013).

<!-- logcraft agents: start -->
## Changelog entries

This project records each user-visible change as one YAML entry file in `.changelogs/`, managed with logcraft. At release time `cargo run -- bundle` turns the pending entries into `CHANGELOG.md`.

### When a change needs an entry

A change to any of these paths needs a new entry: `src/**`, `Cargo.toml`. `cargo run -- check --base origin/main` enforces it and fails when one is missing.

A change that needs no entry passes with a `Changelog: skip` trailer as the last paragraph of a commit message. Never add the trailer to a change a user would notice.

### Create an entry

```sh
cargo run -- gen --title "<what changed for users>" --type <feat|fix|breaking|chore|docs>
```

Without a terminal, `gen` never prompts: it exits 2 and names every missing flag. `--issue` takes a reference such as `"#93"` or `PROJ-101`; when omitted, it is detected from a branch named like `fix/93-...`. The author defaults to `GIT_AUTHOR_NAME`, then `git config user.name`; with neither, the entry has no author.

| Type | Default bump | Heading |
| --- | --- | --- |
| `feat` | minor | Features |
| `fix` | patch | Bug Fixes |
| `breaking` | major | Breaking Changes |
| `chore` | patch | Chores |
| `docs` | patch | Documentation |

### Rules

- Never edit `CHANGELOG.md` directly. `cargo run -- bundle` writes it at release time.
- Never change the version in `Cargo.toml`, `Cargo.lock` by hand. `cargo run -- bundle` writes it at release time. For a release candidate, run `cargo run -- bundle --pre rc`; a plain `cargo run -- bundle` then releases the final version with every entry since the last stable release.
- Commit the new `.changelogs/*.yml` file in the same pull request as the change.

### Confirm

```sh
cargo run -- status --format json
cargo run -- check --base origin/main
```

`check` exits 0 when release-ready, 1 when an entry is invalid or a required entry is missing (the output names the files and the `gen` command), and 2 when it could not check, for example a missing base or a shallow clone.
<!-- logcraft agents: end -->

### Which changes need an entry here

Changelog entries are for user-visible changes only. The types live in `.changelogs/config.yml`: `feat`, `fix`, `breaking`, and `docs` or `chore` when a user of the published tool would notice the change.

Many pull requests need no entry. Skip one for dependency bumps (including Renovate), CI or tooling-only changes, refactors, internal docs, and tests-only changes.

Rule of thumb: if someone using the published `logcraft` binary would not notice the change, do not add an entry.

## Quality gates

```sh
make check
make typecheck
make test
```
