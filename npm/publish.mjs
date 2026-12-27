// Publishes a release to npm: the platform packages first, the main package last.
//
//   node npm/publish.mjs --dir <tarballs> --tag latest|next [--registry <url>]
//
// The main package is the commit point: until it is published, users still get the
// previous version, whole. Running the same command again after a failure is safe,
// because packages already on the registry are skipped.
//
// What it prints is an allow-list, because npm's output, a registry URL and a manifest can
// all hold credentials: text written in this file, package names of targets.json, versions
// that isVersion() accepts, local paths, npm's exit status and its error codes. Any other
// value stays out of every message.

import { spawnSync } from "node:child_process";
import {
  closeSync,
  existsSync,
  mkdtempSync,
  openSync,
  readdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  statSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const { main, targets } = JSON.parse(
  readFileSync(new URL("./targets.json", import.meta.url), "utf8"),
);
const PUBLISH_ORDER = [...Object.values(targets).map((target) => target.package), main];

const USAGE = "Usage: node npm/publish.mjs --dir <tarballs> --tag latest|next [--registry <url>]";
const PUBLIC_REGISTRY = "https://registry.npmjs.org";
const NOTHING_PUBLISHED = "Nothing was published.";
const RUN_AGAIN =
  "Fix the cause and run the same command again: packages already published are skipped.";

// Semantic Versioning without build metadata, which npm drops from a version.
const NUMBER = "(?:0|[1-9][0-9]*)";
const IDENTIFIER = `(?:${NUMBER}|[0-9]*[A-Za-z-][0-9A-Za-z-]*)`;
const VERSION = new RegExp(
  `^${NUMBER}\\.${NUMBER}\\.${NUMBER}(?<prerelease>-${IDENTIFIER}(?:\\.${IDENTIFIER})*)?$`,
);

// Control and format characters, and the line and paragraph separators.
const CONTROL = /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/u;

/** A failure with a message for the user, made of allowed parts only, and an exit code. */
class PublishError extends Error {
  constructor(message, exitCode = 1) {
    super(message);
    this.exitCode = exitCode;
  }
}

/** The dist-tag a version belongs under: `next` for a prerelease, else `latest`. */
export function distTagFor(version) {
  if (!isVersion(version)) {
    throw new Error("This is not a version npm can publish, such as 1.0.0 or 1.0.0-rc.1");
  }
  return VERSION.exec(version).groups.prerelease ? "next" : "latest";
}

/** Semantic Versioning with the limits of npm: 256 characters, and numbers that are exact. */
function isVersion(text) {
  const numbers = VERSION.test(text) && text.split("-")[0].split(".").map(Number);
  return Boolean(numbers) && text.length <= 256 && numbers.every(Number.isSafeInteger);
}

/**
 * Publishes the seven tarballs of `dir` under the dist-tag `tag`. Prints one line per
 * package, and one line on stderr when it stops.
 *
 * Returns the exit code: 0 when every package is on the registry, 1 at the first
 * failure, 2 when an option is missing or wrong.
 *
 * `run` runs one npm command; a lookup also gives it the environment to use, as `env` in a
 * third argument. The default one starts npm with `spawn`, in the way that
 * `platform` and the Node at `execPath` need.
 */
export function publish({
  dir,
  tag,
  registry,
  spawn = spawnSync,
  platform = process.platform,
  execPath = process.execPath,
  run = npmRunner({ spawn, platform, execPath }),
}) {
  try {
    checkOptions({ dir, tag, registry });
    // Every tarball and command is checked before the first package is published.
    const release = readRelease(dir, tag).map(({ name, version, tarball }) => ({
      id: `${name}@${version}`,
      name,
      version,
      publishArgs: ["publish", tarball, "--access", "public", "--tag", tag, ...registryArgs(registry)],
    }));
    for (const { publishArgs } of release) spawnPlan("npm", publishArgs, { platform, execPath });

    // The registry is asked about every package first: one unclear answer publishes nothing.
    const published = new Set(
      release.filter((entry) => isPublished(run, entry, registry)).map(({ id }) => id),
    );

    for (const { id, publishArgs } of release) {
      if (published.has(id)) {
        print("log", `${id}: already published, skipping`);
        continue;
      }
      const result = run("npm", publishArgs);
      if (result.status !== 0 || result.signal) {
        throw new PublishError(`${id}: npm publish failed: ${describeFailure(result, "npm keeps it in the _logs folder of its cache")} ${RUN_AGAIN}`);
      }
      print("log", `${id}: published under ${tag}`);
    }
    return 0;
  } catch (error) {
    if (!(error instanceof PublishError)) throw error;
    print("error", `publish: ${error.message}`);
    return error.exitCode;
  }
}

function registryArgs(registry) {
  return registry === undefined ? [] : ["--registry", registry];
}

function checkOptions({ dir, tag, registry }) {
  const missing = Object.entries({ "--dir": dir, "--tag": tag })
    .filter(([, value]) => !value)
    .map(([flag]) => flag);
  if (missing.length > 0) {
    throw new PublishError(`missing ${missing.join(", ")}. ${USAGE}`, 2);
  }
  if (/^[a-z][a-z0-9+.-]*:\/\//i.test(dir)) {
    throw new PublishError(`--dir must be a local directory, not a URL. ${USAGE}`, 2);
  }
  if (tag !== "latest" && tag !== "next") {
    throw new PublishError(`--tag must be latest or next. ${USAGE}`, 2);
  }
  // npm ignores a registry it cannot parse and would publish to the public one instead.
  if (registry !== undefined && !isHttpUrl(registry)) {
    throw new PublishError(
      `--registry must be a full URL such as http://localhost:4873. ${USAGE}`,
      2,
    );
  }
}

function isHttpUrl(text) {
  if (!URL.canParse(text) || CONTROL.test(text)) return false;
  return ["http:", "https:"].includes(new URL(text).protocol);
}

/** Returns `{ name, version, tarball }` of each package of the release, in publish order. */
function readRelease(dir, tag) {
  const packages = new Map();
  const { location, files } = listTarballs(dir);
  for (const file of files) {
    const tarball = join(location, file);
    const shown = shownPath(dir, file);
    const manifest = readManifest(tarball, shown);
    const { name, version } = manifest;
    if (!PUBLISH_ORDER.includes(name)) {
      throw new PublishError(
        `${shown} holds a package that npm/targets.json does not list. Remove it. ${NOTHING_PUBLISHED}`,
      );
    }
    const refusal = overrideIn(manifest) ?? refusalOfNpm(manifest);
    if (refusal) {
      throw new PublishError(
        `${shown} (${name}): ${refusal}. Change its package.json and pack it again. ${NOTHING_PUBLISHED}`,
      );
    }
    if (packages.has(name)) {
      throw new PublishError(
        `${packages.get(name).file} and ${file} both hold ${name}. Keep one of them in ${dir}. ${NOTHING_PUBLISHED}`,
      );
    }
    packages.set(name, { name, version, file, tarball });
  }

  const missing = PUBLISH_ORDER.filter((name) => !packages.has(name));
  if (missing.length > 0) {
    throw new PublishError(
      `${dir} has no .tgz file for ${missing.join(", ")}. A release needs all ${PUBLISH_ORDER.length} packages. ${NOTHING_PUBLISHED}`,
    );
  }

  const release = PUBLISH_ORDER.map((name) => packages.get(name));
  const { version } = packages.get(main);
  const other = release.find((entry) => entry.version !== version);
  if (other) {
    throw new PublishError(
      `${main} has version ${version} but ${other.name} has ${other.version}. Pack all packages from one release. ${NOTHING_PUBLISHED}`,
    );
  }
  checkDistTag(version, tag);
  return release;
}

function checkDistTag(version, tag) {
  if (tag === "latest" && distTagFor(version) === "next") {
    throw new PublishError(
      `${version} is a prerelease, and under latest everyone would install it. Use --tag next. ${NOTHING_PUBLISHED}`,
    );
  }
}

/**
 * The names of the tarballs in `dir`, and its `location`: the real path, resolved by the file
 * system. In `link/..` that follows the link first; `join`, `resolve` and plain `realpathSync`
 * would drop `link/..` as text and name another directory, so tarballs are only opened and
 * published from `location`. It is absolute: npm can read a relative path as a package name.
 */
function listTarballs(dir) {
  try {
    statSync(dir); // stricter than realpath, which accepts `file/..` on macOS
    const location = realpathSync.native(dir);
    return { location, files: readdirSync(location).filter((file) => file.endsWith(".tgz")).sort() };
  } catch (error) {
    const reason =
      { ENOENT: "it does not exist", ENOTDIR: "it is not a directory" }[error.code] ??
      "check its permissions";
    throw new PublishError(`cannot read the directory ${dir}: ${reason}. ${NOTHING_PUBLISHED}`);
  }
}

/** The path of `file` for a message, in the words of `--dir`; `join` would drop `link/..`. */
function shownPath(dir, file) {
  return dir.split(/[\\/]/).includes("..") ? `${dir}${sep}${file}` : join(dir, file);
}

/** The manifest in a tarball, with a name and a version npm can publish. Messages say `shown`. */
function readManifest(tarball, shown) {
  const fail = (reason) =>
    new PublishError(
      `${shown}: cannot read package/package.json: ${reason}. Pack it again. ${NOTHING_PUBLISHED}`,
    );

  const { status, stdout, error } = untarManifest(tarball);
  if (error) throw fail("the file cannot be opened, or tar cannot be started");
  if (status !== 0) throw fail("tar finds no such file in it, or it is not a .tgz archive");

  let manifest;
  try {
    manifest = JSON.parse(stdout);
  } catch {
    throw fail("it is not valid JSON");
  }
  const { name, version } = manifest ?? {};
  if (typeof name !== "string" || typeof version !== "string") {
    throw fail("it has no name or no version");
  }
  if (!isVersion(version)) {
    throw fail("its version is not one npm can publish, such as 1.0.0 or 1.0.0-rc.1");
  }
  return manifest;
}

/**
 * The field of a manifest that decides how it is published, if there is one. npm takes it
 * over its own settings and in part over the command line, and refuses some values only when
 * it publishes. The packer writes neither field.
 */
function overrideIn(manifest) {
  const field = ["tag", "publishConfig"].find((name) => Object.hasOwn(manifest, name));
  return field && `it sets "${field}", but only the command line may decide how it is published`;
}

/** Why `npm publish` would refuse this manifest, if it would. */
function refusalOfNpm({ private: isPrivate, main: entry, readme }) {
  if (isPrivate) return 'it is marked "private", which npm refuses to publish';
  if (entry && typeof entry !== "string") return '"main" must be a string';
  if (readme && typeof readme !== "string") return '"readme" must be a string';
  return undefined;
}

/**
 * Runs `tar` with the tarball as its standard input: GNU tar, which Git for Windows puts on
 * the PATH, reads the `C:` of a path as the name of a remote host.
 */
function untarManifest(tarball) {
  let file;
  try {
    file = openSync(tarball, "r");
    return spawnSync("tar", ["-xzOf", "-", "package/package.json"], {
      encoding: "utf8",
      stdio: [file, "pipe", "pipe"],
    });
  } catch (error) {
    return { error };
  } finally {
    if (file !== undefined) closeSync(file);
  }
}

/**
 * Asks the registry. Only two answers are clear: success with exactly the version, and
 * failure with nothing but an E404 report. Throws on any other one.
 */
function isPublished(run, { id, name, version }, registry) {
  const args = ["view", id, "version", ...registryArgs(registry)];
  const result = withLogsDir((logsDir) => run("npm", args, { env: lookupEnv(process.env, logsDir) }));
  const { status, signal, stdout, stderr } = result;
  if (Number.isInteger(status) && !signal) {
    if (status === 0 && stderr === "" && stdout.replace(/\r?\n$/, "") === version) return true;
    const known = { id, name, version, registry };
    if (status !== 0 && stdout === "" && isNotFoundReport(npmLines(stderr), known)) return false;
  }
  const problem =
    status === 0
      ? "npm view did not answer with the version."
      : `npm view failed: ${describeFailure(result, `run npm view ${id} version with the same registry to see it`)}`;
  const hint =
    registry === undefined ? " If npm is set to another registry, name it with --registry." : "";
  throw new PublishError(
    `${id}: ${problem} Cannot tell whether it is already published.${hint} ${NOTHING_PUBLISHED} ${RUN_AGAIN}`,
  );
}

/**
 * Calls `use` with a new, empty folder for npm's log, and removes the folder afterwards. npm
 * writes no log there, but it deletes the older logs of its log folder, which by default is
 * the one of the user.
 */
function withLogsDir(use) {
  let dir;
  try {
    // An absolute path, because TMPDIR may be a relative one.
    dir = mkdtempSync(resolve(tmpdir(), "logcraft-npm-logs-"));
  } catch {
    throw new PublishError(
      `cannot create a folder for npm's log in the temporary directory of the system. Check that TMPDIR (TEMP on Windows) names one that can be written to. ${NOTHING_PUBLISHED}`,
    );
  }
  try {
    return use(dir);
  } finally {
    try {
      rmSync(dir, { recursive: true, force: true, maxRetries: 3 });
    } catch {
      // A folder left behind in the temporary directory is no reason to stop.
    }
  }
}

/**
 * Whether `lines` are npm's report that a package or a version does not exist. Every line
 * must equal one that is built here, from the fixed text of npm 10 to 12 and from values
 * this script knows. None holds a path: npm hides parts of the paths it writes.
 */
function isNotFoundReport(lines, { id, name, version, registry }) {
  const request = `404 Not Found - GET ${writtenByNpm(registry ?? PUBLIC_REGISTRY)}/${name.replace("/", "%2f")}`;
  const texts = [
    // The package does not exist, in the words of npmjs.com, of Verdaccio, and of neither.
    `${request} - Not found`,
    `${request} - no such package available`,
    request,
    // The package exists, without this version.
    `404 No match found for version ${version}`,
    `404  '${id}' is not in this registry.`,
    `404  The requested resource '${id}' could not be found or you do not have permission to access it.`,
    "404 Note that you can also install from a",
    "404 tarball, folder, http url, or git url.",
  ];
  const [first, ...rest] = lines;
  const matches = (prefix, separator) => {
    const known = new Set([
      "",
      `${prefix} ${separator}`,
      ...texts.map((text) => `${prefix} ${text}`),
      `${prefix} Log files were not written due to the config logs-max=0`,
    ]);
    return first === `${prefix} code E404` && rest.every((line) => known.has(line));
  };
  // npm 10.0 to 10.5 begin a line in another way, and end an empty one with a space.
  return matches("npm error", "404") || matches("npm ERR!", "404 ");
}

/** A registry address as npm writes it: normalised, without a last slash, the password hidden. */
function writtenByNpm(registry) {
  const url = new URL(registry);
  if (url.password) url.password = "***";
  return url.href.replace(/\/+$/, "");
}

/** npm's stderr, one element per line npm wrote. */
function npmLines(stderr) {
  return stderr.split(/\r?\n/);
}

/**
 * What is known about a failed npm: its exit status and error codes, never its own words.
 * `whereToLook` tells how to find those.
 */
function describeFailure({ status, signal, stderr, notStarted, shown }, whereToLook) {
  if (notStarted) return `${notStarted}.`;
  const ended =
    Number.isInteger(status) && !signal ? `exit status ${status}` : "it was stopped before it ended";
  const codes = new Set(
    npmLines(stderr).flatMap((line) => /^npm (?:error|ERR!) code (E[A-Z0-9_]{2,30})$/.exec(line)?.[1] ?? []),
  );
  const named = codes.size > 0 ? `, error code ${[...codes].join(", ")}` : "";
  const output = shown
    ? "What npm said is above."
    : `What npm said is not shown, because it may hold credentials; ${whereToLook}.`;
  return `${ended}${named}. ${output}`;
}

/**
 * What to spawn for an npm command: `{ command, args, shell }`.
 *
 * On Windows npm is `npm.cmd`, which Node only starts through a shell. The script behind it
 * ships beside Node there and needs none, so no argument has to be quoted. Without that
 * script, the arguments are part of one command line, because Node joins an array without
 * quoting it.
 */
function spawnPlan(command, args, { platform, execPath }) {
  if (platform !== "win32") return { command, args, shell: false };
  const npmCli = join(dirname(execPath), "node_modules", "npm", "bin", "npm-cli.js");
  if (existsSync(npmCli)) return { command: execPath, args: [npmCli, ...args], shell: false };
  return { command: [command, ...args.map(quoteForCmd)].join(" "), args: [], shell: true };
}

/**
 * Between double quotes, cmd.exe leaves everything alone but a quote, `%`, a line break and,
 * where delayed expansion is on, `!`. All control and format characters are refused with them.
 */
function quoteForCmd(argument) {
  if (/["%!]/.test(argument) || CONTROL.test(argument)) {
    const name = isHttpUrl(argument) ? "the value of --registry" : argument;
    throw new PublishError(
      `cannot pass ${name} to npm on Windows, where the shell gives a meaning to quotes, %, ! and invisible characters. Use a directory and a registry URL without them.`,
    );
  }
  // The program reads \" as a quote inside the argument, so a last backslash is doubled.
  return `"${argument.replace(/\\+$/, "$&$&")}"`;
}

/**
 * The environment of a lookup, with the npm settings that decide how it is reported. With
 * `logs_max` at 0 npm writes no log file, so its report holds no path of one.
 */
function lookupEnv(env, logsDir) {
  const settings = {
    npm_config_color: "false",
    npm_config_heading: "npm",
    npm_config_json: "false",
    npm_config_loglevel: "error",
    npm_config_logs_dir: logsDir,
    npm_config_logs_max: "0",
    npm_config_update_notifier: "false",
  };
  // npm reads a setting in any letter case, with `-` or `_`.
  const others = Object.entries(env).filter(
    ([name]) => !(name.toLowerCase().replaceAll("-", "_") in settings),
  );
  return { ...Object.fromEntries(others), ...settings, NODE_NO_WARNINGS: "1" };
}

/**
 * Runs npm. In a terminal, `npm publish` gets it, so that npm can ask for a one-time
 * password; what npm writes there goes to the person at the keyboard, not through here.
 */
function npmRunner({ spawn, platform, execPath }) {
  return (command, args, { env = process.env } = {}) => {
    const shown = args[0] === "publish" && Boolean(process.stdin.isTTY && process.stderr.isTTY);
    const plan = spawnPlan(command, args, { platform, execPath });
    let result;
    try {
      result = spawn(plan.command, plan.args, {
        shell: plan.shell,
        env,
        encoding: "utf8",
        maxBuffer: Infinity,
        stdio: shown ? "inherit" : ["ignore", "pipe", "pipe"],
      });
    } catch (error) {
      // Node refuses some arguments with an error that quotes them.
      result = { error };
    }
    const { status = null, signal, stdout, stderr, error } = result;
    return {
      status: error ? null : status,
      signal,
      stdout: stdout ?? "",
      stderr: stderr ?? "",
      shown,
      notStarted: error && (error.code === "ENOENT" ? "npm was not found on the PATH" : "npm could not be started"),
    };
  };
}

/** Prints one line: control characters and line breaks in a path are shown escaped. */
function print(method, text) {
  const escape = (char) => `\\u${char.codePointAt(0).toString(16).padStart(4, "0")}`;
  console[method](text.replace(new RegExp(CONTROL, "gu"), escape));
}

function cli() {
  let values;
  try {
    ({ values } = parseArgs({
      options: {
        dir: { type: "string" },
        tag: { type: "string" },
        registry: { type: "string" },
      },
    }));
  } catch (error) {
    // The text of the error quotes the argument. Only the name of a known flag is taken from it.
    const flag = /^Option '(--(?:dir|tag|registry))\b/.exec(error.message)?.[1];
    const known = error.code === "ERR_PARSE_ARGS_INVALID_OPTION_VALUE" && flag;
    const reason = known ? `${flag} has no value` : "there is an argument it does not know";
    print("error", `publish: ${reason}. ${USAGE}`);
    return 2;
  }
  return publish(values);
}

// `node -e` puts its first argument here, which need not be a file.
const script = process.argv[1];
if (script && existsSync(script) && realpathSync(script) === fileURLToPath(import.meta.url)) {
  process.exitCode = cli();
}
