// Publishes a release to npm: the platform packages first, the main package last.
//
//   node npm/publish.mjs --dir <tarballs> --tag latest|next [--registry <url>]
//
// The main package is the commit point: until it is published, users still get the
// previous version, whole. Running the same command again after a failure is safe,
// because packages already on the registry are skipped.

import { spawnSync } from "node:child_process";
import { closeSync, existsSync, openSync, readdirSync, readFileSync, realpathSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs, stripVTControlCharacters } from "node:util";

const { main, targets } = JSON.parse(
  readFileSync(new URL("./targets.json", import.meta.url), "utf8"),
);
const PUBLISH_ORDER = [...Object.values(targets).map((target) => target.package), main];

const USAGE = "Usage: node npm/publish.mjs --dir <tarballs> --tag latest|next [--registry <url>]";
const NOTHING_PUBLISHED = "Nothing was published.";
const RUN_AGAIN =
  "Fix the cause and run the same command again: packages already published are skipped.";

// Semantic Versioning without build metadata, which npm drops from a version.
const NUMBER = "(?:0|[1-9][0-9]*)";
const IDENTIFIER = `(?:${NUMBER}|[0-9]*[A-Za-z-][0-9A-Za-z-]*)`;
const VERSION = new RegExp(
  `^${NUMBER}\\.${NUMBER}\\.${NUMBER}(?<prerelease>-${IDENTIFIER}(?:\\.${IDENTIFIER})*)?$`,
);

/** A failure with a message for the user and the exit code that goes with it. */
class PublishError extends Error {
  constructor(message, exitCode = 1) {
    super(message);
    this.exitCode = exitCode;
  }
}

/** The dist-tag a version belongs under: `next` for a prerelease, else `latest`. */
export function distTagFor(version) {
  const match = VERSION.exec(version);
  if (!match) {
    throw new Error(oneLine(`"${version}" is not a version npm can publish, such as 1.0.0 or 1.0.0-rc.1`));
  }
  return match.groups.prerelease ? "next" : "latest";
}

/**
 * Publishes the seven tarballs of `dir` under the dist-tag `tag`. Prints one line per
 * package, and one line on stderr when it stops.
 *
 * Returns the exit code: 0 when every package is on the registry, 1 at the first
 * failure, 2 when an option is missing or wrong.
 *
 * `run` runs one npm command. The default one starts npm with `spawn`, in the way that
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
    const registryArgs = registry === undefined ? [] : ["--registry", registry];
    // Every tarball and command is checked before the first package is published.
    const release = readRelease(dir, tag).map(({ name, version, tarball }) => ({
      id: `${name}@${version}`,
      name,
      version,
      publishArgs: ["publish", tarball, "--access", "public", "--tag", tag, ...registryArgs],
    }));
    for (const { publishArgs } of release) spawnPlan("npm", publishArgs, { platform, execPath });

    // The registry is asked about every package first: one unclear answer publishes nothing.
    const published = new Set(
      release.filter((entry) => isPublished(run, entry, registryArgs)).map(({ id }) => id),
    );

    for (const { id, publishArgs } of release) {
      if (published.has(id)) {
        print("log", `${id}: already published, skipping`);
        continue;
      }
      const result = run("npm", publishArgs);
      if (result.status !== 0) {
        throw new PublishError(`${id}: npm publish failed: ${npmReason(result)}. ${RUN_AGAIN}`);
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

function checkOptions({ dir, tag, registry }) {
  const missing = Object.entries({ "--dir": dir, "--tag": tag })
    .filter(([, value]) => !value)
    .map(([flag]) => flag);
  if (missing.length > 0) {
    throw new PublishError(`missing ${missing.join(", ")}. ${USAGE}`, 2);
  }
  if (tag !== "latest" && tag !== "next") {
    throw new PublishError(`--tag must be latest or next, not "${tag}". ${USAGE}`, 2);
  }
  // npm ignores a registry it cannot parse and would publish to the public one instead.
  if (registry !== undefined && !isHttpUrl(registry)) {
    throw new PublishError(
      `--registry must be a full URL such as http://localhost:4873. ${USAGE}`,
      2,
    );
  }
}

/** The value is never printed: a password in it need not follow the rules of a URL. */
function isHttpUrl(text) {
  if (!URL.canParse(text) || /[\u0000-\u001f\u007f]/.test(text)) return false;
  return ["http:", "https:"].includes(new URL(text).protocol);
}

/** Returns `{ name, version, tarball }` of each package of the release, in publish order. */
function readRelease(dir, tag) {
  const packages = new Map();
  for (const file of listTarballs(dir)) {
    const { name, version } = readManifest(join(dir, file));
    if (!PUBLISH_ORDER.includes(name)) {
      throw new PublishError(
        `${file} holds the package "${name}", which npm/targets.json does not list. Remove it from ${dir}. ${NOTHING_PUBLISHED}`,
      );
    }
    if (packages.has(name)) {
      throw new PublishError(
        `${packages.get(name).file} and ${file} both hold ${name}. Keep one of them in ${dir}. ${NOTHING_PUBLISHED}`,
      );
    }
    // An absolute path: npm can read a relative one as the name of a package.
    packages.set(name, { name, version, file, tarball: resolve(dir, file) });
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
      `${main} has version "${version}" but ${other.name} has "${other.version}". Pack all packages from one release. ${NOTHING_PUBLISHED}`,
    );
  }
  checkDistTag(version, tag);
  return release;
}

