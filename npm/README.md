# logcraft-cli

[logcraft](https://github.com/mekanics/logcraft) manages changelog entries without merge conflicts. Each change adds one small YAML file, and at release time `logcraft bundle` turns the files into `CHANGELOG.md` and bumps the version.

This package installs the prebuilt logcraft binary for your platform. It has no install script.

```sh
pnpm add -D logcraft-cli
```

Or run it without installing:

```sh
npx logcraft-cli --version
```

Installed, the command is `logcraft`. Supported platforms, other ways to install, and help: https://mekanics.github.io/logcraft/docs/install/
