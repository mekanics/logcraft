# ADR-022: logcraft is distributed on npm as `logcraft-cli` with per-platform `optionalDependencies`

**Date**: 2026-12-27
**Status**: Accepted
**Deciders**: Project maintainer
**Amends**: [ADR-017](./ADR-017-release-pipeline-with-dist.md)

## Context

[ADR-017](./ADR-017-release-pipeline-with-dist.md) left open whether dist's built-in npm installer (`installers = ["npm"]`) suits agent sandboxes (#60). JavaScript and TypeScript repositories need a way to install logcraft as a devDependency or run it one-shot without a Rust toolchain.

Three constraints shape the design:

- **Dependency install scripts are blocked by default.** npm 12, pnpm 10+, Yarn 4.14+, and Bun all block dependency install scripts by default. A package that downloads its binary in `postinstall` fails in default environments and in sandboxes without access to `github.com`.
- **The unscoped name `logcraft` is taken on npm** by an unrelated package.
- **A publish to npm cannot be undone.** This project never unpublishes, and a version number, once used, can never be used again. Publishing must therefore come after every check that can still stop a release (the same rule as [ADR-019](./ADR-019-crates-io-trusted-publishing.md)).

## Options Considered

1. **dist's built-in npm installer (`installers = ["npm"]`).** Rejected. In dist 0.34.0 it downloads the binary in a `postinstall` script or on first run, which needs network access and a writable `node_modules` at run time, checks no checksum, exits 0 when the binary is killed by a signal, and cannot publish with npm trusted publishing.
2. **A main package `logcraft-cli` plus six scoped platform packages under `@logcraft-cli` as `optionalDependencies`, with no install scripts and a small Node launcher.** Chosen.
3. **Unscoped platform packages (`logcraft-cli-win32-x64`, etc.).** Rejected. Unscoped platform package names have been rejected by npm's spam filter for other projects, leaving releases half published.
4. **Eight platform packages, shipping both musl and glibc Linux builds.** Rejected. Shipping both requires run-time libc detection in the launcher. logcraft is a short-lived CLI and the static musl build runs on every Linux distribution, including Alpine.
5. **Skipping prereleases on npm, as crates.io does.** Rejected. A release candidate could then not be tried in a JavaScript or TypeScript project.
6. **Committing `package.json` files under `npm/`.** Rejected. That would give the version a second home next to `Cargo.toml` and add files for Renovate and logcraft's own `version_files` to trip over.

## Decision

**Chosen**: Option 2, with the seven decisions below (confirmed with the maintainer on 2026-12-27).

### D1: Platform packages as `optionalDependencies`, no install scripts

`logcraft-cli` lists the six platform packages as `optionalDependencies` pinned to the exact release version. No package has an install script. Each platform package declares `os`, `cpu`, and `preferUnplugged: true`, so the package manager installs only the package for the current machine.

The two Linux packages also declare `libc: ["glibc", "musl"]`, because the static musl build runs on both. The field is required: when it is missing, pnpm 11.6 and later takes the libc from the package name, reads `musl`, and skips the package on glibc systems such as Debian and Ubuntu.

A small JavaScript launcher (`npm/launcher/logcraft.js`, requiring Node 18 or newer) is installed as `logcraft` and `logcraft-cli`. It resolves the platform package's binary (or `LOGCRAFT_BINARY`, which must be a path to a real binary) and spawns it with arguments, stdin, stdout, stderr, and exit code passed through unchanged. If the binary is killed by a signal, the launcher exits 128 plus the signal number (or 128 when Node cannot name the signal, such as some Linux real-time signals).

### D2: Main package `logcraft-cli`; platform packages under `@logcraft-cli`

The main package is `logcraft-cli`. The six platform packages live under the `@logcraft-cli` scope:

- `@logcraft-cli/darwin-arm64`
- `@logcraft-cli/darwin-x64`
- `@logcraft-cli/linux-arm64-musl`
- `@logcraft-cli/linux-x64-musl`
- `@logcraft-cli/win32-arm64`
- `@logcraft-cli/win32-x64`

The first version published on npm is `0.4.0`.

### D3: Static (musl) Linux builds only

Only the static musl Linux builds are shipped on npm (six platform packages total). The Linux package names keep the `-musl` suffix so adding `-gnu` packages later is additive.

### D4: Exit 127 when the launcher cannot find or start the binary

When the launcher cannot find a prebuilt binary for the platform, cannot find the optional platform package, or cannot start the binary, it prints one line on stderr starting with `logcraft-cli:` (with control characters and line breaks in paths escaped) and exits **127**. Exit 2 was rejected because it would stay inside logcraft's 0/1/2 contract but could not be told apart from a usage error. `logcraft` itself still exits only 0, 1, or 2.

### D5: Prereleases publish under `next`

Stable versions publish under the dist-tag `latest`. Prereleases publish under `next`, and `latest` never moves on a prerelease. `npm/publish.mjs` refuses to publish a prerelease under `--tag latest`.

### D6: Verify before `announce`, publish after `announce`

`dist-workspace.toml` adds `"./npm-verify"` to `publish-jobs` (next to `"./release-verify"`) and `"./publish-npm"` to `post-announce-jobs` (next to `"./publish-crate"`).