function checkDistTag(version, tag) {
  let expected;
  try {
    expected = distTagFor(version);
  } catch (error) {
    throw new PublishError(`${error.message}. ${NOTHING_PUBLISHED}`);
  }
  if (tag === "latest" && expected === "next") {
    throw new PublishError(
      `${version} is a prerelease, and under latest everyone would install it. Use --tag next. ${NOTHING_PUBLISHED}`,
    );
  }
}

function listTarballs(dir) {
  try {
    return readdirSync(dir).filter((file) => file.endsWith(".tgz")).sort();
  } catch (error) {
    throw new PublishError(`cannot read the directory ${dir}: ${error.message}. ${NOTHING_PUBLISHED}`);
  }
}

/** The name and version a tarball declares, whatever its file is called. */
function readManifest(tarball) {
  const fail = (reason) =>
    new PublishError(
      `${tarball}: cannot read package/package.json: ${reason}. Pack it again. ${NOTHING_PUBLISHED}`,
    );

  const { status, stdout, stderr, error } = untarManifest(tarball);
  if (error) throw fail(error.message);
  if (status !== 0) throw fail(joinLines(stderr) || `tar exited with status ${status}`);

  let manifest;
  try {
    manifest = JSON.parse(stdout);
  } catch (cause) {
    throw fail(cause.message);
  }
  const { name, version } = manifest ?? {};
  if (typeof name !== "string" || typeof version !== "string") {
    throw fail("it has no name or no version");
  }
  return { name, version };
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
function isPublished(run, { id, name, version }, registryArgs) {
  const result = run("npm", ["view", id, "version", ...registryArgs]);
  const { status, signal, stdout, stderr } = result;
  const finished = Number.isInteger(status) && !signal;
  if (finished && status === 0 && stderr.trim() === "" && stdout.replace(/\r?\n$/, "") === version) {
    return true;
  }
  if (finished && status !== 0 && stdout.trim() === "" && isNotFoundReport(stderr, { id, name, version })) {
    return false;
  }
  const problem =
    status === 0 ? "npm view did not answer with the version" : `npm view failed: ${npmReason(result)}`;
  throw new PublishError(
    `${id}: ${problem}. Cannot tell whether it is already published. ${NOTHING_PUBLISHED} ${RUN_AGAIN}`,
  );
}

/**
 * Whether every line is one that npm 10 to 12 write when a package or a version does not
 * exist. A line this function does not know makes the report unclear, whatever it says.
 */
function isNotFoundReport(stderr, { id, name, version }) {
  const known = new Set([
    "404",
    "404 Not Found",
    `404 No match found for version ${version}`,
    `404  '${id}' is not in this registry.`,
    `404  The requested resource '${id}' could not be found or you do not have permission to access it.`,
    "404 Note that you can also install from a",
    "404 tarball, folder, http url, or git url.",
    "Log files were not written due to the config logs-max=0",
    "You can rerun the command with `--loglevel=verbose` to see the logs in your terminal",
  ]);
  const [first, ...rest] = npmLines(stderr).filter((line) => line !== "");
  return (
    /^npm (?:error|ERR!) code E404$/.test(first) &&
    rest.every((line) => {
      // `.` matches no line break of any kind, so nothing can hide behind one.
      const text = /^npm (?:error|ERR!) (.*?) ?$/.exec(line)?.[1];
      return text !== undefined && (known.has(text) || isNotFoundRequest(text, name) || isLogFileLine(text));
    })
  );
}

/** `404 Not Found - GET <url of the package> - <reason>`, with the reasons of npmjs.com and Verdaccio. */
function isNotFoundRequest(text, name) {
  const url = /^404 Not Found - GET (https?:\/\/[^\s"'?#]+)(?: - (?:[Nn]ot[ _]found|no such package available))?$/.exec(text)?.[1];
  return url !== undefined && url.replace(/%2f/i, "/").endsWith(`/${name}`);
}

/** Where npm wrote its log. The path is the user's own, but it must not read like an error code. */
function isLogFileLine(text) {
  const path =
    /^A complete log of this run can be found in: ((?:[A-Za-z]:)?[\\/][^:"=]*)[0-9T_-]+Z-debug-[0-9]+\.log$/.exec(text)?.[1] ??
    /^Log files were not written due to an error writing to the directory: ((?:[A-Za-z]:)?[\\/][^:"=]*)$/.exec(text)?.[1];
  return path !== undefined && !/\b(?:code|errno)\s/i.test(path);
}

/** npm's stderr, one element per line npm wrote. */
function npmLines(stderr) {
  return stderr.split(/\r?\n/);
}

/** What npm said went wrong, without its notices and stack traces. */
function npmReason({ status, stderr }) {
  const lines = npmLines(stderr);
  const errors = lines
    .filter((line) => /^npm (?:error|ERR!)/.test(line))
    .map((line) => line.replace(/^npm (?:error|ERR!) ?/, ""))
    .filter((line) => !/^\s+at /.test(line));
  return joinLines((errors.length > 0 ? errors : lines).join("\n")) || `npm ended with status ${status}`;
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
 * where delayed expansion is on, `!`.
 */
function quoteForCmd(argument) {
  if (/["%!\u0000-\u001f]/.test(argument)) {
    const name = isHttpUrl(argument) ? "the value of --registry" : `"${argument}"`;
    throw new PublishError(
      `cannot pass ${name} to npm on Windows, where the shell gives a meaning to quotes, %, ! and control characters. Use a directory and a registry URL without them.`,
    );
  }
  // The program reads \" as a quote inside the argument, so a last backslash is doubled.
  return `"${argument.replace(/\\+$/, "$&$&")}"`;
}

// npm settings that change how a lookup is reported. isPublished() knows only one form.
const LOOKUP_SETTINGS = {
  npm_config_color: "false",
  npm_config_heading: "npm",
  npm_config_json: "false",
  npm_config_loglevel: "error",
  npm_config_update_notifier: "false",
};

/** The environment of a lookup. npm reads a setting in any letter case, with `-` or `_`. */
function lookupEnv(env) {
  const others = Object.entries(env).filter(
    ([name]) => !(name.toLowerCase().replaceAll("-", "_") in LOOKUP_SETTINGS),
  );
  return { ...Object.fromEntries(others), ...LOOKUP_SETTINGS, NODE_NO_WARNINGS: "1" };
}

/** Runs npm. In a terminal, `npm publish` gets it, so that npm can ask for a one-time password. */
function npmRunner({ spawn, platform, execPath }) {
  return (command, args) => {
    const interactive = args[0] === "publish" && process.stdin.isTTY && process.stdout.isTTY;
    const plan = spawnPlan(command, args, { platform, execPath });
    const env = args[0] === "view" ? lookupEnv(process.env) : process.env;
    const { status, signal, stdout, stderr, error } = spawn(plan.command, plan.args, {
      shell: plan.shell,
      env,
      encoding: "utf8",
      maxBuffer: Infinity,
      stdio: interactive ? "inherit" : ["ignore", "pipe", "pipe"],
    });
    const failure = error
      ? `cannot run ${command}: ${error.message}`
      : signal && `killed by ${signal}`;
    return {
      status: error ? null : status,
      stdout: stdout ?? "",
      stderr: [stderr, failure].filter(Boolean).join("\n"),
    };
  };
}

/** Joins the lines of a message that is known to have several. */
function joinLines(text) {
  return text
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean)
    .join("; ")
    .replace(/\.$/, "");
}

/** Prints one line. Everything this script prints goes through here. */
function print(method, text) {
  console[method](oneLine(redact(text)));
}

// What credentials look like in a URL, a header, an .npmrc line or an environment variable.
const CREDENTIALS = [
  // `user:password@` or `token@` in a URL. Else a colon that starts no port starts a
  // password with a slash in it. Any other `@` after a slash is part of the path.
  [/(:\/\/)(?:[^\s/]*|[^\s/[]*:(?![0-9]+(?:[/?#'"\s]|$))\S*)@/g, "$1***@"],
  [/npm_(?!(?:config|package|lifecycle)_)[A-Za-z0-9_-]+/gi, "npm_***"],
  // A JSON Web Token, such as the OIDC token of a CI job.
  [/eyJ[\w-]+\.[\w-]+\.[\w-]*/g, "***"],
  [/((?:_auth|token|password)\w{0,20}["']?\s{0,5}[=:]\s{0,5})(?:"[^"]*"|'[^']*'|\S+)/gi, "$1***"],
  [/\b((?:bearer|basic)[\s:=]+)[^\s"',]+/gi, "$1***"],
  [/(authorization["']?\s{0,5}[=:]\s{0,5}["']?)(?:(?:bearer|basic)\s+)?[^\s"',]+/gi, "$1***"],
];

function redact(text) {
  return CREDENTIALS.reduce((result, [pattern, shown]) => result.replace(pattern, shown), text);
}

/** Shows control characters and line breaks escaped, so that no value can start a new line. */
function oneLine(text) {
  const escape = (char) => `\\u${char.charCodeAt(0).toString(16).padStart(4, "0")}`;
  return text.replace(/[\u0000-\u001f\u007f-\u009f\u2028\u2029]/g, escape);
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
    // The text of this error quotes the argument, which can be a misplaced registry.
    const unexpected = error.code === "ERR_PARSE_ARGS_UNEXPECTED_POSITIONAL";
    const reason = unexpected ? "found a value without a flag before it" : joinLines(error.message);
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
