#!/usr/bin/env bash
# Picks the commit the website is built from, and checks it out (tech-stack,
# "CI workflow"; ADR-020 D5). The docs describe the latest release, so
# production builds come from a vX.Y.Z tag.
#
#   pull_request       the PR head, as actions/checkout left it
#   workflow_run       HEAD_SHA (the Release run's commit); it must carry a vX.Y.Z tag
#   workflow_dispatch  INPUT_REF if set (a vX.Y.Z tag, or main), else the latest vX.Y.Z tag.
#                      main is refused while .changelogs/ holds a pending entry:
#                      the docs would describe unreleased behaviour.
#   schedule           the latest vX.Y.Z tag
#
# A resolved commit without website/ (a release cut before the site existed,
# such as v0.2.0 and v0.3.0) is skipped, not failed: the script writes
# `build=false`, prints a notice, and exits 0, so the weekly run stays green
# until the first release that contains the site.
#
# Inputs (environment): EVENT_NAME, HEAD_SHA, INPUT_REF. Needs full history
# (fetch-depth: 0). Writes `ref`, `sha`, and `build` (true|false) to
# $GITHUB_OUTPUT when set.
# Exit 0 on success or skip, 1 when the event names a commit that must not be
# built, 2 when it could not decide (no tags, unknown event).
#
# Tests: website/scripts/resolve-ref.test.sh (`pnpm test:scripts`).
set -euo pipefail

release_tag='^v[0-9]+\.[0-9]+\.[0-9]+$'

latest_tag() {
  git tag --list 'v*' --sort=-version:refname | grep -E "$release_tag" | head -n 1 || true
}

pending_entries() {
  # Entry files at a ref: any .yml/.yaml directly in .changelogs/ except config.yml.
  git ls-tree --name-only "$1" -- .changelogs/ 2>/dev/null |
    grep -E '\.(yml|yaml)$' | grep -vE '^\.changelogs/config\.ya?ml$' || true
}

fail() { echo "resolve-ref: $1" >&2; exit "${2:-1}"; }

event="${EVENT_NAME:-${GITHUB_EVENT_NAME:-}}"
case "$event" in
  pull_request)
    ref="HEAD"
    ;;
  workflow_run)
    [ -n "${HEAD_SHA:-}" ] || fail "workflow_run without HEAD_SHA" 2
    tag="$(git tag --points-at "$HEAD_SHA" | grep -E "$release_tag" | head -n 1 || true)"
    [ -n "$tag" ] || fail "$HEAD_SHA carries no vX.Y.Z tag; only a release is deployed"
    ref="$tag"
    ;;
  workflow_dispatch)
    ref="${INPUT_REF:-}"
    if [ -z "$ref" ]; then
      ref="$(latest_tag)"
      [ -n "$ref" ] || fail "no vX.Y.Z tag in the repository" 2
    elif [ "$ref" = "main" ]; then
      git fetch --quiet origin main
      ref="origin/main"
      pending="$(pending_entries "$ref")"
      if [ -n "$pending" ]; then
        fail "main has pending entries, so it describes unreleased behaviour. Dispatch a vX.Y.Z tag, or wait for the release. Pending:
$pending"
      fi
    elif ! [[ "$ref" =~ $release_tag ]]; then
      fail "ref must be a vX.Y.Z tag or main, got: $ref"
    fi
    ;;
  schedule)
    ref="$(latest_tag)"
    [ -n "$ref" ] || fail "no vX.Y.Z tag in the repository" 2
    ;;
  *)
    fail "unknown event: ${event:-<unset>}" 2
    ;;
esac

sha="$(git rev-parse --verify --quiet "${ref}^{commit}")" || fail "unknown ref: $ref"

output() {
  if [ -n "${GITHUB_OUTPUT:-}" ]; then
    { echo "ref=$ref"; echo "sha=$sha"; echo "build=$1"; } >> "$GITHUB_OUTPUT"
  fi
}

if ! git cat-file -e "${sha}:website/package.json" 2>/dev/null; then
  echo "::notice title=Website not built::$ref ($sha) has no website/; nothing to build or deploy."
  output false
  exit 0
fi

if [ "$ref" != "HEAD" ]; then
  git checkout --quiet --detach "$sha"
fi
echo "resolve-ref: building $ref ($sha)"
output true
