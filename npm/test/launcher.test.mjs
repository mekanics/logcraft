// The npm launcher: which binary it runs and which exit code it reports.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createRequire } from "node:module";
import { test } from "node:test";

const require = createRequire(import.meta.url);
const { resolveBinary, exitCodeFor } = require("../launcher/logcraft.js");

const installed = (request) => `/node_modules/${request}`;
const notInstalled = (request) => {
  throw Object.assign(new Error(`Cannot find module '${request}'`), {
    code: "MODULE_NOT_FOUND",
  });
};

// T1
test("an unsupported platform is named, with the install page", () => {
  const { error } = resolveBinary({
    platform: "freebsd",
    arch: "x64",
    env: {},
    resolve: installed,
  });
  assert.match(error, /freebsd-x64/);
  assert.ok(error.includes("https://mekanics.github.io/logcraft/docs/install/"));
});

// T2
test("a skipped platform package is named, with the flag that skips it", () => {
  const { error } = resolveBinary({
    platform: "darwin",
    arch: "arm64",
    env: {},
    resolve: notInstalled,
  });
  assert.ok(error.includes("@logcraft-cli/darwin-arm64"));
  assert.ok(error.includes("--omit=optional"));
});

// T3
test("LOGCRAFT_BINARY wins over an installed platform package", () => {
  assert.deepEqual(
    resolveBinary({
      platform: "darwin",
      arch: "arm64",
      env: { LOGCRAFT_BINARY: "/x/logcraft" },
      resolve: installed,
    }),
    { path: "/x/logcraft" },
  );
});

// T4
test("the exit code of the binary is passed on unchanged", () => {
  assert.equal(exitCodeFor({ status: 0 }), 0);
  assert.equal(exitCodeFor({ status: 1 }), 1);
  assert.equal(exitCodeFor({ status: 2 }), 2);
});

// T5
test("a binary killed by a signal exits 128 plus the signal number", () => {
  assert.equal(exitCodeFor({ status: null, signal: "SIGTERM" }), 143);
});

// T6
test("a binary that cannot be started exits 127", () => {
  const error = Object.assign(new Error("spawn ENOENT"), { code: "ENOENT" });
  assert.equal(exitCodeFor({ error }), 127);
});

// T6
test("a path with a line break still gives a one-line message", () => {
  const { stderr } = spawnSync(process.execPath, [require.resolve("../launcher/logcraft.js")], {
    env: { ...process.env, LOGCRAFT_BINARY: "/missing/logcraft\n" },
    encoding: "utf8",
  });
  assert.match(
    stderr,
    /^logcraft-cli: cannot run \/missing\/logcraft[^\r\n]* to the path of a logcraft binary\.\n$/,
  );
});
