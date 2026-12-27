# Releasing logcraft

A release is a tag. Pushing `vX.Y.Z` runs the Release workflow: dist plans the release, builds 8 targets, hosts the archives, `release-verify.yml` runs every archive, and only then does `announce` create the GitHub Release. After `announce`, the crate is published to crates.io automatically. The decisions behind this are in [ADR-017](adr/ADR-017-release-pipeline-with-dist.md) and [ADR-019](adr/ADR-019-crates-io-trusted-publishing.md).

## Procedure

1. Start from an up-to-date `main`:

   ```sh
   git fetch origin && git switch -c release/vX.Y.Z origin/main
   ```

2. Run `cargo run -- version` first to see the version `bundle` will release. Then bundle the entries. This writes `CHANGELOG.md`, sets the version in `Cargo.toml`, and deletes the bundled entries:

   ```sh
   cargo run -- bundle
   ```

   `bundle` also updates `Cargo.lock`, because it is listed in `version_files` (#70). The release build uses `--locked`, so the lock must match.

3. Commit as `Release X.Y.Z`. The release commit needs no entry, so the last paragraph of the message is the single line `Changelog: skip`. Open a pull request, let CI pass, and merge.

4. Tag the merge commit on `main` and push the tag:

   ```sh
   git fetch origin && git tag vX.Y.Z origin/main && git push origin vX.Y.Z
   ```

5. Watch the Release workflow:

   ```sh
   gh run list --workflow release.yml --event push --limit 1
   gh run watch <id>
   ```

   If `gh run view --log` prints nothing, read the job log through the API:

   ```sh
   gh api repos/mekanics/logcraft/actions/jobs/<job-id>/logs
   ```

6. If the run fails before `announce`, no Release exists. See [Recovering from a failed run](#recovering-from-a-failed-run).

7. After `announce`, download one archive and check it. See [Downloading and checking an archive](#downloading-and-checking-an-archive). Treat a published release as immutable.
8. Check that `custom-publish-crate` passed. See [Publishing to crates.io](#publishing-to-cratesio).

The tag must be `v` plus the version in `Cargo.toml`. A tag that does not match fails `plan` with `× This workspace doesn't have anything for dist to Release!`, and nothing is built.

## What a release contains

- `logcraft-<target>.tar.gz` for each target (Windows: `.zip`). The file name has no version; the version is in the release URL.
- One `.sha256` per archive, and `sha256.sum` for the whole release.
- `source.tar.gz` (with a `.sha256`) and `dist-manifest.json`.

Each archive holds the `logcraft` binary (`logcraft.exe` on Windows), `README.md`, `LICENSE`, and `CHANGELOG.md`.

The release title is `X.Y.Z - YYYY-MM-DD`. The body starts with `## Release Notes`, followed by the `###` groups of the `## [X.Y.Z] - YYYY-MM-DD` section of `CHANGELOG.md`.

| Target                       | Built on                                                   | Verified by                                                                       |
| ---------------------------- | ---------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `x86_64-unknown-linux-gnu`   | ubuntu-22.04, in `quay.io/pypa/manylinux_2_28_x86_64`      | runs natively, in `rockylinux:8` (glibc 2.28), and in `ubuntu:20.04` (glibc 2.31) |
| `aarch64-unknown-linux-gnu`  | ubuntu-22.04-arm, in `quay.io/pypa/manylinux_2_28_aarch64` | runs in `rockylinux:8` and `ubuntu:20.04` under qemu                              |
| `x86_64-unknown-linux-musl`  | ubuntu-22.04                                               | runs natively                                                                     |
| `aarch64-unknown-linux-musl` | ubuntu-22.04-arm                                           | runs under qemu                                                                   |
| `aarch64-apple-darwin`       | macos-15                                                   | runs natively                                                                     |
| `x86_64-apple-darwin`        | macos-15-intel                                             | runs under Rosetta, when the runner has it (see below)                           |
| `x86_64-pc-windows-msvc`     | windows-2022                                               | runs natively                                                                     |
| `aarch64-pc-windows-msvc`    | windows-2022 (cross, plain cargo)                          | built, not executed: no arm64 Windows runner                                      |

The x86_64 macOS check runs under Rosetta when the macOS runner has it. If not, `release-verify` prints `built, not executed` and passes.

The two gnu builds link against glibc 2.28 or older, so they run on RHEL 8 and Rocky 8, and on Ubuntu 20.04 or newer. The musl builds are fully static.

Verify runs for prereleases too. It checks each `.sha256` file and `sha256.sum`, and runs `logcraft --version`, which must print exactly `logcraft X.Y.Z`. If any check fails, `announce` does not run.

## Recovering from a failed run

If the run fails before `announce`, no Release exists.

1. Delete the tag, remote and local:

   ```sh
   git push --delete origin vX.Y.Z
   git tag -d vX.Y.Z
   ```

2. Fix the cause on `main` through a pull request.
3. Tag again.

If a Release was created, do not delete a Release that anyone may have downloaded. Fix the problem in a new patch version instead. Deleting is acceptable only for a Release nobody has used yet, for example one published by mistake minutes ago. Then `gh release delete vX.Y.Z --cleanup-tag` deletes the Release and the remote tag; run `git tag -d vX.Y.Z` for the local one.

## Publishing to crates.io

Publishing is automatic. `release.yml` runs the job `custom-publish-crate` after `announce`, so a run that failed verify never publishes. The job calls `.github/workflows/publish-crate.yml`:

1. `read-plan` reads the version and the prerelease flag. A prerelease is never published; the job prints a notice and skips `publish` and `smoke`.
2. `publish` runs in the GitHub environment `release`. It skips with "already published, skipping" when crates.io already has the version. Otherwise it gets a 30-minute token by trusted publishing and runs `cargo publish --locked`.
3. `smoke` installs the published version with `cargo install` and `cargo binstall` on ubuntu, macos, and windows. Each must print `logcraft X.Y.Z`.

No registry secret is stored. The trusted publisher registered on crates.io for `logcraft` is:

| Field       | Value         |
| ----------- | ------------- |
| Owner       | `mekanics`    |
| Repository  | `logcraft`    |
| Workflow    | `release.yml` |
| Environment | `release`     |

crates.io matches the top-level workflow, not the reusable `publish-crate.yml` that runs the publish. Renaming `release.yml` or the environment breaks publishing until the registration is updated. After the first automated publish succeeds, the maintainer can turn on "require trusted publishing" for the crate.

### When publishing fails

If `custom-publish-crate` fails, for example on a trusted-publisher mismatch or a crates.io outage, the GitHub Release exists and the crate does not.

1. Fix the cause.
2. Re-run only the failed `custom-publish-crate` job in that workflow run. It is idempotent.

Do not re-run the whole workflow. It fails earlier, at `announce`, because the Release already exists.

As a last resort, from a clean checkout of the tag, run `cargo publish --locked` with a temporary scoped token, then revoke the token.

### Yank, never delete

crates.io versions can be yanked, never deleted. If a published version is bad, run `cargo yank --version X.Y.Z logcraft` and release a fixed patch version.

## Downloading and checking an archive

Use a fresh, empty directory:

```sh
mkdir logcraft-check && cd logcraft-check
gh release download vX.Y.Z --repo mekanics/logcraft --pattern 'logcraft-x86_64-unknown-linux-musl.tar.gz*'
sha256sum -c logcraft-x86_64-unknown-linux-musl.tar.gz.sha256
```

Replace the target to check another archive. To check a whole release, download all assets and run `sha256sum -c sha256.sum`.

## Upgrading dist

1. Change `cargo-dist-version` in `dist-workspace.toml`.
2. Run `dist generate`.
3. Commit `dist-workspace.toml` and the regenerated `.github/workflows/release.yml` together.

One way to run dist without installing it:

```sh
mise exec aqua:axodotdev/cargo-dist@<version> -- dist <cmd>
```

On every pull request, dist's `plan` job fails if `release.yml` does not match `dist-workspace.toml` (`pr-run-mode = "plan"`). Never edit `release.yml` by hand. Renovate ignores it (`renovate.json` `ignorePaths`), because its action bumps would cause that drift.

## Bumping an action pin

Every third-party action in `release.yml` is pinned to a full commit SHA through `[dist.github-action-commits]` in `dist-workspace.toml`. Renovate does not update these.

1. Find the commit SHA of the new tag.
2. Edit the SHA in `dist-workspace.toml`. The tag it came from is in the TOML comment on that line; update the comment too.
3. Run `dist generate`.
4. Commit `dist-workspace.toml` and `.github/workflows/release.yml` together.

## Cost

One release uses about 16 minutes of runner time, about 4½ minutes wall clock: roughly 8 minutes Linux, 2½ minutes macOS, and 5 minutes Windows. The repository is public, so these minutes are not billed. For every stable release, the `smoke` job also runs one `cargo install` (a compile) and one `cargo binstall` on each of ubuntu, macos and windows, which adds to the release's run time. Pull requests run only the `plan` job, about 15 seconds.

## Open release work

Each release carries the shell and PowerShell installers (`logcraft-installer.sh`, `logcraft-installer.ps1`). Homebrew and attestations are off. Still open:

- [ ] Enable attestations (`github-attestations`, #50). The repository is public, so they no longer need Enterprise Cloud.
- [ ] Check whether dist's npm installer suits agent sandboxes (#60). It downloads from GitHub at install time, which fails under `--ignore-scripts` or without github.com access. The per-platform `optionalDependencies` pattern may be needed instead.
- [ ] Unblock the `$schema` modeline URLs ([ADR-015](adr/ADR-015-json-schemas-are-the-documented-contract.md)).
- [ ] Ship the distribution channels in this order (#46): the npm package `logcraft-cli` (#60), the GitHub Action that runs `check` (#58), the PyPI package `logcraft-cli` (#61).

Parked until a project or a user needs it (#46):

- The Homebrew installer (#52): `"homebrew"` in `installers` in `dist-workspace.toml`, then `dist generate`. It needs a tap repository and a token for dist to push to it.
- The other OS package managers (#53–#56, #59, #62, #63), the Docker image (#57), and the completions and man page the package managers install (#49).
