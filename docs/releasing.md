# Releasing logcraft

A release is a tag. Pushing `vX.Y.Z` runs the Release workflow: dist plans the release, builds 8 targets, hosts the archives, `release-verify.yml` runs every archive it can execute and `npm-verify.yml` packs the npm packages and runs five of the six platform packages on a local registry, and only then does `announce` create the GitHub Release. After `announce`, the crate is published to crates.io (`custom-publish-crate`) and the npm packages are published to npm (`custom-publish-npm`) automatically. The decisions behind this are in [ADR-017](adr/ADR-017-release-pipeline-with-dist.md), [ADR-019](adr/ADR-019-crates-io-trusted-publishing.md), and [ADR-022](adr/ADR-022-npm-distribution-with-platform-packages.md).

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
8. Check that `custom-publish-crate` and `custom-publish-npm` passed. See [Publishing to crates.io](#publishing-to-cratesio) and [Publishing to npm](#publishing-to-npm).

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

## Publishing to npm

Publishing is automatic. `release.yml` runs two custom jobs for npm:

- **`custom-npm-verify`** (`.github/workflows/npm-verify.yml`) runs **before** `announce`, next to `custom-release-verify`. Job `pack` builds the seven tarballs from the six release archives shipped to npm using `node npm/pack.mjs` (checking each of those six archives against its `.sha256`, skipping the two glibc Linux archives, and checking that every platform package in `npm/targets.json` is covered by the runner list in `pack`) and uploads them as `npm-tarballs`. Job `verify` installs and runs five of the six platform packages from a local Verdaccio registry with npm and pnpm on `ubuntu-latest`, `ubuntu-22.04-arm`, `macos-latest`, `macos-15-intel`, and `windows-latest`. `@logcraft-cli/win32-arm64` is built, not executed (no arm64 Windows runner). Job `pack` also refuses a plan whose prerelease flag contradicts its version, because the two would lead to different dist-tags. If `custom-npm-verify` fails, `announce` does not run, no GitHub Release is created, and nothing is published anywhere.
- **`custom-publish-npm`** (`.github/workflows/publish-npm.yml`) runs **after** `announce`, next to `custom-publish-crate`. Job `read-plan` picks the dist-tag `latest` for stable releases and `next` for prereleases (`latest` never moves on a prerelease). Job `publish` runs in the GitHub environment `release` with npm trusted publishing (OIDC; requires npm 11.5.1 or newer, no stored token) and runs `node npm/publish.mjs --dir tarballs --tag "$TAG"`. Job `smoke` waits up to 10 minutes until the public registry lists all seven packages, installs and runs three platform packages with npm and pnpm on `ubuntu-latest`, `macos-latest`, and `windows-latest` (the other three are checked for being listed, not executed), and checks on Linux that provenance is attached to `logcraft-cli`.

`npm/publish.mjs` checks all seven packages on the registry before publishing the first and stops if any answer is unclear. It publishes the six `@logcraft-cli/*` platform packages first and `logcraft-cli` last, skipping any version already on the registry so re-running a failed job is safe. Unless `--registry` is given, it leaves the choice of registry to npm and notices a different registry only when that registry's address appears in a "not found" answer. It refuses any tarball whose manifest sets `publishConfig` or a top-level `tag`, or whose `private` is true (any truthy value; `private: false` is accepted), and refuses a prerelease under `--tag latest`.

No registry secret is stored. The trusted publisher registered on npmjs.com for each of the seven packages (`logcraft-cli` and the six `@logcraft-cli/*` packages) is:

| Field       | Value         |
| ----------- | ------------- |
| Owner       | `mekanics`    |
| Repository  | `logcraft`    |
| Workflow    | `release.yml` |
| Environment | `release`     |

Three rules apply to the trusted publisher setup:

- npm matches the top-level workflow (`release.yml`), not the reusable `publish-npm.yml`. Renaming `release.yml` or the `release` environment breaks publishing until all seven configurations are updated.
- Direct publishing must be allowed on each configuration (new configurations allow only staged publishing by default).
- A configuration that is not used by a successful publish within 2 days expires.

### Before publishing by hand

From the directory where you will run the script, check the npm executable on `PATH` (`command` bypasses shell aliases):

```sh
command npm config get registry '@logcraft-cli:registry' dry-run
```

Stop unless `registry` is `https://registry.npmjs.org/`, `@logcraft-cli:registry` is `undefined` or the same URL, and `dry-run` is `false`. A scope override can send the six platform packages to a different registry from the main package. With `dry-run` enabled, npm can report success without publishing.

### When publishing fails

- **`custom-npm-verify` fails**: no GitHub Release exists. Follow [Recovering from a failed run](#recovering-from-a-failed-run).
- **A lookup failure in `custom-publish-npm`**: `npm/publish.mjs` could not tell whether a version exists on npm, so nothing was published. Run `npm view <name>@<version> version` (adding `--registry <url>` when one was used) to see npm's answer. Fix the cause and use **Re-run failed jobs**.
- **A publish failure in `custom-publish-npm`**: the GitHub Release exists and npm is behind. In CI, `npm/publish.mjs` prints only its own fixed wording, package names, versions, local paths, npm's exit status, and npm's error codes; it never prints npm's own output, because that could hold credentials. Fix the cause from the package name and error code in the log, then use **Re-run failed jobs** on that workflow run. It is safe because `publish` skips packages already on the registry. Do not use **Re-run all jobs**, because the GitHub Release already exists and `announce` would fail.
- **A `smoke` failure in `custom-publish-npm`**: the packages are already published on npm (npm is not behind). Investigate the failing smoke leg and re-run the failed job.

As a last resort, if automated publishing cannot be fixed in time, download the `npm-tarballs` artifact, [check the npm settings](#before-publishing-by-hand), log in with `command npm login`, and run `node npm/publish.mjs --dir <tarballs> --tag <latest|next>` in an ordinary terminal without redirecting output. Do not run `npm publish <tarball>` directly to diagnose a failure: that is a real publish without the script's `--access public --tag <tag>` flags and prerelease guard. The `smoke` job checks provenance of `logcraft-cli` only: a platform package published by hand does not fail that check, but publishing `logcraft-cli` by hand has no OIDC provenance, so the provenance check fails for that version.

### Deprecate, never unpublish

If a bad version reached npm, deprecate it and release a fixed patch version:

```sh
npm deprecate logcraft-cli@<V> "<reason>"
```

This project never unpublishes. A version number, once used, can never be used again.

### Releasing without npm

For an urgent release when the npm jobs themselves are broken:

1. Remove `"./npm-verify"` from `publish-jobs` and `"./publish-npm"` from `post-announce-jobs` in `dist-workspace.toml`.
2. Run `dist generate`.
3. Commit `dist-workspace.toml` and `.github/workflows/release.yml` together.
4. Cut the release without npm, then restore both entries afterwards.

## First publish to npm

npm trusted publishing cannot create a package, so each package's first version (`0.4.0`) is published once by hand from the pull-request branch by a maintainer with two-factor authentication. Keep `dist` and `out` as two separate directories, and give `--out` a directory used for nothing else: `npm/pack.mjs` treats a directory named `packages` and files named `logcraft-cli-*.tgz` inside `--out` as its own earlier output and deletes them before packing (any other entry makes it refuse). `--out` must not be a symbolic link, no input (`--dist`, `--plan`, `--host-binary`) may lie inside `--out`, and two packers must not run into the same directory at once.

1. Release `0.4.0` from `main` by the usual procedure above, before merging the npm pull request, so the GitHub Release `v0.4.0` exists. Step 8's check for `custom-publish-npm` does not apply to that release because the npm jobs are not on `main` yet. Once the Release exists, switch back to the npm pull-request branch before packing.
2. Create the npm organisation `logcraft-cli` (free for public packages), with 2FA enabled on the account.
3. Download the `v0.4.0` release archives:

   ```sh
   gh release download v0.4.0 --repo mekanics/logcraft --dir dist
   ```

4. Pack the seven tarballs (the script prints the real path of each tarball, such as `/private/var/...` on macOS):

   ```sh
   node npm/pack.mjs --dist dist --plan dist/dist-manifest.json --out out
   ```

5. [Check the npm settings](#before-publishing-by-hand), then log in and publish. Run this in an ordinary terminal and do not redirect its output, so npm gets the terminal and can prompt for the one-time password:

   ```sh
   command npm login
   node npm/publish.mjs --dir out --tag latest
   ```

6. Check the published version against the public registry:

   ```sh
   node npm/test/e2e.mjs --registry https://registry.npmjs.org --version 0.4.0 --pm npm
   ```

7. Merge the pull request.
8. Register the trusted publisher (the table above) on all seven packages, allowing direct publishing on each.
9. Within 2 days, cut a release candidate by following the usual procedure above (release branch, `cargo run -- bundle --pre rc` in place of `cargo run -- bundle`, commit, pull request, merge, and tag the merge commit on `main`). Preview its version with `cargo run -- version --pre rc`, because plain `cargo run -- version` previews the stable one. The release candidate runs the full pipeline and publishes under `next`. That is the first automated publish.

If npm rejects the name `logcraft-cli` at step 5 (its similar-name check cannot be tested in advance), stop: the six platform packages are already published and harmless, and the main package name has to be decided again.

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

## Version pins bumped by hand

Renovate does not update the tool versions pinned for the npm test and release workflows. Bump these by hand when updating them:

- The Verdaccio version in `npm/test/registry.mjs`.
- The fallback Yarn version in `npm/test/e2e.mjs`.
- The pnpm, Yarn, and Bun versions in the `npm` job of `.github/workflows/ci.yml`, and the pnpm version in `.github/workflows/npm-verify.yml` and `.github/workflows/publish-npm.yml`.

## Cost

One release uses about 16 minutes of runner time, about 4½ minutes wall clock: roughly 8 minutes Linux, 2½ minutes macOS, and 5 minutes Windows. The repository is public, so these minutes are not billed. For every stable release, the `smoke` job also runs one `cargo install` (a compile) and one `cargo binstall` on each of ubuntu, macos and windows, which adds to the release's run time. Pull requests run only the `plan` job, about 15 seconds.

## Open release work

Each release carries the shell and PowerShell installers (`logcraft-installer.sh`, `logcraft-installer.ps1`). Homebrew and attestations are off. Still open:

- [ ] Enable attestations (`github-attestations`, #50). The repository is public, so they no longer need Enterprise Cloud.
- [ ] Unblock the `$schema` modeline URLs ([ADR-015](adr/ADR-015-json-schemas-are-the-documented-contract.md)).
- [ ] Ship the remaining distribution channels in this order (#46): the GitHub Action that runs `check` (#58), the PyPI package `logcraft-cli` (#61).

Parked until a project or a user needs it (#46):

- The Homebrew installer (#52): `"homebrew"` in `installers` in `dist-workspace.toml`, then `dist generate`. It needs a tap repository and a token for dist to push to it.
- The other OS package managers (#53–#56, #59, #62, #63), the Docker image (#57), and the completions and man page the package managers install (#49).
