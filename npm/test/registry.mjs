// What the end-to-end scripts share: a local npm registry, and the sandbox they work in.
//
// The sandbox is one temporary directory. Every command gets its home, its temporary
// directory and its npm, pnpm, Yarn and Bun settings in there, and none of the variables of
// the person who runs the script, apart from the few in KEPT_VARIABLES.
//
// A second process, the janitor, owns that directory. It waits until this process closes the
// pipe between them, then stops every command that still runs and removes the directory. The
// pipe also closes when this process crashes or is killed, so nothing stays behind then either.

import { spawn, spawnSync } from "node:child_process";
import { randomUUID } from "node:crypto";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  realpathSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { get } from "node:http";
import { createServer } from "node:net";
import { constants, homedir, tmpdir } from "node:os";
import { delimiter, dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";

/** The registry program. npx downloads it into the sandbox; it is never installed. */
const VERDACCIO = "verdaccio@6.11.4";

const SCRIPT = fileURLToPath(import.meta.url);
const PUBLISH = fileURLToPath(new URL("../publish.mjs", import.meta.url));
const CONFIG = fileURLToPath(new URL("./verdaccio.yaml", import.meta.url));

const WINDOWS = process.platform === "win32";
/** On Windows these are `.cmd` files, which Node only starts through a shell. */
const CMD_FILES = ["npm", "npx", "pnpm", "yarn", "corepack"];

const COMMAND_TIMEOUT = 5 * 60_000;
const SIGNALS = ["SIGINT", "SIGTERM", "SIGHUP"];

/** The variables a command keeps: where programs are, the language, and certificates. */
const KEPT_VARIABLES = [
  "PATH",
  "LANG",
  "LC_ALL",
  "NODE_EXTRA_CA_CERTS",
  "SSL_CERT_FILE",
  "SSL_CERT_DIR",
  // Windows programs do not start without these.
  "COMSPEC",
  "NUMBER_OF_PROCESSORS",
  "OS",
  "PATHEXT",
  "PROCESSOR_ARCHITECTURE",
  "PROGRAMDATA",
  "PROGRAMFILES",
  "SYSTEMDRIVE",
  "SYSTEMROOT",
  "WINDIR",
];
/** Kept as well by the commands that may reach another machine. */
const PROXY_VARIABLES = ["HTTP_PROXY", "HTTPS_PROXY", "NO_PROXY"];
/** Sends every request to another host to the discard port, where nothing listens. */
const LOCAL_ONLY = {
  HTTP_PROXY: "http://127.0.0.1:9",
  HTTPS_PROXY: "http://127.0.0.1:9",
  NO_PROXY: "127.0.0.1",
};

/** The command line is wrong: exit 2 instead of 1. */
export class UsageError extends Error {}

/** Passes when `passes` is true; else the script ends with a FAILED line and exit code 1. */
export function check(row, pm, passes, expected, got) {
  if (!passes) throw new Error(`FAILED ${row} ${pm}: expected ${expected}, got ${got}`);
}

export function ok(row, pm, detail) {
  console.log(`ok ${row} ${pm} ${detail}`);
}

/** What a command did, on one line. */
export function describe({ status, signal, error, timedOut, stdout, stderr }) {
  if (error) return `no start: ${error.message}`;
  const ended = timedOut
    ? `no end within ${COMMAND_TIMEOUT / 1000} s`
    : signal
      ? `an end by ${signal}`
      : `exit ${status}`;
  const tail = (text) => JSON.stringify(text.trim().slice(-1500));
  return `${ended} with stdout ${tail(stdout)} and stderr ${tail(stderr)}`;
}

/**
 * Runs an end-to-end script. `parse` checks the command line and returns the options; `main`
 * gets them and the sandbox. Ends the process, once the sandbox is gone: exit 0, 1 for a
 * failure, 2 for a wrong command line, 128 + n for signal n.
 */
export async function runScript(parse, main) {
  let options;
  try {
    options = parse();
  } catch (error) {
    // The errors of node:util parseArgs have a code that starts like this.
    if (!(error instanceof UsageError) && !error.code?.startsWith("ERR_PARSE_ARGS")) throw error;
    console.error(error.message);
    process.exit(2);
  }

  // Whoever reads the output can stop early (`| head`). The exit code still counts.
  for (const stream of [process.stdout, process.stderr]) stream.on("error", () => {});
  const stopped = new Promise((resolve) => {
    for (const signal of SIGNALS) process.on(signal, () => resolve(signal));
  });
  const sandbox = new Sandbox();
  const work = async () => {
    await sandbox.open();
    await main(options, sandbox);
    return 0;
  };
  let code = await Promise.race([
    work().catch((error) => {
      if (!sandbox.closing) console.error(error.message);
      return 1;
    }),
    stopped.then((signal) => {
      console.error(`stopped by ${signal}`);
      return 128 + constants.signals[signal];
    }),
  ]);
  try {
    await sandbox.close();
  } catch (error) {
    console.error(error.message);
    code ||= 1;
  }
  process.exit(code);
}

class Sandbox {
  /** True from the moment it goes away: whatever fails after that is no result. */
  closing = false;
  #janitor;
  #janitorExit;
  #places = 0;

  async open() {
    this.#janitor = spawn(process.execPath, [SCRIPT, "--janitor"], {
      // Its own process group: Ctrl-C in the terminal must not reach it.
      detached: true,
      windowsHide: true,
      stdio: ["pipe", "pipe", "inherit"],
    });
    this.#janitorExit = new Promise((resolve) => {
      this.#janitor.once("error", resolve);
      this.#janitor.once("exit", (status, signal) => resolve(status ?? signal));
    });
    this.#janitor.stdin.on("error", () => {}); // a janitor that is gone is reported by close()
    const firstLine = new Promise((resolve) => {
      createInterface({ input: this.#janitor.stdout }).once("line", resolve);
    });
    const line = await this.#unlessClosing(Promise.race([firstLine, this.#janitorExit.then(() => undefined)]));
    // The janitor has said why, on the stderr it shares with this process.
    if (!line) throw new Error("cannot start without a temporary directory");
    this.root = JSON.parse(line);
    refuseProjectAbove(this.root);
    mirrorCorepack(join(this.root, "corepack"));
  }

  /** Stops every command, removes the directory, and waits until both are done. */
  async close() {
    this.closing = true;
    if (!this.#janitor) return;
    this.#janitor.stdin.end();
    const status = await this.#janitorExit;
    if (this.root && status !== 0) {
      throw new Error(`cannot clean up ${this.root}: the clean-up process ended with ${status}`);
    }
  }

  /** Once the sandbox closes, the script that waits for `promise` must not go on. */
  async #unlessClosing(promise) {
    const value = await promise;
    return this.closing ? new Promise(() => {}) : value;
  }

  sleep(milliseconds) {
    return this.#unlessClosing(sleep(milliseconds));
  }

  /**
   * An empty directory `dir` to run commands in, with a home, caches and a temporary directory
   * that no other place shares. `registry` is where its package managers install from. Unless
   * that one is on another machine, only `runOnline` reaches further than this machine.
   */
  place(registry) {
    if (this.closing) throw new Error("the script is stopping");
    this.#places += 1;
    const base = join(this.root, String(this.#places));
    const [dir, home, tmp, prefix, decoys] = ["work", "home", "tmp", "prefix", "decoys"].map((name) => {
      mkdirSync(join(base, name), { recursive: true });
      return join(base, name);
    });
    // npm looks into this one and fails when it does not exist.
    mkdirSync(join(prefix, "lib"));

    const env = {
      ...inherited(KEPT_VARIABLES),
      HOME: home,
      USERPROFILE: home,
      APPDATA: join(home, "AppData", "Roaming"),
      LOCALAPPDATA: join(home, "AppData", "Local"),
      TMPDIR: tmp,
      TEMP: tmp,
      TMP: tmp,
      GIT_CONFIG_NOSYSTEM: "1",
      npm_config_prefix: prefix,
      npm_config_globalconfig: join(home, "global-npmrc"),
      COREPACK_HOME: join(this.root, "corepack"),
      COREPACK_ENABLE_NETWORK: "0",
      COREPACK_ENABLE_PROJECT_SPEC: "0",
      COREPACK_ENV_FILE: "0",
    };
    env.PATH = [decoys, env.PATH].join(delimiter);
    writeDecoys(decoys);
    if (registry) {
      env.npm_config_registry = registry.url;
      writeRegistryConfig(home, registry);
    }

    const online = { ...env, ...inherited(PROXY_VARIABLES) };
    const usual = registry && !registry.local ? online : { ...env, ...LOCAL_ONLY };
    return {
      base,
      dir,
      /** `more`: `input` for the command to read from stdin, and `env`, extra variables. */
      run: (command, args, more = {}) =>
        this.#start(command, args, { cwd: dir, env: { ...usual, ...more.env }, input: more.input }).ended,
      runOnline: (command, args) => this.#start(command, args, { cwd: dir, env: online }).ended,
      /** For a command that stays. */
      start: (command, args) => this.#start(command, args, { cwd: dir, env: usual, timeout: 0 }),
    };
  }

  /**
   * Starts a command, with the null device as stdin unless there is `input`. `ended` resolves
   * when it is over, also when it could not start; `output()` is what it has printed so far.
   */
  #start(command, args, { cwd, env, input, timeout = COMMAND_TIMEOUT }) {
    if (this.closing) return { ended: new Promise(() => {}), output: () => "" };
    const shell = WINDOWS && CMD_FILES.includes(command);
    const child = spawn(...(shell ? [[command, ...args.map(quoteForCmd)].join(" "), []] : [command, args]), {
      cwd,
      env,
      shell,
      stdio: [input === undefined ? "ignore" : "pipe", "pipe", "pipe"],
      windowsHide: true,
      // A process group of its own, so that what the command starts can be stopped with it.
      detached: !WINDOWS,
    });
    if (child.pid) this.#janitor.stdin.write(`+${child.pid}\n`);
    // A command may end without reading its input.
    child.stdin?.on("error", () => {}).end(input);

    const text = { stdout: "", stderr: "" };
    for (const stream of ["stdout", "stderr"]) {
      child[stream].setEncoding("utf8").on("data", (chunk) => (text[stream] += chunk));
    }
    let timedOut = false;
    const timer = timeout && setTimeout(() => {
      timedOut = true;
      killTree(child.pid);
    }, timeout);
    const ended = new Promise((resolve) => {
      child.once("error", (error) => resolve({ status: null, error, ...text }));
      child.once("exit", () => {
        // What it left running would keep its output open.
        if (!WINDOWS) killTree(child.pid);
        this.#janitor.stdin.write(`-${child.pid}\n`);
      });
      child.once("close", (status, signal) => resolve({ status, signal, timedOut, ...text }));
    }).finally(() => clearTimeout(timer));
    return { ended: this.#unlessClosing(ended), output: () => text.stdout + text.stderr };
  }
}

/** The named variables of this process. On Windows their names have no fixed letter case. */
function inherited(names) {
  const entries = Object.entries(process.env).map(([name, value]) => [name.toUpperCase(), value]);
  return Object.fromEntries(entries.filter(([name]) => names.includes(name)));
}

/**
 * Yarn and pnpm are often the shims of Corepack, which keeps the programs themselves in its
 * own cache. Fills `dir` with a stand-in for that cache: links to the programs, and copies of
 * the files next to them. Corepack leaves a temporary folder in its cache when a program is
 * missing, and that must not be the one of the person who runs the script.
 */
function mirrorCorepack(dir) {
  mkdirSync(dir);
  const { COREPACK_HOME, XDG_CACHE_HOME, LOCALAPPDATA } = process.env;
  const caches =
    XDG_CACHE_HOME ?? LOCALAPPDATA ?? join(homedir(), ...(WINDOWS ? ["AppData", "Local"] : [".cache"]));
  const source = resolve(COREPACK_HOME ?? join(caches, "node", "corepack"));
  if (!existsSync(source)) return;
  for (const entry of readdirSync(source, { withFileTypes: true })) {
    const [from, to] = [join(source, entry.name), join(dir, entry.name)];
    if (entry.isFile()) copyFileSync(from, to);
    if (!entry.isDirectory()) continue;
    mkdirSync(to);
    for (const name of readdirSync(from)) symlinkSync(join(from, name), join(to, name), "junction");
  }
}

/** The user-level settings of npm, pnpm and Bun (`.npmrc`) and of Yarn (`.yarnrc.yml`). */
function writeRegistryConfig(home, { url, local }) {
  const { protocol, host, hostname, pathname } = new URL(url);
  const npmrc = [`registry=${url}`];
  // npm publishes only with a token. The local registry does not check it.
  if (local) npmrc.push(`//${host}${pathname.replace(/\/*$/, "/")}:_authToken=dummy`);
  writeFileSync(join(home, ".npmrc"), `${npmrc.join("\n")}\n`);

  const yarnrc = {
    npmRegistryServer: url.replace(/\/+$/, ""),
    enableTelemetry: false,
    // By default Yarn refuses a version for a day after it was published, and these tests
    // run right after that.
    npmMinimalAgeGate: 0,
    ...(protocol === "http:" && { unsafeHttpWhitelist: [hostname] }),
  };
  const lines = Object.entries(yarnrc).map(([key, value]) => `${key}: ${JSON.stringify(value)}\n`);
  writeFileSync(join(home, ".yarnrc.yml"), lines.join(""));
}

/**
 * First on the PATH: some package managers run a program from there when the project has none
 * of that name, and a logcraft on this machine would make a broken package look fine.
 */
function writeDecoys(dir) {
  const message = "this is not the logcraft of the package but the one on the PATH";
  for (const name of ["logcraft", "logcraft-cli"]) {
    if (WINDOWS) writeFileSync(join(dir, `${name}.cmd`), `@echo ${message} 1>&2\r\n@exit /b 99\r\n`);
    else writeFileSync(join(dir, name), `#!/bin/sh\necho "${message}" >&2\nexit 99\n`, { mode: 0o755 });
  }
}

/** Package managers look for a project in every directory above the one they run in. */
function refuseProjectAbove(root) {
  for (let dir = dirname(root); ; dir = dirname(dir)) {
    const marker = ["package.json", "node_modules", "pnpm-workspace.yaml", ".yarnrc.yml"].find((name) =>
      existsSync(join(dir, name)),
    );
    if (marker) {
      throw new Error(
        `the temporary directory is inside a project: ${join(dir, marker)} exists, and package managers would use it. Point TMPDIR (TEMP on Windows) to another directory`,
      );
    }
    if (dirname(dir) === dir) return;
  }
}

/** For cmd.exe, which leaves everything between double quotes alone but these characters. */
function quoteForCmd(argument) {
  if (/["%!\r\n]/.test(argument)) throw new Error(`cannot pass ${JSON.stringify(argument)} through cmd.exe`);
  return `"${argument.replace(/\\+$/, "$&$&")}"`;
}

/** Kills a process that #start started, with everything it started. */
function killTree(pid) {
  if (WINDOWS) {
    spawnSync("taskkill", ["/pid", String(pid), "/T", "/F"], { stdio: "ignore", windowsHide: true });
    return;
  }
  try {
    process.kill(-pid, "SIGKILL");
  } catch {
    // The whole group has ended already.
  }
}

/** Whether a process of the group is left. */
function isRunning(pid) {
  try {
    process.kill(WINDOWS ? pid : -pid, 0);
    return true;
  } catch {
    return false;
  }
}

/** The process that owns the directory of a sandbox: see the top of this file. */
async function janitor() {
  // It ends when the script does, and not before.
  for (const signal of SIGNALS) process.on(signal, () => {});
  // A script that was killed reads no more.
  for (const stream of [process.stdout, process.stderr]) stream.on("error", () => {});

  // The real path, because npm prints it: on Windows the variable can hold a short name.
  const root = mkdtempSync(join(realpathSync.native(tmpdir()), "logcraft-e2e-"));
  console.log(JSON.stringify(root));

  const running = new Set();
  for await (const line of createInterface({ input: process.stdin })) {
    const pid = Number(line.slice(1));
    if (line.startsWith("+")) running.add(pid);
    else running.delete(pid);
  }

  for (const pid of running) killTree(pid);
  for (let i = 0; i < 100 && [...running].some(isRunning); i += 1) await sleep(50);
  rmSync(root, { recursive: true, force: true, maxRetries: 20, retryDelay: 100 });
}

/**
 * Starts an empty local registry that knows no other one, and returns `{ url, local: true }`
 * once it answers. The sandbox stops it.
 */
export async function startRegistry(sandbox) {
  const { dir, runOnline, start } = sandbox.place();
  copyFileSync(CONFIG, join(dir, "verdaccio.yaml"));
  // A package only this registry has, put into its storage by hand. When it answers with that
  // one, it is not another program that took the port first.
  const probe = `probe-${randomUUID()}`;
  mkdirSync(join(dir, "storage", probe), { recursive: true });
  const manifest = { name: probe, versions: { "1.0.0": { name: probe, version: "1.0.0" } } };
  writeFileSync(join(dir, "storage", probe, "package.json"), JSON.stringify(manifest));

  // No install scripts for what is downloaded here.
  const verdaccio = ["--yes", "--ignore-scripts", VERDACCIO];
  // The download is a step of its own, so that the registry itself runs without a network.
  const download = await runOnline("npx", [...verdaccio, "--version"]);
  if (download.status !== 0) throw new Error(`cannot download ${VERDACCIO} with npx: ${describe(download)}`);

  for (let attempt = 1; ; attempt += 1) {
    const url = `http://127.0.0.1:${await freePort()}`;
    const server = start("npx", ["--offline", ...verdaccio, "--config", "verdaccio.yaml", "--listen", url]);
    let ended;
    server.ended.then((result) => (ended = result));

    const deadline = Date.now() + COMMAND_TIMEOUT;
    while (!ended && Date.now() < deadline) {
      if ((await getJson(`${url}/${probe}`))?.name === probe) return { url, local: true };
      await sandbox.sleep(100);
    }
    const portTaken = server.output().includes("EADDRINUSE");
    if (!portTaken || attempt === 3) {
      const got = ended ? describe(ended) : `no answer, only ${JSON.stringify(server.output().slice(-1500))}`;
      throw new Error(`cannot start the local registry ${VERDACCIO}: ${got}`);
    }
  }
}

/** A port nothing listens on at the moment. */
function freePort() {
  return new Promise((resolve, reject) => {
    const server = createServer();
    server.once("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const { port } = server.address();
      server.close(() => resolve(port));
    });
  });
}

/** The JSON at an address of the local registry, or undefined. Never goes through a proxy. */
export function getJson(url) {
  return new Promise((resolve) => {
    get(url, { agent: false }, async (response) => {
      try {
        const body = (await response.setEncoding("utf8").toArray()).join("");
        resolve(response.statusCode === 200 ? JSON.parse(body) : undefined);
      } catch {
        resolve(undefined);
      }
    }).once("error", () => resolve(undefined));
  });
}

/** Publishes the tarballs in `dir` to the local registry with npm/publish.mjs. */
export function publishTo(registry, sandbox, { dir, tag }) {
  const args = [PUBLISH, "--dir", dir, "--tag", tag, "--registry", registry.url];
  return sandbox.place(registry).run(process.execPath, args);
}

if (process.argv[1] === SCRIPT && process.argv[2] === "--janitor") {
  try {
    await janitor();
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
