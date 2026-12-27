# logcraft-cli

[logcraft](https://github.com/mekanics/logcraft) manages changelog entries without merge conflicts. Each change adds one small YAML file in `.changelogs/`, and at release time `logcraft bundle` turns the pending entries into `CHANGELOG.md` and bumps the version.

## Install

```sh
pnpm add -D logcraft-cli          # or: npm install -D logcraft-cli / yarn add -D logcraft-cli / bun add -d logcraft-cli
pnpm exec logcraft --version
```

Or run it one-shot without installing:

```sh
npx logcraft-cli --version        # also: pnpm dlx logcraft-cli, yarn dlx logcraft-cli, bunx logcraft-cli
```

To try a release candidate, install under the `next` dist-tag (`latest` never points at a prerelease):

```sh
pnpm add -D logcraft-cli@next
```

The package named `logcraft` on npm is not this tool. Do not run `npx logcraft` outside a project that has `logcraft-cli` installed.

## First commands

```sh
pnpm exec logcraft init
pnpm exec logcraft gen --title "Add dark mode support" --type feat
pnpm exec logcraft check --base origin/main
pnpm exec logcraft agents --command "pnpm exec logcraft" >> AGENTS.md
```

## How the binary is installed

`logcraft-cli` chooses and installs the prebuilt native binary for your platform automatically via one of six `@logcraft-cli/*` optional dependencies (`darwin-arm64`, `darwin-x64`, `linux-arm64-musl`, `linux-x64-musl`, `win32-arm64`, `win32-x64`). Linux uses the static musl build, which runs on every distribution including Alpine; despite the `-musl` in their names, the two Linux packages declare both `glibc` and `musl` and install on either. No package has an install script, so installation works when dependency install scripts are blocked.

The package needs Node 18 or newer for its small launcher script; `logcraft` itself is a single native binary.

## Environment and exit codes

- **`LOGCRAFT_BINARY`**: set this to the path of a real `logcraft` binary to make the launcher run that binary instead. Give a path, not a bare command name such as `logcraft` (which is looked up on `PATH` and could find the launcher itself).
- **Exit 127**: the launcher exits 127 with one line on stderr starting `logcraft-cli:` when your platform has no prebuilt binary, when the optional platform package was skipped (for example with `--omit=optional` or `--no-optional`), or when the binary cannot be started. `logcraft` itself exits only 0, 1, or 2; if killed by a signal, the launcher exits 128 plus the signal number (or 128 when Node cannot name the signal, such as some Linux real-time signals).

## Links

- Documentation: https://mekanics.github.io/logcraft/
- Install guide: https://mekanics.github.io/logcraft/docs/install/
- Repository: https://github.com/mekanics/logcraft
