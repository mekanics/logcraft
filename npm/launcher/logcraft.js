#!/usr/bin/env node
"use strict";

// Runs the logcraft binary of the platform package that npm installed next to this
// one. Must run on Node 18 and must never write to stdout: that belongs to the binary.

const { spawnSync } = require("node:child_process");
const { constants } = require("node:os");
const { getSystemErrorMap } = require("node:util");

const { main, targets } = loadTargets();

const INSTALL_PAGE = "https://mekanics.github.io/logcraft/docs/install/";
const ESCAPE_HATCH = "Or set LOGCRAFT_BINARY to the path of a logcraft binary.";

/** `targets.json` sits next to the launcher when published, one directory up in the repository. */
function loadTargets() {
  try {
    return require("./targets.json");
  } catch (error) {
    if (error.code !== "MODULE_NOT_FOUND") throw error;
    return require("../targets.json");
  }
}

/** Returns `{ path }` of the binary to run, or `{ error }` with the line to print. */
function resolveBinary({ platform, arch, env, resolve }) {
  if (env.LOGCRAFT_BINARY) return { path: env.LOGCRAFT_BINARY };

  const platforms = Object.values(targets);
  const target = platforms.find(({ os, cpu }) => os === platform && cpu === arch);
  if (!target) {
    const supported = platforms.map(({ os, cpu }) => `${os}-${cpu}`).sort().join(", ");
    return {
      error: `${main}: no prebuilt logcraft binary for ${platform}-${arch}. Supported: ${supported}. Other ways to install: ${INSTALL_PAGE} ${ESCAPE_HATCH}`,
    };
  }

  try {
    return { path: resolve(`${target.package}/bin/${target.exe}`) };
  } catch {
    return {
      error: `${main}: the package ${target.package} is not installed. It is an optional dependency of ${main}, and your package manager skipped it (for example with --omit=optional or --no-optional). Reinstall with optional dependencies. ${ESCAPE_HATCH}`,
    };
  }
}

/** Maps a `spawnSync` result to the exit code a shell would report. */
function exitCodeFor({ status, signal, error }) {
  if (error) return 127;
  // A null status means killed by a signal. Node has no name for some signals
  // (Linux real-time ones); those must still not exit 0.
  if (status === null) return 128 + (constants.signals[signal] ?? 0);
  return status;
}

/** `ENOENT: no such file or directory` rather than Node's `spawnSync <path> ENOENT`. */
function osErrorMessage(error) {
  const known = getSystemErrorMap().get(error.errno);
  return known ? known.join(": ") : error.message;
}

/** Prints one line on stderr: a line break in a path is shown escaped, never written. */
function printError(message) {
  const escape = (char) => `\\u${char.charCodeAt(0).toString(16).padStart(4, "0")}`;
  console.error(message.replace(/[\u0000-\u001f\u007f-\u009f\u2028\u2029]/g, escape));
}

function run() {
  const { path, error } = resolveBinary({
    platform: process.platform,
    arch: process.arch,
    env: process.env,
    resolve: require.resolve,
  });
  if (error) {
    printError(error);
    return 127;
  }

  const result = spawnSync(path, process.argv.slice(2), { stdio: "inherit", shell: false });
  if (result.error) {
    printError(`${main}: cannot run ${path}: ${osErrorMessage(result.error)}. ${ESCAPE_HATCH}`);
  }
  return exitCodeFor(result);
}

module.exports = { resolveBinary, exitCodeFor };

if (require.main === module) process.exitCode = run();