- `.github/workflows/npm-verify.yml` (`custom-npm-verify`) runs before `announce`. Job `pack` builds the seven tarballs from the six release archives shipped to npm using `node npm/pack.mjs` (checking each of those six archives against its `.sha256`, skipping the two glibc Linux archives, and checking that every platform package in `npm/targets.json` is covered) and uploads the `npm-tarballs` artifact. Job `verify` installs and runs five of the six platform packages from a local Verdaccio registry with npm and pnpm on `ubuntu-latest`, `ubuntu-22.04-arm`, `macos-latest`, `macos-15-intel`, and `windows-latest`. `@logcraft-cli/win32-arm64` is built, not executed (no arm64 Windows runner). If it fails, `announce` does not run, no GitHub Release is created, and nothing is published anywhere.
- `.github/workflows/publish-npm.yml` (`custom-publish-npm`) runs after `announce`. Job `publish` runs in the GitHub environment `release` with npm trusted publishing (OIDC; no stored token) and runs `node npm/publish.mjs`, which looks up all seven packages first, publishes the six platform packages before `logcraft-cli`, and skips any version already on the registry. Job `smoke` waits up to 10 minutes until the public registry lists all seven packages, installs and runs three platform packages with npm and pnpm on `ubuntu-latest`, `macos-latest`, and `windows-latest` (the other three are checked for being listed, not executed), and checks on Linux that provenance is attached to `logcraft-cli`.

### D7: Zero npm dependencies; manifests generated at pack time

`npm/` has zero npm dependencies and no committed `package.json`. `npm/pack.mjs` generates every package manifest at pack time from the release version and `npm/targets.json`.

### The trusted publisher

Registered on npmjs.com for each of the seven packages:

| Field       | Value         |
| ----------- | ------------- |
| Owner       | `mekanics`    |
| Repository  | `logcraft`    |
| Workflow    | `release.yml` |
| Environment | `release`     |

npm matches the top-level workflow (`release.yml`), not the reusable `publish-npm.yml`. Direct publishing must be allowed on each configuration, and a configuration not used by a successful publish within 2 days expires.

## Consequences

### Positive

- JS/TS projects can install `logcraft-cli` as a devDependency or run `npx logcraft-cli` without a Rust toolchain and with dependency install scripts blocked.
- No publishing secret is stored; npm attaches provenance to every OIDC-authenticated publish.
- Publishing is idempotent: `npm/publish.mjs` skips packages already on the registry so a failed job can be re-run safely, and publishes `logcraft-cli` last so a user installing `logcraft-cli` keeps getting the previous version until the main package is published. Registry visibility is still not atomic (for a short time after publishing, a registry mirror may list `logcraft-cli` before a platform package and skip that optional dependency), which is why `smoke` waits until all seven packages are listed.
- Five of the six platform packages are installed and run from a local registry before `announce` (`@logcraft-cli/win32-arm64` is built, not executed), and after publish all seven packages are verified as listed on the public registry with three installed and run in smoke tests.

### Negative / Trade-offs

- **Node launcher start-up cost.** The PRD states that logcraft is a single static binary with no runtime. That stays true of the binary itself, but the npm channel adds a Node 18+ launcher because a package's `bin` must be a file in that package and the binary lives in a platform package. Each call pays Node's start-up time; users who mind install with `cargo binstall` or the release archive.
- **Name confusion with the unrelated `logcraft` package on npm.** Users must install `logcraft-cli` and run `pnpm exec logcraft` (or `npx logcraft-cli` for one-shot runs), never bare `npx logcraft` outside a project that has `logcraft-cli` installed.
- **First publish requires a human with 2FA.** npm trusted publishing cannot create a new package, so version `0.4.0` of all seven packages must be published by hand before registering trusted publishers.
- **`@logcraft-cli/win32-arm64` is built, not executed.** No arm64 Windows runner is available.
- **Version pins in npm test and release workflows are bumped by hand.** Renovate does not update the Verdaccio version in `npm/test/registry.mjs`, the fallback Yarn version in `npm/test/e2e.mjs`, or the pnpm, Yarn, and Bun versions in `.github/workflows/ci.yml`, `npm-verify.yml`, and `publish-npm.yml`.

## Implementation Notes

- Source files live under `npm/`: `npm/targets.json`, `npm/launcher/logcraft.js`, `npm/pack.mjs`, `npm/publish.mjs`, `npm/README.md`, and `npm/test/`.
- The `npm` job in `.github/workflows/ci.yml` runs unit tests and end-to-end tests (`npm/test/e2e.mjs` and `npm/test/publish-e2e.mjs`) against a local Verdaccio registry (`npm/test/registry.mjs`, offline) on `ubuntu-latest` (npm, pnpm, Yarn, Bun), `macos-latest` (npm, pnpm), and `windows-latest` (publish and launcher unit tests, plus npm and pnpm e2e).
- `dist-workspace.toml` grants `npm-verify` `contents = "read"` and `publish-npm` `contents = "read"` and `id-token = "write"` via `github-custom-job-permissions`.
- Recovery procedures, the first-publish bootstrap steps, and the kill switch live in [docs/releasing.md](../releasing.md).
