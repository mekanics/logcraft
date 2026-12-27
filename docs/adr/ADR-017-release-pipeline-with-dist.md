# ADR-017: Releases are built, verified, and published by dist

**Date**: 2026-12-07
**Status**: Accepted
**Deciders**: Project maintainer
**Amended by**: [ADR-018](./ADR-018-cargo-lock-and-workspace-versions.md) — `Cargo.lock` is a version file, so `bundle` updates it
**Amended by**: [ADR-019](./ADR-019-crates-io-trusted-publishing.md) — the crate is published to crates.io after `announce`, and the `cargo binstall` metadata item is done

## Context

logcraft had no way to ship a binary. Users had to build from source, and the crate carried no license, no MSRV, and a `.cargo/config.toml` that pointed the aarch64 Linux linker at a path that existed only in an old developer container. Every arm64 Linux build failed. Issue #47 asks for a release pipeline and #48 for crate hygiene. The distribution channels (#51–#61) all need release archives to point at.

Two constraints shape the pipeline:

- `mekanics/logcraft` is private. Release assets download only for collaborators, and some features of the tooling need a public repository or GitHub Enterprise Cloud.
- A release is hard to take back. Users and package managers fetch an archive by URL, so a bad archive must never be published. The pipeline has to run every binary it can before the GitHub Release exists.

## Options Considered

### Option 1: A hand-written workflow

`cargo-zigbuild` for the builds and `taiki-e/upload-rust-binary-action` for the upload, plus a custom verify step. This keeps the artifact names proposed in #47 (`logcraft-v{version}-{target}.tar.gz`).

- Pros: full control over names, steps, and permissions.
- Cons: the matrix, checksums, archive layout, release notes, and the gate between build and publish are all code this project would own and keep current.

### Option 2: dist (formerly cargo-dist), with a custom publish job

dist generates `.github/workflows/release.yml` from `dist-workspace.toml`. A custom publish job, `release-verify.yml`, runs before dist's `announce` job creates the Release.

- Pros: the matrix, archives, checksums, and release notes come from one config. `github-release = "announce"` plus a publish job keeps the verify-before-publish gate.
- Cons: artifact names are dist's, not the ones #47 proposed. `release.yml` is generated and cannot be edited by hand. Some dist features are unusable while the repository is private.

### Option 3: Go public before the first release

- Pros: installers and attestations work from day one.
- Cons: it brings forward a decision about the repository that is not part of this work.

## Decision

**Chosen**: Option 2, with the decisions below. The owner confirmed them on 2026-12-07.

### D1: Release privately for now

