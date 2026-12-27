// Turns release archives and a version into the npm packages and their tarballs.
//
//   node npm/pack.mjs --dist <dir> --plan <dist-manifest.json> --out <dir>
//   node npm/pack.mjs --host-binary <path> --version <V> --out <dir>
//
// Package directories go to <out>/packages/, tarballs to <out>/. This script owns <out>: it
// refuses a directory that holds anything else, and removes its earlier output before it
// starts, so <out> ends with the seven new tarballs or none. Exit 1 when it refuses to pack,
// 2 when the command line is wrong (nothing on disk changes). Either way stderr gets one line.

import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  chmodSync,
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  realpathSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, relative, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const APP = "logcraft";
const { main: MAIN, targets, notShipped } = JSON.parse(readSource("targets.json"));

const FLAGS = {
  "--dist": "<dir>",
  "--plan": "<dist-manifest.json>",
  "--host-binary": "<path>",
  "--version": "<V>",
  "--out": "<dir>",
};
const RELEASE_FLAGS = ["--dist", "--plan", "--out"];
const HOST_FLAGS = ["--host-binary", "--version", "--out"];
const INPUT_FLAGS = ["--dist", "--plan", "--host-binary"];

const OS_NAMES = { darwin: "macOS", linux: "Linux", win32: "Windows" };
const EXTRACTORS = {
  ".tar.gz": (archive) => ["tar", ["-xzf", archive]],
  ".zip": (archive) => ["unzip", ["-q", "-o", archive]],
};

/** The invocation is wrong: exit 2 instead of 1. */
class UsageError extends Error {}

/** A file of this repository, by its path relative to `npm/`. */
function readSource(path) {
  return readFileSync(new URL(path, import.meta.url));
}

/** Quotes a value from outside, so that it cannot be read as part of the message. */
function quote(value) {
  return String(JSON.stringify(value));
}

/** Shows control, format and line-separator characters escaped: one message, one line. */
function oneLine(text) {
  return text.replace(
    /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/gu,
    (char) => `\\u{${char.codePointAt(0).toString(16)}}`,
  );
}

function parseFlags(args) {
  const flags = {};
  for (let i = 0; i < args.length; i += 1) {
    const flag = args[i];
    if (!Object.hasOwn(FLAGS, flag)) {
      throw new UsageError(`unknown argument ${quote(flag)}`);
    }
    if (Object.hasOwn(flags, flag)) throw new UsageError(`${flag} is given twice`);
    const value = args[i + 1];
    if (!value || value.startsWith("--")) {
      throw new UsageError(`${flag} needs a value: ${flag} ${FLAGS[flag]}`);
    }
    flags[flag] = value;
    i += 1;
  }

  const given = Object.keys(flags);
  const mode = [RELEASE_FLAGS, HOST_FLAGS].find((names) =>
    given.some((flag) => flag !== "--out" && names.includes(flag)),
  );
  if (!mode) {
    throw new UsageError("missing --dist <dir> (a release) or --host-binary <path> (a local build)");
  }
  const extra = given.find((flag) => !mode.includes(flag));
  if (extra) throw new UsageError(`${extra} does not go with ${mode[0]}`);
  const missing = mode.filter((flag) => !given.includes(flag));
  if (missing.length > 0) {
    throw new UsageError(`missing ${missing.map((flag) => `${flag} ${FLAGS[flag]}`).join(", ")}`);
  }
  return flags;
}

/**
 * The real location of a path from the command line, resolved by the file system: `link/..`
 * is the parent of what the link names. Text functions (`resolve`, `join`, `normalize`) and
 * plain `realpathSync`, which starts with `resolve`, would drop `link/..` instead and name
 * another place. Only the result of this function may go to them.
 *
 * What cannot be opened gets the real location of its nearest ancestor plus the remaining
 * names, and `error` says why.
 */
function locate(flag, path) {
  try {
    statSync(path); // stricter than realpath, which accepts `file/..` on macOS
    return { path: realpathSync.native(path) };
  } catch (error) {
    // dirname and basename only cut the text at the last separator.
    const name = basename(path);
    if (name === "..") {
      throw new UsageError(`${flag} has a ".." after ${quote(dirname(path))}, which is not a directory`);
    }
    if (dirname(path) === path) throw error;
    const parent = locate(flag, dirname(path)).path;
    return { path: name === "." ? parent : join(parent, name), error };
  }
}

