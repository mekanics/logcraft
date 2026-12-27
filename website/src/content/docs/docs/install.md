---
title: Install logcraft
description: 'Install logcraft from crates.io, from npm as logcraft-cli, or by downloading the release archive for your platform.'
type: how-to
sidebar:
  label: Install
  order: 2
next:
  link: ../quickstart/
  label: Quickstart
---

Install logcraft from crates.io (`cargo install logcraft --locked` or `cargo binstall logcraft`), from npm (`pnpm add -D logcraft-cli` or `npx logcraft-cli`), or download the archive for your platform from the latest GitHub Release and put `logcraft` on your `PATH`.

Other channels are planned and listed at the end of this page.

## Install from crates.io

With a Rust toolchain, install the latest release from crates.io:

```sh
cargo install logcraft --locked
```

`cargo install` compiles logcraft and needs Rust 1.98 or newer. `--locked` builds with the dependency versions the release was tested with.

To skip the compile, use [`cargo binstall`](https://github.com/cargo-bins/cargo-binstall). It downloads the release archive for your platform from GitHub Releases:

```sh
cargo binstall logcraft
```

Both put `logcraft` in Cargo's bin directory, `~/.cargo/bin` by default. To install a specific version, pass `--version <version>` to `cargo install`, or use `cargo binstall logcraft@<version>`.

## Install from npm

Install `logcraft-cli` as a devDependency, or run it one-shot without installing:

```sh
pnpm add -D logcraft-cli          # or: npm install -D logcraft-cli / yarn add -D logcraft-cli / bun add -d logcraft-cli
pnpm exec logcraft --version      # run the installed binary inside the project
npx logcraft-cli --version        # one-shot, no install: also pnpm dlx logcraft-cli, yarn dlx logcraft-cli, bunx logcraft-cli
```

`logcraft-cli` installs the prebuilt binary for your platform automatically from one of the six `@logcraft-cli/*` optional dependencies (using static musl builds on Linux, which run on every distribution including Alpine). No package has an install script, so installation works even when npm, pnpm, Yarn, or Bun blocks dependency install scripts.

The npm package needs Node 18 or newer for its small launcher script; `logcraft` itself is still one native binary.

To try a release candidate, install under the `next` dist-tag (`latest` never points at a prerelease):

```sh
pnpm add -D logcraft-cli@next
```

Yarn 4.18 refuses by default a version published less than a day ago. A Yarn user who wants a release on its first day sets `npmMinimalAgeGate` to `0` (or waits a day).

:::caution[Do not run `npx logcraft`]
The package named `logcraft` on npm is not this tool. Use `pnpm exec logcraft` inside a project that has `logcraft-cli` installed, or `npx logcraft-cli` for one-shot runs.
:::

## Download a release archive

Every GitHub Release has one archive per platform. Archive names carry no version: the version is in the URL. `releases/latest/download/<name>` serves the latest release; for a pinned version, use `releases/download/v<version>/<name>`.

| Platform | Archive |
| --- | --- |
| Linux x86_64, static | `logcraft-x86_64-unknown-linux-musl.tar.gz` |
| Linux ARM64, static | `logcraft-aarch64-unknown-linux-musl.tar.gz` |
| Linux x86_64, glibc 2.28+ | `logcraft-x86_64-unknown-linux-gnu.tar.gz` |
| Linux ARM64, glibc 2.28+ | `logcraft-aarch64-unknown-linux-gnu.tar.gz` |
| macOS, Apple silicon | `logcraft-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `logcraft-x86_64-apple-darwin.tar.gz` |
| Windows x86_64 | `logcraft-x86_64-pc-windows-msvc.zip` |
| Windows ARM64 | `logcraft-aarch64-pc-windows-msvc.zip` |

Each archive extracts to a directory `logcraft-<target>/` that holds the `logcraft` binary (`logcraft.exe` on Windows), `README.md`, `LICENSE`, and `CHANGELOG.md`. Each archive has a `.sha256` file next to it, and `sha256.sum` covers the whole release.

### Linux

The static build (musl) runs on any distribution, in containers, and in agent sandboxes. Replace `x86_64` with `aarch64` on ARM64:

```sh
curl -fsSLO https://github.com/mekanics/logcraft/releases/latest/download/logcraft-x86_64-unknown-linux-musl.tar.gz
curl -fsSLO https://github.com/mekanics/logcraft/releases/latest/download/logcraft-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum -c logcraft-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf logcraft-x86_64-unknown-linux-musl.tar.gz
sudo mv logcraft-x86_64-unknown-linux-musl/logcraft /usr/local/bin/
```

`sha256sum -c` prints `logcraft-x86_64-unknown-linux-musl.tar.gz: OK`.

The gnu builds (`logcraft-<arch>-unknown-linux-gnu.tar.gz`) need glibc 2.28 or newer: RHEL 8, Rocky 8, Ubuntu 20.04, or later.

### macOS

Apple silicon. Replace `aarch64` with `x86_64` on an Intel Mac:

```sh
curl -fsSLO https://github.com/mekanics/logcraft/releases/latest/download/logcraft-aarch64-apple-darwin.tar.gz
curl -fsSLO https://github.com/mekanics/logcraft/releases/latest/download/logcraft-aarch64-apple-darwin.tar.gz.sha256
shasum -a 256 -c logcraft-aarch64-apple-darwin.tar.gz.sha256
tar -xzf logcraft-aarch64-apple-darwin.tar.gz
sudo mv logcraft-aarch64-apple-darwin/logcraft /usr/local/bin/
```

### Windows

PowerShell, x86_64. Replace `x86_64` with `aarch64` on ARM64:

```powershell
$target = "x86_64-pc-windows-msvc"
$base = "https://github.com/mekanics/logcraft/releases/latest/download"
Invoke-WebRequest "$base/logcraft-$target.zip" -OutFile "logcraft-$target.zip"
Invoke-WebRequest "$base/logcraft-$target.zip.sha256" -OutFile "logcraft-$target.zip.sha256"
$expected = (Get-Content "logcraft-$target.zip.sha256").Split(" ")[0]
(Get-FileHash "logcraft-$target.zip" -Algorithm SHA256).Hash -eq $expected
Expand-Archive "logcraft-$target.zip" -DestinationPath "$env:LOCALAPPDATA\logcraft"
```

The hash line prints `True`. Add `%LOCALAPPDATA%\logcraft` to your `PATH`.

:::note[Note]
The ARM64 Windows build (`aarch64-pc-windows-msvc`) is compiled but not run in release verification, because no ARM64 Windows runner is available.
:::

## Build from the repository

Building logcraft from its repository needs Rust 1.98 or newer:

```sh
cargo install --git https://github.com/mekanics/logcraft --locked
```

This builds the latest commit on `main`, which can hold changes that are not released yet. crates.io and the archives above are the released version.

## Check the installation

Run `logcraft --version` (or `pnpm exec logcraft --version` for a project installed with pnpm). It prints the installed version:

```console
$ logcraft --version
logcraft {version}
```

## Install in CI

In CI, download a pinned version rather than `latest`, so a new release never changes a running pipeline. The GitHub Actions job in [Require entries in CI and git hooks](../guides/enforce-in-ci/#run-check-in-github-actions) installs the static Linux archive for a version set in `LOGCRAFT_VERSION` and checks its SHA-256.

If `logcraft-cli` is a devDependency, install the project's dependencies from the lockfile, including devDependencies and optional dependencies. No separate logcraft install is needed.

## Planned install channels

These channels are not available yet. Each has an open issue:

| Channel | Status |
| --- | --- |
| GitHub Action that runs `logcraft check` | Planned ([#58](https://github.com/mekanics/logcraft/issues/58)) |
| PyPI package `logcraft-cli` | Planned ([#61](https://github.com/mekanics/logcraft/issues/61)) |
| Shell and PowerShell installers | Planned ([#46](https://github.com/mekanics/logcraft/issues/46)) |
| Homebrew, apt and other OS package managers | Not planned yet. Ask in [#46](https://github.com/mekanics/logcraft/issues/46) if you need one |

The packages named `logcraft` on npm and PyPI are not this tool. Do not run `npx logcraft` or `uvx logcraft`.
