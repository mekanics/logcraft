# ADR-019: The crate is published to crates.io by trusted publishing, after `announce`

**Date**: 2026-12-07
**Status**: Accepted
**Deciders**: Project maintainer
**Amends**: [ADR-017](./ADR-017-release-pipeline-with-dist.md)

## Context

[ADR-017](./ADR-017-release-pipeline-with-dist.md) left crates.io publishing and `cargo binstall` metadata for go-public (#51). The repository is now public, and `cargo install logcraft` should work without a Git URL.

The repository went public on 2026-12-07. ADR-017's private-repo constraints no longer apply to installers, attestations, or the distribution channels.

Two facts shape the design:

- A crates.io publish cannot be undone. A version can be yanked, never deleted or replaced. So the publish must come after every check that can still stop a release.
- Issue #50 asks for no stored publishing secret. crates.io offers trusted publishing: the workflow trades its OIDC token for a short-lived crates.io token. It can only be set up for a crate that already exists, and the crates.io account needs a verified email before a first publish works.

Two decisions follow. C1: how the first version gets onto crates.io. C2: how later versions do.

## Options Considered

### C1: the first crates.io version

1. **Publish 0.2.0 by hand from the tag, with a one-time token, then revoke the token.** Chosen.
2. **Wait for 0.3.0 and publish that by hand.** Rejected. It delays the channel by a release and still needs a hand publish.

### C2: later versions

1. **Trusted publishing, run after `announce`, in the environment `release`.** Chosen.
2. **A long-lived `CARGO_REGISTRY_TOKEN` secret.** Rejected. #50 asks for no stored publishing secret.
3. **Publish inside `publish-jobs`.** Rejected. Those jobs run alongside `release-verify`, and a publish cannot be undone.

## Decision

### C1: 0.2.0 was published by hand

0.2.0 was published once, from the `v0.2.0` tag, with a temporary API token that was then revoked. `cargo install logcraft --version 0.2.0 --locked` installs it.

### C2: later versions publish automatically

`dist-workspace.toml` sets `post-announce-jobs = ["./publish-crate"]`. The generated `release.yml` runs `custom-publish-crate` with `needs: [plan, announce]` and the permissions `contents: read` and `id-token: write`. It runs only after `announce`, which means only after `release-verify` passed and the GitHub Release exists. A failed verify never publishes.

`.github/workflows/publish-crate.yml` is hand-written and reusable. It has three jobs:

1. `read-plan` reads the version and the prerelease flag from dist's plan.
2. `publish` runs in the environment `release` and checks out the tagged commit. It asks `crates.io/api/v1/crates/logcraft/<version>` first: 200 means "already published, skipping", 404 means publish, anything else fails. It then gets a 30-minute token from `rust-lang/crates-io-auth-action` and runs `cargo publish --locked`.
3. `smoke` runs on ubuntu, macos and windows. It polls the sparse index for the version for up to 10 minutes, then runs `cargo install logcraft --version =X.Y.Z --locked` and `cargo binstall logcraft@X.Y.Z`. Each must print `logcraft X.Y.Z`.

Also decided:

- **A prerelease is never published to crates.io.** `read-plan` prints a notice, and `publish` and `smoke` are skipped.
- **binstall is limited to our release archives.** The smoke job runs `cargo binstall` with `--disable-strategies quick-install,compile`, so a third-party build or a compile from source cannot hide a broken archive mapping.
- **The smoke matrix runs on 3 OSes**, because the archive layout differs on Windows.

### The trusted publisher

Registered on crates.io for `logcraft`:

| Field       | Value         |
| ----------- | ------------- |
| Owner       | `mekanics`    |
| Repository  | `logcraft`    |
| Workflow    | `release.yml` |
| Environment | `release`     |

crates.io matches the top-level workflow (`workflow_ref`), even though the publish runs in the reusable `publish-crate.yml`. The registered filename is therefore `release.yml`, not `publish-crate.yml`.

### binstall metadata

`Cargo.toml` `[package.metadata.binstall]` maps to dist's archives. Unix archives are `logcraft-<target>.tar.gz` with a leading `logcraft-<target>/` directory. Windows archives are `logcraft-<target>.zip` with `logcraft.exe` at the archive root, through a per-target override. It was checked against the real v0.2.0 assets for Linux gnu and musl, Apple Silicon, and both Windows targets.

### What stays open

ADR-017's go-public list named binstall metadata (#51). That item is done. Installers (shell, PowerShell, Homebrew) and attestations (#50) are still open.

## Consequences

### Positive

- `cargo install logcraft --locked` and `cargo binstall logcraft` work from 0.2.0. From the next stable release, publishing is automatic and `[package.metadata.binstall]` pins the archive mapping.
- No publishing secret is stored. The token lives 30 minutes.
- A re-run is idempotent: a version that exists is skipped.
- Every release is installed from crates.io on three OSes before the run is green.

### Negative / Trade-offs

- **A publish can fail after the Release exists.** A trusted-publisher mismatch or a crates.io outage leaves a Release with no crate. [docs/releasing.md](../releasing.md) has the recovery path: re-run only the failed `custom-publish-crate` job. Re-running the whole workflow fails earlier, at `announce`, because the Release exists.
- The trusted publisher is tied to the filename `release.yml` and the environment `release`. Renaming either breaks publishing until crates.io is updated.
- Trusted publishing cannot create a crate, so 0.2.0 needed a one-time token.
- Yanking is the only undo.

## Implementation Notes

- After the first automated publish succeeds, the maintainer can turn on "require trusted publishing" for the crate on crates.io.
- `release.yml` is generated; never edit it by hand. `publish-crate.yml` is not generated and is edited directly.
- `dist-workspace.toml` gives `publish-crate` the permissions `contents = "read"` and `id-token = "write"` through `github-custom-job-permissions`.
- Out of scope: installers, attestations (#50), and the other channels (#52–#61).
