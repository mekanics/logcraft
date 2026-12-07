---
title: Require entries in CI and git hooks
description: 'Set entry_required.paths and run logcraft check --base origin/<base-branch> with full history on every pull request; it exits 1 when an entry is missing.'
type: how-to
sidebar:
  label: Require entries in CI and git hooks
  order: 4
next:
  link: ../skip-a-change/
  label: Skip the entry requirement for a change
---

Add `entry_required.paths` to `.changelogs/config.yml` and run `logcraft check --base origin/<base-branch>` on every pull request with full git history; it exits 1 when a matching change adds no entry.

`logcraft check` validates every pending entry with or without `--base`. With `--base`, it also compares the branch with its base and applies the entry requirement.

## Choose the paths that need an entry

List globs under `entry_required.paths` in `.changelogs/config.yml`. A change to a matching path must add an entry:

```yaml
entry_required:
  paths: ['src/**', 'Cargo.toml']
```

The globs follow these rules:

- Paths are relative to the directory you run logcraft from, normally the repository root. Absolute paths and `..` are rejected.
- `*` matches within one directory: `src/*` matches `src/main.rs` but not `src/cli/args.rs`.
- `**` crosses directories: `src/**` matches both.
- A plain file name matches only that path: `Cargo.toml` matches the root `Cargo.toml`, not `crates/core/Cargo.toml`.
- Paths under `.changelogs/` never match.
- With no `entry_required`, or an empty `paths` list, no change ever needs an entry.

Only an **added** file `.changelogs/<name>.yml` or `.changelogs/<name>.yaml` satisfies the requirement. Editing an entry that is already on the base branch does not.

## Run `check` in GitHub Actions

Copy this workflow to `.github/workflows/changelog.yml`. It installs a pinned logcraft release and runs `check` on every pull request:

```yaml
name: Changelog

on:
  pull_request:
    types: [opened, synchronize, reopened, labeled, unlabeled]

permissions:
  contents: read

jobs:
  changelog:
    name: Changelog
    runs-on: ubuntu-latest
    env:
      LOGCRAFT_VERSION: {version}
    steps:
      - uses: actions/checkout@v7
        with:
          fetch-depth: 0

      - name: Install logcraft
        run: |
          target=x86_64-unknown-linux-musl
          base="https://github.com/mekanics/logcraft/releases/download/v${LOGCRAFT_VERSION}"
          cd "$RUNNER_TEMP"
          curl -fsSLO "$base/logcraft-$target.tar.gz"
          curl -fsSLO "$base/logcraft-$target.tar.gz.sha256"
          sha256sum -c "logcraft-$target.tar.gz.sha256"
          tar -xzf "logcraft-$target.tar.gz"
          echo "$RUNNER_TEMP/logcraft-$target" >> "$GITHUB_PATH"

      - name: Check changelog entry
        env:
          BASE_REF: ${{ github.base_ref }}
          SKIP_CHANGELOG: ${{ contains(github.event.pull_request.labels.*.name, 'skip-changelog') }}
        run: |
          args=(--base "origin/${BASE_REF}")
          if [ "${SKIP_CHANGELOG}" = "true" ]; then
            args+=(--allow-missing)
          fi
          logcraft check "${args[@]}"
```

The version is pinned in `LOGCRAFT_VERSION`. Update it when you upgrade logcraft.

:::note[Planned (#58)]
A ready-made GitHub Action is planned in [#58](https://github.com/mekanics/logcraft/issues/58). Until it ships, use the job above.
:::

### Fetch full history

`logcraft check --base` needs the base branch and the merge base in the clone. `fetch-depth: 0` on `actions/checkout` fetches full history. Without it, the clone is shallow and `check` exits 2:

```text
Error: cannot check: cannot compare origin/main with HEAD: fatal: origin/main...HEAD: no merge base. This is a shallow clone: fetch the full history (in GitHub Actions, actions/checkout with `fetch-depth: 0`)
```

### Let a label skip the requirement

The `skip-changelog` label is a convention of this workflow, not a logcraft feature. The job maps the label to `--allow-missing`, which skips the entry requirement and still validates every entry. The `labeled` and `unlabeled` triggers re-run the job when a reviewer adds or removes the label.

## Run `check` before you push

A git hook catches a missing entry before CI does. With [lefthook](https://github.com/evilmartians/lefthook), add to `lefthook.yml`:

```yaml
pre-push:
  commands:
    changelog:
      run: logcraft check --base origin/main
```

Any hook manager works: the hook runs the same command as CI. A local `origin/main` that is behind the remote can make the hook require an entry for changes that are already on `main`. CI fetches fresh history and is the gate; run `git fetch` if the hook disagrees with CI.

## Read the result

`logcraft check` exits with one of three codes:

| Exit code | Meaning | What to do |
| --- | --- | --- |
| 0 | Release-ready: every entry is valid, and the entry requirement is met, skipped, or not needed | Nothing |
| 1 | A rule failed: an invalid entry, or a required entry is missing | Fix the change; the output names the files and the `logcraft gen` command |
| 2 | Could not check: invalid config or `entry_required.paths` pattern, no git, an unknown base, a shallow clone, or `--allow-missing` without `--base` | Fix the environment; stdout is empty |

A branch that changes `src/index.ts` without an entry fails:

```console
$ logcraft check --base main
These changes need a changelog entry and none was added:
  src/index.ts
Add one with: logcraft gen --title "<what changed for users>" --type <feat|fix|breaking|chore|docs>
Or add a `Changelog: skip` trailer to a commit in the range.
FAILED: 1 problem(s)
Error: check failed: 1 problem(s)
```

With `--format json`, the same failure reports `"status": "missing"` and the matching paths:

```json
{
  "ok": false,
  "entries": [],
  "entry_required": {
    "base": "main",
    "status": "missing",
    "matched_paths": [
      "src/index.ts"
    ],
    "skipped_by": null
  },
  "remedy": "logcraft gen --title \"<what changed for users>\" --type <feat|fix|breaking|chore|docs>"
}
```

After the entry is committed on the branch, the check passes:

```console
$ logcraft check --base main
Entry requirement satisfied.
OK: 1 entries checked
```

`check` never passes when it cannot compute the diff. With `--base`, it always runs git, even when the config has no `entry_required`, so a CI job without full history fails on its first run instead of passing by accident. See [Exit codes and errors](../../reference/exit-codes/) for every message.

## Other CI systems

The command is the same on every CI system:

```sh
logcraft check --base origin/<base-branch>
```

The base must be a ref that exists in the clone, and the clone needs the merge base: fetch full history, or at least the base branch and enough commits to reach the merge base. `logcraft check --base` needs git 2.22 or later.
