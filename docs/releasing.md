# Releasing logcraft

A release is a tag. Pushing `vX.Y.Z` runs the Release workflow: dist plans the release, builds 8 targets, hosts the archives, `release-verify.yml` runs every archive, and only then does `announce` create the GitHub Release. The decisions behind this are in [ADR-017](adr/ADR-017-release-pipeline-with-dist.md).

## Procedure

1. Start from an up-to-date `main`:

   ```sh
   git switch -c release/vX.Y.Z origin/main
   ```

2. Bundle the entries. This writes `CHANGELOG.md`, sets the version in `Cargo.toml`, deletes the bundled entries, and prints the version:

   ```sh
   cargo run -- bundle
   ```

3. Update `Cargo.lock`. `bundle` does not do it yet (#70), and the release build uses `--locked`:

   ```sh
   cargo update -p logcraft --offline
   ```

   Only logcraft's own entry in `Cargo.lock` should change.

4. Commit as `Release X.Y.Z`. The release commit needs no entry, so the last paragraph of the message is the single line `Changelog: skip`. Open a pull request, let CI pass, and merge.

5. Tag the merge commit on `main` and push the tag:

   ```sh
   git fetch origin && git tag vX.Y.Z origin/main && git push origin vX.Y.Z
   ```

6. Watch the Release workflow:

   ```sh
   gh run list --workflow release.yml --limit 1
   gh run watch <id>
   ```

   If `gh run view --log` prints nothing, read the job log through the API:

   ```sh
   gh api repos/mekanics/logcraft/actions/jobs/<job-id>/logs
   ```

7. If the run fails before `announce`, no Release exists. See [Recovering from a failed run](#recovering-from-a-failed-run).

8. After `announce`, download one archive and check it. See [Downloading and checking an archive](#downloading-and-checking-an-archive). Treat a published release as immutable.

The tag must be `v` plus the version in `Cargo.toml`. A tag that does not match fails `plan` with `× This workspace doesn't have anything for dist to Release!`, and nothing is built.

## What a release contains

- `logcraft-<target>.tar.gz` for each target (Windows: `.zip`). The file name has no version; the version is in the release URL.
- One `.sha256` per archive, and `sha256.sum` for the whole release.
- `source.tar.gz` (with a `.sha256`) and `dist-manifest.json`.

Each archive holds the `logcraft` binary (`logcraft.exe` on Windows), `README.md`, and `LICENSE`.

The release title is `X.Y.Z - YYYY-MM-DD`. The body starts with `## Release Notes`, followed by the `###` groups of the `## [X.Y.Z] - YYYY-MM-DD` section of `CHANGELOG.md`.

| Target                       | Built on                                                   | Verified by                                                                       |
| ---------------------------- | ---------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `x86_64-unknown-linux-gnu`   | ubuntu-22.04, in `quay.io/pypa/manylinux_2_28_x86_64`      | runs natively, in `rockylinux:8` (glibc 2.28), and in `ubuntu:20.04` (glibc 2.31) |
| `aarch64-unknown-linux-gnu`  | ubuntu-22.04-arm, in `quay.io/pypa/manylinux_2_28_aarch64` | runs in `rockylinux:8` and `ubuntu:20.04` under qemu                              |
| `x86_64-unknown-linux-musl`  | ubuntu-22.04                                               | runs natively                                                                     |
| `aarch64-unknown-linux-musl` | ubuntu-22.04-arm                                           | runs under qemu                                                                   |
| `aarch64-apple-darwin`       | macos-15                                                   | runs natively                                                                     |
| `x86_64-apple-darwin`        | macos-15-intel                                             | runs under Rosetta                                                                |
| `x86_64-pc-windows-msvc`     | windows-2022                                               | runs natively                                                                     |
| `aarch64-pc-windows-msvc`    | windows-2022 (cross, plain cargo)                          | built, not executed: no arm64 Windows runner                                      |

The two gnu builds link against glibc 2.28 or older, so they run on RHEL 8 and Rocky 8, and on Ubuntu 20.04 or newer. The musl builds are fully static.

Verify runs for prereleases too. It checks each `.sha256` file and `sha256.sum`, and runs `logcraft --version`, which must print exactly `logcraft X.Y.Z`. If any check fails, `announce` does not run.

## Recovering from a failed run

If the run fails before `announce`, no Release exists.

1. Delete the tag. Delete one ref per push, because GitHub rejects a multi-ref delete when any ref is missing:

   ```sh
   git push --delete origin vX.Y.Z
   ```

2. Fix the cause on `main` through a pull request.
3. Tag again.

If a Release was created, `gh release delete <tag> --cleanup-tag` deletes the Release and the tag. It also deletes the local tag. A published release is still immutable in practice: users may have fetched it, so prefer a new patch version.

## Downloading and checking an archive

While the repository is private, only collaborators can download release assets. Use a fresh, empty directory:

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

One release uses about 16 minutes of runner time, about 4½ minutes wall clock: roughly 8 minutes Linux, 2½ minutes macOS, and 5 minutes Windows. On a private Free repository, macOS minutes bill at 10× and Windows at 2×, so a release costs about 40–45 billed minutes of the 2,000 a month. Pull requests run only the `plan` job, about 15 seconds.

## Go-public checklist

Installers and attestations are off while the repository is private. When it goes public:

- [ ] Enable installers (shell, PowerShell, Homebrew) by setting `installers` in `dist-workspace.toml`, then run `dist generate`.
- [ ] Enable attestations (`github-attestations`, #50).
- [ ] Add `cargo binstall` metadata (#51).
- [ ] Check whether dist's npm installer suits agent sandboxes (#60). It downloads from GitHub at install time, which fails under `--ignore-scripts` or without github.com access. The per-platform `optionalDependencies` pattern may be needed instead.
- [ ] Unblock the `$schema` modeline URLs ([ADR-015](adr/ADR-015-json-schemas-are-the-documented-contract.md)) and the distribution channels (#51–#61).
