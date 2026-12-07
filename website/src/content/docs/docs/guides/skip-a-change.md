---
title: Skip the entry requirement for a change
description: 'Add Changelog: skip as the last paragraph of a commit message; logcraft check --base then skips the entry requirement and still validates entries.'
type: how-to
sidebar:
  label: Skip the entry requirement
  order: 5
next:
  link: ../review-pull-requests/
  label: Review entries in pull requests
---

Add `Changelog: skip` as the last paragraph of a commit message in the pull request; `logcraft check --base` then reports the requirement as skipped, and still validates every entry.

## When to skip

Skip the entry requirement only for a change that the people who use the published project will not notice, but that touches a path in `entry_required.paths`: a refactor with no visible effect, a dependency bump, a comment fix in source code. Never skip a change a user would notice. The changelog is the only place those users learn about it.

## Add the trailer

Add `Changelog: skip` as the last paragraph of a commit message on the branch. With `git commit`, each `-m` is one paragraph:

```sh
git commit -m "Rename internal helper" -m "Changelog: skip"
```

`logcraft check --base` then reports the requirement as skipped and exits 0:

```console
$ logcraft check --base main
Entry requirement skipped (Changelog: skip trailer).
OK: 0 entries checked
```

With `--format json`, `status` is `skipped` and `skipped_by` is `trailer`:

```json
{
  "ok": true,
  "entries": [],
  "entry_required": {
    "base": "main",
    "status": "skipped",
    "matched_paths": [],
    "skipped_by": "trailer"
  },
  "remedy": null
}
```

A trailer on any commit between the base and `HEAD` skips the requirement for the whole branch.

### Rules git applies

logcraft reads the trailer through git, so git's trailer rules apply:

- The trailer must be in the last paragraph of the commit message. The same words anywhere else in the message are prose and do not count.
- The key `Changelog` is matched case-insensitively, and so is the value `skip`: `changelog: SKIP` counts.
- If the branch also adds an entry, the status is `satisfied`, not `skipped`. An added entry always wins.

## Skip from CI instead

`logcraft check --base <ref> --allow-missing` skips the entry requirement without a commit trailer. Map it to a pull request label, so a reviewer can skip the requirement from the browser or a phone. The GitHub Actions job in [Require entries in CI and git hooks](../enforce-in-ci/#let-a-label-skip-the-requirement) maps a `skip-changelog` label to `--allow-missing`.

```console
$ logcraft check --base main --allow-missing
Entry requirement skipped (--allow-missing).
OK: 0 entries checked
```

In JSON, `skipped_by` is `allow_missing`. `--allow-missing` needs `--base`; without it, `check` exits 2:

```console
$ logcraft check --allow-missing
error: the following required arguments were not provided:
  --base <REF>

Usage: logcraft check --base <REF> --allow-missing

For more information, try '--help'.
```

## Skip for bot pull requests

Dependency bots open pull requests a user would rarely notice. Have the bot add the trailer to every commit it makes. For Renovate, set `commitBody` in `renovate.json`:

```json
{ "commitBody": "Changelog: skip" }
```

## What skipping does not skip

Skipping the entry requirement does not skip entry validation. `logcraft check` still parses every pending entry in `.changelogs/` and fails an invalid one with exit 1, with the trailer or with `--allow-missing`.
