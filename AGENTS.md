# Agent notes

## Changelog entries

Changelog entries are for user-visible changes only. The types live in `.changelogs/config.yml`: `feat`, `fix`, `breaking`, and `docs` or `chore` when a user of the published tool would notice the change.

Many pull requests need no entry. Skip one for dependency bumps (including Renovate), CI or tooling-only changes, refactors, internal docs, and tests-only changes.

Rule of thumb: if someone using the published `logcraft` binary would not notice the change, do not add an entry.

When an entry is needed, create it with this repo's binary and pass every flag that would otherwise prompt. Running `gen` with no flags opens interactive prompts and hangs an agent. `--bump` is one of those prompts: omit it and `gen` waits on a terminal.

```sh
cargo run -- gen --title "Fix the version parser" --type fix --bump patch --issue "#93"
```

`--title`, `--type`, and `--bump` are required for a non-interactive run. Match `--bump` to the type in `.changelogs/config.yml`: `major` for `breaking`, `minor` for `feat`, `patch` for `fix`, `chore`, and `docs`. When `--author` is omitted, `gen` reads `GIT_AUTHOR_NAME`, then `git config --global user.name`, and prompts if both are empty. A repo-local `user.name` is not read, so pass `--author` in a sandbox that only sets that. `--issue` takes a reference such as `"#93"` or `PROJ-101`. When omitted, it is detected from a branch named like `fix/93-...`.

Commit the new `.changelogs/*.yml` file in the same pull request as the change. Never edit `CHANGELOG.md` directly and never bump the `version` in `Cargo.toml` by hand. Only `logcraft bundle` does that at release time.

Confirm the entry is picked up:

```sh
cargo run -- status
```

## Quality gates

```sh
make check
make typecheck
make test
```
