// Installs logcraft-cli with one package manager, the way a user does, and runs it.
//
//   node npm/test/e2e.mjs --registry local --tarballs <dir> --version <V> --pm <npm|pnpm|yarn|bun>
//   node npm/test/e2e.mjs --registry <url> --version <V> --pm <npm|pnpm|yarn|bun>
//
// `local` starts a registry on this machine and publishes the tarballs to it; the public one is
// then out of reach. <V> is the version of the tarballs and of the logcraft binary in them.
//
// Prints `ok <row> <pm> <detail>` per row. Stops at the first row that fails, with a FAILED
// line on stderr and exit code 1. Exit code 2 when the command line is wrong.

import { existsSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";

import { distTagFor } from "../publish.mjs";
import { check, describe, ok, publishTo, runScript, startRegistry, UsageError } from "./registry.mjs";

const { main: MAIN, targets } = JSON.parse(readFileSync(new URL("../targets.json", import.meta.url), "utf8"));
const HOST = Object.values(targets).find(({ os, cpu }) => os === process.platform && cpu === process.arch)?.package;

/** For when the active Yarn is Yarn 1, which has no `dlx`, or one that runs install scripts. */
const YARN_VERSION = "4.18.1";

const USAGE =
  "Usage: node npm/test/e2e.mjs --registry <url|local> --version <V> --pm <npm|pnpm|yarn|bun> [--tarballs <dir>]";

/** The commands of each package manager: add a devDependency, run its bin, run a package once. */
const PACKAGE_MANAGERS = {
  npm: () => ({
    add: ["npm", "install", "--save-dev"],
    // --no: without it npm would download a package named `logcraft` when there is no such bin.
    exec: ["npm", "exec", "--no", "--"],
    once: ["npx", "--yes"],
  }),
  pnpm: () => ({
    add: ["pnpm", "add", "--save-dev"],
    // --silent: before the first command pnpm can check the installation, and reports on stdout.
    exec: ["pnpm", "--silent", "exec"],
    once: ["pnpm", "dlx"],
  }),
  yarn: async (sandbox) => {
    const yarn = await findYarn(sandbox);
    // --quiet: without it the install log is on stdout too.
    return { add: [...yarn, "add", "--dev"], exec: [...yarn, "run"], once: [...yarn, "dlx", "--quiet"] };
  },
  bun: () => ({ add: ["bun", "add", "--dev"], exec: ["bun", "run"], once: ["bunx"] }),
};

function parse() {
  const { values } = parseArgs({
    options: {
      registry: { type: "string" },
      version: { type: "string" },
      pm: { type: "string" },
      tarballs: { type: "string" },
    },
  });
  const { registry, version, pm, tarballs } = values;
  const fail = (reason) => {
    throw new UsageError(`${reason}. ${USAGE}`);
  };
  const missing = ["registry", "version", "pm"].filter((name) => !values[name]);
  if (registry === "local" && !tarballs) missing.push("tarballs");
  if (missing.length > 0) fail(`missing ${missing.map((name) => `--${name}`).join(", ")}`);
  if (!Object.hasOwn(PACKAGE_MANAGERS, pm)) fail(`--pm must be one of ${Object.keys(PACKAGE_MANAGERS).join(", ")}`);
  if (registry !== "local") {
    if (!/^https?:\/\//.test(registry) || !URL.canParse(registry)) fail("--registry must be local or an http(s) URL");
    if (tarballs) fail("--tarballs only goes with --registry local");
  }
  try {
    distTagFor(version);
  } catch {
    fail("--version must be a version like 1.0.0 or 1.0.0-rc.1");
  }
  return { registry, version, pm, tarballs: tarballs && resolve(tarballs) };
}

/**
 * The active Yarn of Corepack when it blocks install scripts by default (4.14), else a pinned
 * one. Always by version: for `yarn dlx` Corepack ignores the active one and wants its own.
 */
async function findYarn(sandbox) {
  const { run } = sandbox.place();
  const active = (await run("yarn", ["--version"])).stdout.trim();
  const [major, minor] = active.split(".").map(Number);
  const version = major > 4 || (major === 4 && minor >= 14) ? active : YARN_VERSION;

  const yarn = ["corepack", `yarn@${version}`];
  const result = await run(yarn[0], [yarn[1], "--version"]);
  if (result.status === 0) return yarn;
  throw new Error(
    `Corepack does not have Yarn ${version} yet. Run \`${yarn.join(" ")} --version\` once, which downloads it: ${describe(result)}`,
  );
}

/**
 * The platform packages anywhere below `dir`, unpacked or as an archive of Yarn: it includes
 * the caches, so a package that was downloaded and not linked counts too. Links are not followed.
 */
function platformPackages(dir) {
  const found = new Set();
  for (const entry of readdirSync(dir, { withFileTypes: true, recursive: true })) {
    const path = join(entry.parentPath, entry.name);
    const archive = /^(@logcraft-cli)-(.+?)-npm-.*\.zip$/.exec(entry.name);
    if (archive) found.add(`${archive[1]}/${archive[2]}`);
    const isPackage = entry.isDirectory() && /[\\/]@logcraft-cli$/.test(entry.parentPath);
    if (isPackage && existsSync(join(path, "package.json"))) {
      found.add(JSON.parse(readFileSync(join(path, "package.json"), "utf8")).name);
    }
  }
  return [...found].sort();
}

function isJson(text) {
  try {
    return typeof JSON.parse(text) === "object";
  } catch {
    return false;
  }
}

await runScript(parse, async ({ registry: address, version, pm, tarballs }, sandbox) => {
  const { add, exec, once } = await PACKAGE_MANAGERS[pm](sandbox);

  let registry = { url: address, local: false };
  if (address === "local") {
    registry = await startRegistry(sandbox);
    const result = await publishTo(registry, sandbox, { dir: tarballs, tag: distTagFor(version) });
    if (result.status !== 0) throw new Error(`cannot publish the tarballs in ${tarballs}: ${describe(result)}`);
  }

  const run = (place, [command, ...args], more, options) => place.run(command, [...args, ...more], options);
  const expect = (row, passes, expected, result) => check(row, pm, passes(result), expected, describe(result));
  const newProject = () => {
    const place = sandbox.place(registry);
    writeFileSync(join(place.dir, "package.json"), '{ "name": "e2e", "version": "1.0.0", "private": true }\n');
    return place;
  };

  const spec = `${MAIN}@${version}`;
  const versionLine = `logcraft ${version}`;
  const printsVersion = ({ status, stdout }) => status === 0 && stdout.replace(/\r?\n$/, "") === versionLine;

  // T16
  const project = newProject();
  const logcraft = (...args) => run(project, exec, ["logcraft", ...args]);
  const added = await run(project, add, [spec]);
  expect("T16", ({ status }) => status === 0, `${add.join(" ")} ${spec} to exit 0`, added);
  const installed = await logcraft("--version");
  expect("T16", printsVersion, `exit 0 and only "${versionLine}" on stdout`, installed);
  ok("T16", pm, `${exec.join(" ")} logcraft --version prints ${versionLine}`);

  // T17
  const oneShot = await run(sandbox.place(registry), once, [spec, "--version"]);
  expect("T17", printsVersion, `exit 0 and only "${versionLine}" on stdout`, oneShot);
  ok("T17", pm, `${once.join(" ")} ${spec} --version prints ${versionLine}`);

  // T18
  const packages = platformPackages(project.base);
  check("T18", pm, packages.length === 1 && packages[0] === HOST, `only ${HOST}`, packages.join(", ") || "none");
  ok("T18", pm, `installed only ${HOST}`);

  // T19
  const setup = [
    await project.run("git", ["init", "--quiet"]),
    await logcraft("init"),
    await logcraft("gen", "--title", "A valid entry", "--type", "feat"),
  ];
  for (const result of setup) {
    expect("T19", ({ status }) => status === 0, "git init, logcraft init and logcraft gen to exit 0", result);
  }
  const valid = await logcraft("check");
  expect("T19", ({ status }) => status === 0, "logcraft check to exit 0 with a valid entry", valid);
  const broken = join(project.dir, ".changelogs", "broken.yml");
  writeFileSync(broken, "title: [\n");
  const invalid = await logcraft("check");
  const isFailedCheck = ({ status, stdout }) => status === 1 && /^FAILED:/m.test(stdout);
  expect("T19", isFailedCheck, "logcraft check to exit 1 with a FAILED: line on stdout", invalid);
  const undecided = await logcraft("check", "--base", "no-such-ref");
  expect("T19", ({ status }) => status === 2, "logcraft check --base no-such-ref to exit 2", undecided);
  rmSync(broken);
  ok("T19", pm, "logcraft check exits 0, 1 and 2");

  // T20: without a terminal, gen must name every missing flag.
  const prompt = await logcraft("gen");
  const namesFlags = ({ status, stderr }) => status === 2 && stderr.includes("--title") && stderr.includes("--type");
  expect("T20", namesFlags, "logcraft gen to exit 2 and to name --title and --type on stderr", prompt);
  // To logcraft, no stdin looks like the null device. So the installed launcher also runs a
  // program that shows what arrives: Node, which every platform can start, with this script.
  const marker = "a line on stdin\n";
  writeFileSync(join(project.dir, "copy-stdin.cjs"), "process.stdin.pipe(process.stdout);\n");
  const copied = await run(project, exec, ["logcraft", "copy-stdin.cjs"], {
    input: marker,
    env: { LOGCRAFT_BINARY: process.execPath },
  });
  const isCopy = ({ status, stdout }) => status === 0 && stdout === marker;
  expect("T20", isCopy, `the launcher to forward stdin, so exit 0 and ${JSON.stringify(marker)} on stdout`, copied);
  ok("T20", pm, "logcraft gen without a terminal exits 2 and names --title and --type, and the launcher forwards stdin");

  // T21
  const report = await logcraft("status", "--format", "json");
  expect("T21", ({ status, stdout }) => status === 0 && isJson(stdout), "exit 0 and only JSON on stdout", report);
  ok("T21", pm, "logcraft status --format json prints JSON");

  // T22
  if (pm !== "npm") return;
  const bare = newProject();
  const omitted = await run(bare, ["npm", "install", "--omit=optional"], [spec]);
  expect("T22", ({ status }) => status === 0, `npm install --omit=optional ${spec} to exit 0`, omitted);
  const refused = await run(bare, exec, ["logcraft"]);
  const namesPackage = ({ status, stderr }) => status === 127 && stderr.includes(HOST);
  expect("T22", namesPackage, `exit 127 and ${HOST} on stderr`, refused);
  ok("T22", pm, `without optional dependencies logcraft exits 127 and names ${HOST}`);
});