`mekanics/logcraft` stays private. Release assets download only for collaborators. The `$schema` modeline URLs ([ADR-015](./ADR-015-json-schemas-are-the-documented-contract.md)) and every distribution channel (#51–#61) stay blocked until the repository is public. Option 3 is rejected.

### D2: Use dist now

Option 1 is rejected. This amends #47's artifact contract:

- Archives are named `logcraft-{target}.tar.gz` (Windows: `.zip`), with no version in the file name. The version is in the release URL.
- Checksums are one `.sha256` per archive, plus `sha256.sum` for the whole release.

The verify-before-publish gate is kept through dist's publish job and `github-release = "announce"`.

Two dist features are off while the repository is private:

- Installers (`installers = []`): the shell, PowerShell, Homebrew, and npm installers download from public URLs. The MSI installer bundles the binary and downloads nothing, but it stays off with the others until go-public.
- Attestations (`github-attestations = false`): artifact attestations need GitHub Enterprise Cloud on private repositories (#50).

Revisit at go-public:

- Enable installers (shell, PowerShell, Homebrew), attestations (#50), and `cargo binstall` metadata (#51).
- Check whether dist's npm installer suits agent sandboxes (#60). It downloads from GitHub at install time, which fails under `--ignore-scripts` or without github.com access. The per-platform `optionalDependencies` pattern may be needed instead. Resolved by [ADR-022](./ADR-022-npm-distribution-with-platform-packages.md): it does not; logcraft ships platform packages.

### D3: Build all 8 targets

| Target                       | Built on                                                      | Verified by                                                                          |
| ---------------------------- | ------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| `x86_64-unknown-linux-gnu`   | ubuntu-22.04, in `quay.io/pypa/manylinux_2_28_x86_64`         | runs natively, in `rockylinux:8` (glibc 2.28), and in `ubuntu:20.04` (glibc 2.31)    |
| `aarch64-unknown-linux-gnu`  | ubuntu-22.04-arm, in `quay.io/pypa/manylinux_2_28_aarch64`    | runs in `rockylinux:8` and `ubuntu:20.04` under qemu                                 |
| `x86_64-unknown-linux-musl`  | ubuntu-22.04                                                  | runs natively                                                                        |
| `aarch64-unknown-linux-musl` | ubuntu-22.04-arm                                              | runs under qemu                                                                      |
| `aarch64-apple-darwin`       | macos-15                                                      | runs natively                                                                        |
| `x86_64-apple-darwin`        | macos-15-intel                                                | runs under Rosetta, when the runner has it (see below)                              |
| `x86_64-pc-windows-msvc`     | windows-2022                                                  | runs natively                                                                        |
| `aarch64-pc-windows-msvc`    | windows-2022 (cross, plain cargo)                             | **built, not executed**: no arm64 Windows runner                                     |

### D4: MSRV policy is latest stable minus 2

`rust-version` in `Cargo.toml` is the latest stable release minus two (`# MSRV policy: latest stable - 2`). "Lowest that builds" and "stable only" are rejected.

`rust-version` is raised deliberately, with a `chore` changelog entry, when it falls more than two releases behind stable. If a dependency or code change needs a Rust newer than stable minus 2, hold that change until the window moves; the `MSRV` CI job blocks it. The `MSRV` CI job enforces the declared value, so a Renovate bump that needs newer Rust fails CI instead of merging.

### Release trigger and gate

The x86_64 macOS check runs under Rosetta when the macOS runner has it. If not, `release-verify` prints `built, not executed` and passes.

Pushing a tag `vX.Y.Z` runs `plan`, builds the 8 targets, runs `host`, then the publish job `release-verify.yml`, then `announce`. `announce` creates the GitHub Release and runs only if verify passed. Verify applies to prereleases too (`publish-prereleases = true`) and runs with only `contents: read`. It downloads every archive, checks each `.sha256` file and `sha256.sum`, and runs `logcraft --version`, which must print exactly `logcraft X.Y.Z`.

A release archive holds the `logcraft` binary (`logcraft.exe` on Windows), `README.md`, `LICENSE`, and `CHANGELOG.md`. The Release also carries `source.tar.gz` (with a `.sha256`) and `dist-manifest.json`. The release notes are the `## [X.Y.Z] - YYYY-MM-DD` section of `CHANGELOG.md`, which `logcraft bundle` writes.

### glibc floor

The two gnu builds link against glibc 2.28 or older, so they run on RHEL 8 and Rocky 8, and on Ubuntu 20.04 or newer. They build natively inside a manylinux_2_28 container. The aarch64 gnu build uses an arm runner, because dist would otherwise cross-compile with `cargo-zigbuild`, which links against zig's default glibc and not the container's. The musl builds are fully static.

### `panic` stays `unwind`

`[profile.dist]` inherits `release` and sets `lto = "thin"`, `codegen-units = 1`, and `strip = true`. It does not set `panic = "abort"`, because `dialoguer` restores the terminal in `Drop`. An abort would leave the terminal in raw mode.

### `source.tar.gz` is accepted

dist adds `source.tar.gz` to every Release. It is accepted as is.

### Action pins are bumped by hand

Every third-party action in `release.yml` is pinned to a full commit SHA through `[dist.github-action-commits]`, so a moved or compromised tag cannot run new code with `contents: write`. Renovate does not update them, and ignores `release.yml` (`renovate.json` `ignorePaths`), because its action bumps would make the file drift from the config. Bump a pin by editing the SHA in `dist-workspace.toml`, then running `dist generate`. [docs/releasing.md](../releasing.md) has the steps.

## Consequences

### Positive

- A broken archive cannot reach a Release. A failing verify stops `announce`.
- Every PR runs dist's `plan` job (`pr-run-mode = "plan"`, about 15 seconds). It fails when `release.yml` drifts from `dist-workspace.toml`.
- The `MSRV` and `Package` CI jobs keep the declared Rust version and the published crate contents honest on every PR.
- The glibc floor is tested, not assumed.

### Negative / Trade-offs

- `release.yml` is generated. A change to it goes through `dist-workspace.toml` and `dist generate`.
- Artifact names differ from #47's proposal. Anything that expected `logcraft-v{version}-{target}.tar.gz` must use dist's names.
- `aarch64-pc-windows-msvc` is built but never run. No arm64 Windows runner exists.
- A release costs about 16 minutes of runner time (about 4½ minutes wall clock): roughly 8 minutes Linux, 2½ macOS, and 5 Windows. On a private Free repository macOS minutes bill at 10× and Windows at 2×, so a release costs about 40–45 billed minutes of the 2,000 a month. PRs run only the `plan` job.
- Action pins do not follow Renovate. Someone must bump them.
- **Accepted risk:** a release tag must be `v{Cargo.toml version}`. A tag that does not match fails `plan` with `× This workspace doesn't have anything for dist to Release!` and builds nothing. A stale `Cargo.lock` used to fail the `--locked` release build; [ADR-018](./ADR-018-cargo-lock-and-workspace-versions.md) closes that risk, because `bundle` now updates `Cargo.lock`. The procedure in [docs/releasing.md](../releasing.md) covers the tag.
- Installers and attestations are off until the repository is public (D2).

## Implementation Notes

- Config lives in `dist-workspace.toml`, pinned to dist 0.34.0. `.github/workflows/release.yml` is generated by `dist generate`; never edit it by hand. The custom publish job is `.github/workflows/release-verify.yml`, with `github-custom-job-permissions` limiting it to `contents: read`.
- Crate hygiene from #48: `LICENSE` (MIT), the `[package]` metadata and `include` list in `Cargo.toml`, `tests/version.rs` (pins `logcraft --version` to `logcraft <version>`, which the verify job relies on), and the removal of `.cargo/config.toml`. `homepage` is not set because it would duplicate `repository`.
- CI jobs in `.github/workflows/ci.yml`: `MSRV` reads `rust-version` from `Cargo.toml`, installs that toolchain, and runs `cargo check --locked --bins`. `Package` runs `cargo publish --dry-run --locked` and fails when `cargo package --list` shows anything under `.changelogs/`, `docs/`, `tests/`, `.github/`, `schemas/`, or `target/`.
- A rehearsal on 2026-12-07 with the prerelease `v0.2.0-rc.1` (since deleted) proved the full flow, the tag-mismatch failure, and that a failing verify blocks the Release. It found and fixed three problems before merge:
  - the stale `.cargo/config.toml`;
  - dist's default `messense/cargo-xwin` container for aarch64 Windows ships rustc 1.89, older than `rust-version`, so that target builds on windows-2022 instead;
  - the x86_64 glibc checks reused cached arm64 images until every `docker run` got an explicit `--platform`.
- Out of scope: installers, attestations, crates.io publishing (#51), and the other channels (#52–#61).