/**
 * Refuses an `<out>` that is a link, before it is resolved: cleaning up through it would
 * delete files in a directory nobody named. `link/` and `link/.` count as the link.
 */
function refuseLink(out) {
  const trailing = sep === "\\" ? /(?:[\\/]\.?)+$/ : /(?:\/\.?)+$/;
  const stats = lstatSync(out.replace(trailing, "") || out, { throwIfNoEntry: false });
  if (stats?.isSymbolicLink()) {
    throw new Error(`${quote(out)} is a symbolic link; give --out the directory itself`);
  }
}

/** Runs a tool that must succeed. `subject` is what it works on, for the message. */
function runTool(spawn, { command, args, options }, subject) {
  const result = spawn(command, args, {
    encoding: "utf8",
    stdio: ["ignore", "ignore", "pipe"],
    ...options,
  });
  if (result.error?.code === "ENOENT") {
    throw new Error(`cannot run ${command}: install it or add it to PATH`);
  }
  if (result.error) throw result.error;
  if (result.status !== 0) {
    const reason = result.signal ?? `exit ${result.status}`;
    const detail = result.stderr.trim().split(/\s*[\r\n]+\s*/).join("; ").slice(0, 500);
    throw new Error(`${command} failed on ${subject} (${reason}): ${detail}`);
  }
}

/**
 * The version goes into file names, and npm rewrites some spellings (`v1.2.3`, `1.2.3+build`),
 * after which the pins of the main package would match nothing.
 */
function checkVersion(version, source) {
  const number = "(?:0|[1-9]\\d*)";
  const id = `(?:${number}|\\d*[A-Za-z-][0-9A-Za-z-]*)`;
  const semver = new RegExp(`^${number}\\.${number}\\.${number}(?:-${id}(?:\\.${id})*)?$`);
  if (typeof version !== "string" || !semver.test(version)) {
    throw new Error(`${source} is ${quote(version)}, not a version like 1.2.3 or 1.2.3-rc.1`);
  }
  return version;
}

/** The version and the archive of every shipped target, by the rules of release-verify.yml. */
function readPlan(path) {
  let plan;
  try {
    plan = JSON.parse(readFileSync(path, "utf8"));
  } catch (error) {
    throw new Error(`cannot read the plan ${quote(path)}: ${error.message}`);
  }

  const releases = plan?.releases;
  if (!Array.isArray(releases) || releases.length !== 1) {
    const count = Array.isArray(releases) ? releases.length : "no";
    throw new Error(`the plan has ${count} releases; expected exactly one, named ${APP}`);
  }
  const [release] = releases;
  if (release?.app_name !== APP) {
    throw new Error(`the plan releases ${quote(release?.app_name)}; expected ${APP}`);
  }
  const version = checkVersion(release.app_version, "the version in the plan");

  const ids = Array.isArray(release.artifacts) ? release.artifacts : [];
  const archives = new Map();
  for (const artifact of ids.map((id) => plan.artifacts?.[id])) {
    if (artifact?.kind !== "executable-zip") continue;
    const target = artifact.target_triples?.[0];
    if (!Object.hasOwn(targets, target) && !Object.hasOwn(notShipped, target)) {
      throw new Error(
        `the plan builds the target ${quote(target)}, which npm/targets.json does not know; add it to "targets" or "notShipped"`,
      );
    }
    if (archives.has(target)) {
      throw new Error(`the plan has more than one archive for the target ${target}`);
    }
    archives.set(target, artifact);
  }

  const missing = Object.keys(targets).filter((target) => !archives.has(target));
  if (missing.length > 0) {
    throw new Error(
      `the plan has no archive for ${missing.join(", ")}; build it, or move it to "notShipped" in npm/targets.json`,
    );
  }
  return { version, archives };
}

/** True for one path segment: no separator, no drive letter, not `.` or `..`. */
function isPlainName(name) {
  return typeof name === "string" && /^[^/\\:]+$/.test(name) && name !== "." && name !== "..";
}

/** A plan names files in the dist directory; anything that leaves it is refused. */
function checkFileName(name, what) {
  if (!isPlainName(name)) {
    throw new Error(`${what} in the plan is ${quote(name)}, not a plain file name`);
  }
  return name;
}

