#!/usr/bin/env bash
# Tests for resolve-ref.sh, one case per event branch. Builds a throwaway
# "origin" repository and a full clone of it in a temp directory, then runs
# the script the way the Website workflow does and checks its exit code and
# its $GITHUB_OUTPUT.
#
# The bug these exist to catch: a change to the pending-entries filter that
# lets a dispatch from main deploy docs for behaviour no release contains.
#
# Usage: website/scripts/resolve-ref.test.sh   (or `pnpm test:scripts` in website/)
# Needs git and bash. Exit 0 when every case passes, 1 otherwise.
set -uo pipefail

script="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/resolve-ref.sh"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.com
export GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.com

failures=0
pass() { echo "ok   $1"; }
fail() { echo "FAIL $1: $2"; failures=$((failures + 1)); }

commit() { git -C "$origin" add -A && git -C "$origin" commit -qm "$1"; git -C "$origin" rev-parse HEAD; }

# ----------------------------------------------------------------- fixtures
origin="$work/origin"
git init -q -b main "$origin"
mkdir -p "$origin/.changelogs"
echo "version_files: []" > "$origin/.changelogs/config.yml"
echo "# x" > "$origin/README.md"
sha_old="$(commit "a release from before the website")"
git -C "$origin" tag v1.0.0

mkdir -p "$origin/website"
echo '{}' > "$origin/website/package.json"
sha_site="$(commit "add the website")"
git -C "$origin" tag v1.1.0

echo "x" >> "$origin/README.md"
sha_rc="$(commit "a prerelease")"
git -C "$origin" tag v1.2.0-rc.1

echo "y" >> "$origin/README.md"
sha_untagged="$(commit "an untagged commit")"
# main now: website/, .changelogs/config.yml only, no pending entry.

clone="$work/clone"
git clone -q "$origin" "$clone"

# run EVENT [VAR=value ...]: run the script in the clone; sets $code, $ref, $sha, $build.
run() {
  local out="$work/output"
  : > "$out"
  git -C "$clone" checkout -q --detach origin/main
  (cd "$clone" && env EVENT_NAME="$1" GITHUB_OUTPUT="$out" "${@:2}" bash "$script" > "$work/log" 2>&1)
  code=$?
  ref="$(sed -n 's/^ref=//p' "$out")"
  sha="$(sed -n 's/^sha=//p' "$out")"
  build="$(sed -n 's/^build=//p' "$out")"
}
expect() { # name, expected code, expected sha ('' = none), expected build ('' = none)
  local problems=()
  [ "$code" = "$2" ] || problems+=("exit $code, want $2")
  [ "$sha" = "$3" ] || problems+=("sha '${sha}', want '$3'")
  [ "$build" = "$4" ] || problems+=("build '${build}', want '$4'")
  if [ ${#problems[@]} -eq 0 ]; then pass "$1"; else fail "$1" "${problems[*]}; log: $(tr '\n' ' ' < "$work/log")"; fi
}

# ---------------------------------------------------------------- cases
run pull_request
expect "pull_request builds the checked-out PR head" 0 "$sha_untagged" true

run workflow_run HEAD_SHA="$sha_site"
expect "workflow_run with a vX.Y.Z tag builds that commit" 0 "$sha_site" true
[ "$ref" = "v1.1.0" ] || fail "workflow_run names the tag" "ref '$ref'"

run workflow_run HEAD_SHA="$sha_untagged"
expect "workflow_run on an untagged commit is refused" 1 "" ""

run workflow_run HEAD_SHA="$sha_rc"
expect "workflow_run on a prerelease tag is refused" 1 "" ""

run workflow_dispatch
expect "dispatch without a ref builds the latest vX.Y.Z tag, not a prerelease" 0 "$sha_site" true

run schedule
expect "schedule builds the latest vX.Y.Z tag" 0 "$sha_site" true

run workflow_dispatch INPUT_REF=main
expect "dispatch main with no pending entry builds main" 0 "$sha_untagged" true

run workflow_dispatch INPUT_REF=v1.0.0
expect "a tag without website/ is skipped, not failed" 0 "$sha_old" false

run workflow_dispatch INPUT_REF=feature
expect "dispatch of a branch other than main is refused" 1 "" ""

run push
expect "an unknown event cannot be decided" 2 "" ""

# Pending entries on main: one .yml, then one .yaml (ADR-016: both are entries).
echo "title: x" > "$origin/.changelogs/20261207-1-add-x.yml"
commit "a pending entry" > /dev/null
git -C "$clone" fetch -q origin
run workflow_dispatch INPUT_REF=main
expect "dispatch main with a pending .yml entry is refused" 1 "" ""

git -C "$origin" rm -q .changelogs/20261207-1-add-x.yml
echo "title: y" > "$origin/.changelogs/20261207-2-add-y.yaml"
commit "a pending .yaml entry" > /dev/null
git -C "$clone" fetch -q origin
run workflow_dispatch INPUT_REF=main
expect "dispatch main with a pending .yaml entry is refused" 1 "" ""

# A newest release without website/ (the case on main today: v0.3.0) is skipped.
git -C "$origin" rm -q -r website .changelogs/20261207-2-add-y.yaml
sha_nosite="$(commit "a release without the website")"
git -C "$origin" tag v2.0.0
git -C "$clone" fetch -q --tags origin
run schedule
expect "schedule skips when the latest tag has no website/" 0 "$sha_nosite" false

echo
if [ "$failures" -gt 0 ]; then
  echo "resolve-ref.test.sh: $failures failed"
  exit 1
fi
echo "resolve-ref.test.sh: all cases passed"