/** The bytes of an archive, once they match its checksum file. */
function readVerified(dist, artifact) {
  const name = checkFileName(artifact.name, "an archive name");
  const checksum = checkFileName(artifact.checksum, `the checksum file of ${quote(name)}`);
  const bytes = readFileSync(join(dist, name));
  const [want] = readFileSync(join(dist, checksum), "utf8").trim().split(/\s+/);
  if (!/^[0-9a-f]{64}$/i.test(want)) {
    throw new Error(`${quote(checksum)} does not start with a sha256 digest`);
  }
  const got = createHash("sha256").update(bytes).digest("hex");
  if (got !== want.toLowerCase()) {
    throw new Error(
      `${quote(name)} does not match its checksum: sha256 is ${got}, ${quote(checksum)} says ${want}; download the release again`,
    );
  }
  return bytes;
}

/**
 * The regular file at exactly this path below `dir`, or undefined. It compares names itself,
 * because a case-insensitive disk also opens `LOGCRAFT`. A link on the way is not followed:
 * it is the result, with `isLink` set, so that the caller refuses it.
 */
function findMember(dir, [name, ...rest]) {
  const entry = readdirSync(dir, { withFileTypes: true }).find((found) => found.name === name);
  if (!entry) return undefined;
  const path = join(dir, name);
  if (entry.isSymbolicLink()) return { path, isLink: true };
  if (rest.length > 0) return entry.isDirectory() ? findMember(path, rest) : undefined;
  return entry.isFile() ? { path, isLink: false } : undefined;
}

/** The bytes of the executable the plan names, out of a verified archive. */
function extractExecutable(dist, artifact, { spawn }) {
  const archive = readVerified(dist, artifact);
  const name = quote(artifact.name);
  const extension = Object.keys(EXTRACTORS).find((ending) => artifact.name.endsWith(ending));
  if (!extension) {
    throw new Error(`${name} is not a ${Object.keys(EXTRACTORS).join(" or ")} archive`);
  }
  const executables = (Array.isArray(artifact.assets) ? artifact.assets : []).filter(
    (asset) => asset?.kind === "executable",
  );
  if (executables.length !== 1 || typeof executables[0].path !== "string") {
    throw new Error(`the plan must name exactly one executable in ${name}`);
  }
  const [{ path }] = executables;
  const segments = path.split("/");
  if (!segments.every(isPlainName)) {
    throw new Error(
      `the executable of ${name} in the plan is ${quote(path)}, not a plain relative path`,
    );
  }

  const work = mkdtempSync(join(realpathSync.native(tmpdir()), "logcraft-pack-"));
  try {
    // A copy under a fixed name: the bytes that were verified, and no file name that
    // tar or unzip could take for an option, a remote host or a pattern.
    writeFileSync(join(work, `archive${extension}`), archive);
    const files = join(work, "files");
    mkdirSync(files);
    const [command, args] = EXTRACTORS[extension](`../archive${extension}`);
    runTool(spawn, { command, args, options: { cwd: files } }, name);

    const stem = artifact.name.slice(0, -extension.length);
    const member = findMember(files, [stem, ...segments]) ?? findMember(files, segments);
    if (!member || member.isLink) {
      throw new Error(`${name} does not contain the executable ${quote(path)}`);
    }
    return readFileSync(member.path);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

/** The release mode: every platform package gets the executable from its archive. */
function loadRelease(dist, planFile, system) {
  const { version, archives } = readPlan(planFile);
  const binaries = Object.keys(targets).map((target) => [
    target,
    extractExecutable(dist, archives.get(target), system),
  ]);
  return { version, binaries: Object.fromEntries(binaries) };
}

/** The local mode: the given binary for this platform, a placeholder for the others. */
function loadHostBinary(path, version, { platform, arch }) {
  checkVersion(version, "--version");
  const isHost = ({ os, cpu }) => os === platform && cpu === arch;
  if (!Object.values(targets).some(isHost)) {
    throw new Error(`npm/targets.json has no package for ${platform}-${arch}`);
  }
  const binary = readFileSync(path);
  const binaries = Object.entries(targets).map(([target, entry]) => [
    target,
    isHost(entry) ? binary : `placeholder: this local build has no binary for ${target}\n`,
  ]);
  return { version, binaries: Object.fromEntries(binaries) };
}

const SHARED_FIELDS = {
  files: ["bin", "README.md", "LICENSE"],
  license: "MIT",
  repository: {
    type: "git",
    url: "git+https://github.com/mekanics/logcraft.git",
    directory: "npm",
  },
};

/** Writes one package directory. `bin` maps the file names in `bin/` to their content. */
function writePackage(dir, manifest, readme, bin) {
  const write = (path, content, mode) => {
    const file = join(dir, path);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, content);
    chmodSync(file, mode); // the mode option of writeFileSync is subject to the umask
  };
  write("package.json", `${JSON.stringify(manifest, null, 2)}\n`, 0o644);
  write("README.md", readme, 0o644);
  write("LICENSE", readSource("../LICENSE"), 0o644);
  for (const [name, content] of Object.entries(bin)) {
    write(join("bin", name), content, name.endsWith(".json") ? 0o644 : 0o755);
  }
}

/** Writes the package directories. Returns the package names, the main package last. */
function writePackages(packagesDir, { version, binaries }) {
  const platforms = Object.entries(targets);
  for (const [target, { package: name, os, cpu, exe }] of platforms) {
    const description = `The logcraft binary for ${OS_NAMES[os]} ${cpu}. Install ${MAIN} instead.`;
    const manifest = {
      name,
      version,
      description,
      os: [os],
      cpu: [cpu],
      // The static musl build runs on every Linux. It has to say so: pnpm 11.6 and later takes a
      // missing libc from the package name, and skips "-musl" on glibc systems.
      ...(os === "linux" && { libc: ["glibc", "musl"] }),
      preferUnplugged: true,
      ...SHARED_FIELDS,
    };
    writePackage(join(packagesDir, name), manifest, `# ${name}\n\n${description}\n`, {
      [exe]: binaries[target],
    });
  }

  const manifest = {
    name: MAIN,
    version,
    description: "Conflict-free changelog management for teams",
    homepage: "https://mekanics.github.io/logcraft/",
    bin: { [APP]: "bin/logcraft.js", [MAIN]: "bin/logcraft.js" },
    engines: { node: ">=18" },
    optionalDependencies: Object.fromEntries(
      platforms.map(([, platform]) => [platform.package, version]),
    ),
    ...SHARED_FIELDS,
  };
  writePackage(join(packagesDir, MAIN), manifest, readSource("README.md"), {
    "logcraft.js": readSource("launcher/logcraft.js"),
    "targets.json": readSource("targets.json"),
  });
  return [...platforms.map(([, platform]) => platform.package), MAIN];
}

/**
 * Runs `npm pack` on one package directory below `out`. Returns the path of the tarball.
 *
 * On Windows npm is `npm.cmd`, which Node only starts through a shell, and a shell splits
 * and interprets its line. So the line holds no path from outside: the package directory is
 * the working directory, and `out` is written relative to it (`../..`).
 */
function packTarball(out, packageDir, { name, version }, { platform, spawn }) {
  const args = ["pack", "--pack-destination", relative(packageDir, out)];
  const invocation =
    platform === "win32"
      ? // One string, because Node warns on stderr about arguments next to `shell: true`.
        { command: ["npm", ...args].join(" "), args: [], options: { cwd: packageDir, shell: true } }
      : { command: "npm", args, options: { cwd: packageDir } };
  runTool(spawn, invocation, name);
  const tarball = join(out, `${name.replace("@", "").replace("/", "-")}-${version}.tgz`);
  // npm can succeed without writing a file, for example with npm_config_dry_run=true.
  if (!existsSync(tarball)) throw new Error(`npm pack wrote no ${tarball}`);
  return tarball;
}

/** True for what a run writes directly in `<out>`. */
function isOwnOutput(entry) {
  return entry.name === "packages"
    ? entry.isDirectory()
    : entry.isFile() && entry.name.startsWith(`${MAIN}-`) && entry.name.endsWith(".tgz");
}

/** The entries of `<out>`, or none when it does not exist. */
function listOutput(out) {
  const stats = lstatSync(out, { throwIfNoEntry: false });
  if (!stats) return [];
  if (!stats.isDirectory()) throw new Error(`${quote(out)} is not a directory`);
  return readdirSync(out, { withFileTypes: true });
}

/** Refuses an output directory that holds anything a run did not write. Changes nothing. */
function checkOutput(out) {
  const foreign = listOutput(out)
    .filter((entry) => !isOwnOutput(entry))
    .map((entry) => entry.name)
    .sort();
  if (foreign.length > 0) {
    throw new Error(
      `${quote(out)} holds ${quote(foreign[0])}, which this script did not write; give --out a new or empty directory`,
    );
  }
}

/** True when `path` is `dir` or below it. Both are real paths. */
function isInside(path, dir) {
  // Compares files, not names: a mount can give one directory two real paths.
  const identify = (file) => {
    try {
      return statSync(file, { bigint: true });
    } catch {
      return undefined; // does not exist, so it is not `dir`
    }
  };
  const root = identify(dir);
  for (let current = path; ; current = dirname(current)) {
    const stats = identify(current);
    if (stats && stats.dev === root?.dev && stats.ino === root.ino) return true;
    if (dirname(current) === current) return false;
  }
}

/** Refuses inputs inside `<out>`, which the cleanup would delete before they are read. */
function checkInputs(paths, out) {
  const inside = INPUT_FLAGS.find((flag) => paths[flag] && isInside(paths[flag], out));
  if (inside) {
    throw new UsageError(`${inside} is inside --out, which is cleaned before the run; move one of them`);
  }
  if (isInside(realpathSync.native(fileURLToPath(import.meta.url)), out)) {
    throw new UsageError("--out contains this script and is cleaned before the run; give another directory");
  }
}

/** Removes the output of a run, this one or an earlier one. Links are unlinked, not followed. */
function removeOutput(out) {
  const own = listOutput(out).filter(isOwnOutput);
  // Tarballs first: if removing `packages/` fails, there is still nothing left to publish.
  own.sort((a, b) => Number(a.isDirectory()) - Number(b.isDirectory()));
  for (const { name } of own) rmSync(join(out, name), { recursive: true });
}

const THIS_SYSTEM = { platform: process.platform, arch: process.arch, spawn: spawnSync };

/**
 * Packs everything for the given command line. Returns the lines for stdout, throws when it
 * refuses. `system` is the machine it runs on: tests pass another platform and spawn function.
 */
export function pack(argv, system = THIS_SYSTEM) {
  const flags = parseFlags(argv);
  // From here on only real paths: `flags` still holds the text of the command line.
  const out = locate("--out", flags["--out"]).path;
  const paths = {};
  const errors = [];
  for (const flag of INPUT_FLAGS.filter((name) => flags[name])) {
    const { path, error } = locate(flag, flags[flag]);
    paths[flag] = path;
    if (error) errors.push(`cannot read ${flag} ${quote(flags[flag])}: ${error.message}`);
  }
  refuseLink(flags["--out"]);
  checkOutput(out);
  checkInputs(paths, out);
  mkdirSync(out, { recursive: true });
  removeOutput(out);
  try {
    if (errors.length > 0) throw new Error(errors[0]);
    const release = paths["--dist"]
      ? loadRelease(paths["--dist"], paths["--plan"], system)
      : loadHostBinary(paths["--host-binary"], flags["--version"], system);
    const packagesDir = join(out, "packages");
    const names = writePackages(packagesDir, release);
    return names.map((name) => {
      const { version } = release;
      const tarball = packTarball(out, join(packagesDir, name), { name, version }, system);
      return `packed ${name}@${version} ${tarball}`;
    });
  } catch (error) {
    try {
      removeOutput(out);
    } catch (cleanup) {
      error.message += `; also cannot clean up ${out}: ${cleanup.message}`;
    }
    throw error;
  }
}

function run(args) {
  // A signal must not end the run between two tarballs. The one npm gets from Ctrl-C makes
  // npm fail, which cleans up; one that only reaches this process lets the run finish.
  for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) process.on(signal, () => {});
  try {
    for (const line of pack(args)) console.log(oneLine(line));
    return 0;
  } catch (error) {
    console.error(oneLine(`pack.mjs: ${error.message}`));
    return error instanceof UsageError ? 2 : 1;
  }
}

const script = process.argv[1];
if (script && import.meta.url === pathToFileURL(realpathSync(script)).href) {
  process.exitCode = run(process.argv.slice(2));
}
