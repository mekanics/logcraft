// The publish script: what it publishes, in which order, and when it stops.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, delimiter, dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import { distTagFor, publish } from "../publish.mjs";

// No test may reach a registry, even when the script is broken and starts the real npm:
// nothing listens on this address.
const REGISTRY = "http://127.0.0.1:1";
process.env.npm_config_registry = REGISTRY;
process.env.npm_config_fetch_retries = "0";

const SCRIPT = fileURLToPath(new URL("../publish.mjs", import.meta.url));
const { main, targets } = JSON.parse(
  readFileSync(new URL("../targets.json", import.meta.url), "utf8"),
);
// The main package first: its tarball then also comes first in the directory.
const NAMES = [main, ...Object.values(targets).map((target) => target.package)];
const NOT_FOUND = { status: 1, stdout: "", stderr: "npm error code E404\nnpm error 404 Not Found\n" };
const OK = { status: 0, stdout: "", stderr: "" };

function tempDir(t) {
  const dir = mkdtempSync(join(tmpdir(), "logcraft-publish-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  return dir;
}

/** Writes `<file>` in `dir`, a tarball holding only `package/package.json`. */
function pack(t, dir, file, manifest) {
  const source = tempDir(t);
  mkdirSync(join(source, "package"));
  writeFileSync(join(source, "package", "package.json"), JSON.stringify(manifest));
  // No path in the arguments: GNU tar reads the `C:` of a Windows path as a remote host.
  const { status, stdout, stderr } = spawnSync("tar", ["-czf", "-", "package/package.json"], {
    cwd: source,
  });
  assert.equal(status, 0, String(stderr));
  writeFileSync(join(dir, file), stdout);
}

/** A directory with one tarball per package: `0.tgz` is the main one, `1.tgz` the first platform. */
function release(t, { version = "1.0.0", names = NAMES, folder = "." } = {}) {
  const dir = join(tempDir(t), folder);
  mkdirSync(dir, { recursive: true });
  names.forEach((name, index) => pack(t, dir, `${index}.tgz`, { name, version }));
  return dir;
}

/** A scripted npm. `published` lists the packages `npm publish` was called for, in order. */
function fakeNpm({ view = () => NOT_FOUND, publish: answer = () => OK } = {}) {
  const calls = [];
  const published = [];
  const run = (command, args) => {
    assert.equal(command, "npm");
    calls.push(args);
    if (args[0] === "view") return view(args[1]);
    published.push(NAMES[Number.parseInt(basename(args[1]), 10)]);
    return answer(published.length);
  };
  return { run, calls, published };
}

/** The options of a Windows machine, with or without the npm that ships beside Node. */
function windows(t, { npmBesideNode }) {
  const dir = tempDir(t);
  const npmCli = join(dir, "node_modules", "npm", "bin", "npm-cli.js");
  if (npmBesideNode) {
    mkdirSync(dirname(npmCli), { recursive: true });
    writeFileSync(npmCli, "");
  }
  return { options: { platform: "win32", execPath: join(dir, "node.exe") }, npmCli };
}

/** A stand-in for `spawnSync` that records what is started. No package is published yet. */
function fakeSpawn() {
  const started = [];
  const spawn = (command, args, { shell }) => {
    started.push({ command, args, shell });
    return args.includes("view") || command.startsWith('npm "view"') ? NOT_FOUND : OK;
  };
  return { spawn, started };
}

/** Collects what `publish()` prints; every element is one print. */
function output(t) {
  const out = [];
  const err = [];
  t.mock.method(console, "log", (line) => out.push(line));
  t.mock.method(console, "error", (line) => err.push(line));
  return { out, err };
}

function assertOneLine(lines, pattern) {
  assert.equal(lines.length, 1);
  assert.match(lines[0], pattern);
  assert.doesNotMatch(lines[0], /[\r\n\u2028\u2029]/);
}

// T12
test("a stable version goes to latest", () => {
  assert.equal(distTagFor("1.0.0"), "latest");
  assert.equal(distTagFor("0.4.0"), "latest");
});

// T12
test("a prerelease version goes to next", () => {
  assert.equal(distTagFor("1.0.0-rc.1"), "next");
});

// T12
test("text that is not a version has no dist-tag", () => {
  assert.throws(() => distTagFor("1.0.0_rc1"), /1\.0\.0_rc1/);
});

// T12
test("a release candidate is refused under latest", (t) => {
  const { err } = output(t);
  const npm = fakeNpm();
  const dir = release(t, { version: "1.0.0-rc.1" });
  assert.equal(publish({ dir, tag: "latest", run: npm.run }), 1);
  assertOneLine(err, /1\.0\.0-rc\.1.*--tag next/);
  assert.deepEqual(npm.published, []);
});

// T12
test("every package is published with public access under the given tag", (t) => {
  output(t);
  const npm = fakeNpm();
  const dir = release(t, { version: "1.0.0-rc.1" });
  assert.equal(publish({ dir, tag: "next", run: npm.run }), 0);
  const flags = npm.calls.filter(([verb]) => verb === "publish").map((args) => args.slice(2));
  assert.deepEqual(flags, Array(7).fill(["--access", "public", "--tag", "next"]));
});

// T15
test("the main package is not published after a platform package failed", (t) => {
  const { err } = output(t);
  const npm = fakeNpm({
    publish: (count) => (count === 3 ? { status: 1, stdout: "", stderr: "npm error code E403\n" } : OK),
  });
  assert.equal(publish({ dir: release(t), tag: "latest", run: npm.run }), 1);
  assert.equal(npm.published.length, 3);
  assert.ok(!npm.published.includes(main));
  assertOneLine(err, /@1\.0\.0: npm publish failed.*E403/);
});

// T15
test("the main package is published last, whatever the order of the files", (t) => {
  output(t);
  const npm = fakeNpm();
  assert.equal(publish({ dir: release(t), tag: "latest", run: npm.run }), 0);
  assert.equal(npm.published.at(-1), main);
  assert.deepEqual([...npm.published].sort(), [...NAMES].sort());
});

// T15
test("a missing platform tarball stops the run before anything is published", (t) => {
  const { err } = output(t);
  const npm = fakeNpm();
  const dir = release(t, { names: NAMES.slice(0, -1) });
  assert.equal(publish({ dir, tag: "latest", run: npm.run }), 1);
  assert.deepEqual(npm.published, []);
  assertOneLine(err, new RegExp(NAMES.at(-1)));
});

// T15
test("tarballs of different versions stop the run before anything is published", (t) => {
  const { err } = output(t);
  const npm = fakeNpm();
  const dir = release(t);
  pack(t, dir, "6.tgz", { name: NAMES[6], version: "0.9.0" });
  assert.equal(publish({ dir, tag: "latest", run: npm.run }), 1);
  assert.deepEqual(npm.published, []);
  assertOneLine(err, /0\.9\.0/);
});

// T15
test("two tarballs of one package stop the run before anything is published", (t) => {
  const { err } = output(t);
  const npm = fakeNpm();
  const dir = release(t);
  pack(t, dir, "7.tgz", { name: main, version: "1.0.0" });
  assert.equal(publish({ dir, tag: "latest", run: npm.run }), 1);
  assert.deepEqual(npm.published, []);
  assertOneLine(err, /0\.tgz.*7\.tgz/);
});

// T15
test("a tarball that is not an archive stops the run before anything is published", (t) => {
  const { err } = output(t);
  const npm = fakeNpm();
  const dir = release(t);
  writeFileSync(join(dir, "bad\u2028name.tgz"), "not an archive");
  assert.equal(publish({ dir, tag: "latest", run: npm.run }), 1);
  assert.deepEqual(npm.published, []);
  assertOneLine(err, /bad\\u2028name\.tgz.*package\/package\.json/);
});

// T15
test("a manifest without a name stops the run before anything is published", (t) => {
  const { err } = output(t);
  const npm = fakeNpm();
  const dir = release(t);
  pack(t, dir, "7.tgz", null);
  assert.equal(publish({ dir, tag: "latest", run: npm.run }), 1);
  assert.deepEqual(npm.published, []);
  assertOneLine(err, /7\.tgz/);
});

// T15
test("a package that is not in targets.json is refused, on one line", (t) => {
  const { err } = output(t);
  const npm = fakeNpm();
  const dir = release(t);
  pack(t, dir, "7.tgz", { name: "evil\nlogcraft-cli@1.0.0: published", version: "1.0.0" });
  assert.equal(publish({ dir, tag: "latest", run: npm.run }), 1);
  assert.deepEqual(npm.published, []);
  assertOneLine(err, /7\.tgz.*evil\\u000alogcraft-cli/);
});

// T15
test("a version with a line break is refused, on one line", (t) => {
  const { err } = output(t);
  const npm = fakeNpm();
  const dir = release(t, { version: "1.0.0\n" });
  assert.equal(publish({ dir, tag: "latest", run: npm.run }), 1);
  assert.deepEqual(npm.published, []);
  assertOneLine(err, /1\.0\.0\\u000a/);
});

test("a package that is already on the registry is skipped", (t) => {
  const { out } = output(t);
  const done = NAMES[2];
  const npm = fakeNpm({
    view: (spec) => (spec === `${done}@1.0.0` ? { status: 0, stdout: "1.0.0\n", stderr: "" } : NOT_FOUND),
  });
  assert.equal(publish({ dir: release(t), tag: "latest", run: npm.run }), 0);
  assert.ok(out.includes(`${done}@1.0.0: already published, skipping`));
  assert.deepEqual([...npm.published].sort(), NAMES.filter((name) => name !== done).sort());
});

test("an npm view that fails without E404 stops the run", (t) => {
  const { err } = output(t);
  // The text mentions E404, but the error code is another one.
  const stderr = "npm error code ECONNREFUSED\nnpm error request to http://E404/ failed\n";
  const npm = fakeNpm({ view: () => ({ status: 1, stdout: "", stderr }) });
  assert.equal(publish({ dir: release(t), tag: "latest", run: npm.run }), 1);
  assert.deepEqual(npm.published, []);
  assertOneLine(err, /npm view failed.*ECONNREFUSED/);
});

test("an E404 quoted inside another npm view error does not count as not published", (t) => {
  output(t);
  for (const lineBreak of ["\r", "\u2028"]) {
    const stderr = `npm error bad response${lineBreak}npm error code E404\n`;
    const npm = fakeNpm({ view: () => ({ status: 1, stdout: "", stderr }) });
    assert.equal(publish({ dir: release(t), tag: "latest", run: npm.run }), 1);
    assert.deepEqual(npm.published, []);
  }
});

/** Runs a release whose last lookup gives `answer`; every other package is not published. */
function publishWithLastLookup(dir, answer) {
  const npm = fakeNpm({ view: (spec) => (spec === `${main}@1.0.0` ? answer : NOT_FOUND) });
  return { status: publish({ dir, tag: "latest", run: npm.run }), published: npm.published };
}

/** The report of a package that does not exist, as npm 11 and 12 write it. */
const report = (id, reason = "Not Found - GET https://registry.npmjs.org/logcraft-cli - Not found") => [
  "npm error code E404",
  `npm error 404 ${reason}`,
  "npm error 404",
  `npm error 404  The requested resource '${id}' could not be found or you do not have permission to access it.`,
  "npm error 404",
  "npm error 404 Note that you can also install from a",
  "npm error 404 tarball, folder, http url, or git url.",
  "npm error A complete log of this run can be found in: /home/me/.npm/_logs/2026-12-27T07_45_03_907Z-debug-0.log",
];

test("every E404 report that npm writes counts as not published", (t) => {
  output(t);
  const id = `${main}@1.0.0`;
  const npm11 = report(id);
  const inRegistry = `npm error 404  '${id}' is not in this registry.`;
  const reports = [
    npm11,
    // The package exists, without this version.
    report(id, "No match found for version 1.0.0"),
    // Verdaccio, with the password that npm hides.
    report(id, "Not Found - GET http://me:***@127.0.0.1:4873/logcraft-cli - no such package available"),
    // npm 10.9, then npm 10.0 on Windows with its older prefix.
    npm11.with(3, inRegistry),
    npm11
      .with(3, inRegistry)
      .with(7, "\r\nnpm error A complete log of this run can be found in: C:\\Users\\Me Too\\_logs\\2026-12-27T07_45_03_907Z-debug-0.log")
      .map((line) => `${line.replace("npm error", "npm ERR!")}${line.endsWith(" 404") ? " " : ""}\r`),
    [...npm11.slice(0, 7), "npm error Log files were not written due to the config logs-max=0"],
  ];
  const dir = release(t);
  for (const lines of reports) {
    const stderr = `${lines.join("\n")}\n`;
    const { status, published } = publishWithLastLookup(dir, { status: 1, stdout: "", stderr });
    assert.equal(status, 0, stderr);
    assert.equal(published.length, 7);
  }
});

test("an E404 report with anything else in it does not count as not published", (t) => {
  output(t);
  const id = `${main}@1.0.0`;
  const others = [
    "npm error code E500",
    "npm error Code E500",
    "NPM ERROR CODE E500",
    "npm error code e500",
    "npm error errno ECONNRESET",
    "npm error network request failed, reason: read ECONNRESET",
    "npm error   code: 'ECONNRESET',",
    '{ "error": { "code" : "E500" } }',
    '{"code"\t:\t"ECONNRESET"}',
    "npm error 500 Internal Server Error",
    "npm error quoted\rnpm error code E500",
    "npm error 404 \u2028npm error code E500",
    "npm error 404 Not Found - GET https://registry.npmjs.org/logcraft-cli - ECONNRESET",
    "npm error 404 Not Found - GET https://registry.npmjs.org/another-package - Not found",
    "npm error 404  'another-package@1.0.0' is not in this registry.",
    "npm error A complete log of this run can be found in: /npm error code E500/2026-12-27T07_45_03_907Z-debug-0.log",
    "\u001b[31mnpm error code E500\u001b[0m",
    "something else",
  ];
  const dir = release(t);
  for (const other of others) {
    const [code, ...rest] = report(id);
    for (const answer of [
      { stdout: "", stderr: [code, other, ...rest].join("\n") },
      { stdout: "", stderr: [other, code, ...rest].join("\n") },
      { stdout: "", stderr: [code, ...rest, other].join("\n") },
      { stdout: other, stderr: [code, ...rest].join("\n") },
    ]) {
      const { status, published } = publishWithLastLookup(dir, { status: 1, ...answer });
      assert.equal(status, 1, JSON.stringify(answer));
      assert.deepEqual(published, []);
    }
  }
});

test("a success of npm view with more than the version does not count as published", (t) => {
  output(t);
  const dir = release(t);
  for (const answer of [
    { stdout: "", stderr: "" },
    { stdout: " 1.0.0\n", stderr: "" },
    { stdout: "1.0.0\n1.0.0\n", stderr: "" },
    { stdout: '"1.0.0"\n', stderr: "" },
    { stdout: "1.0.0\n", stderr: "npm error code E500\n" },
    { stdout: "1.0.0\n", stderr: "", signal: "SIGTERM" },
  ]) {
    const { status, published } = publishWithLastLookup(dir, { status: 0, ...answer });
    assert.equal(status, 1, JSON.stringify(answer));
    assert.deepEqual(published, []);
  }
});

test("npm settings of the user do not change how a lookup is reported", (t) => {
  output(t);
  const user = { npm_config_json: "true", NPM_CONFIG_LOGLEVEL: "silly", "npm_config_update-notifier": "true" };
  t.after(() => Object.keys(user).forEach((name) => delete process.env[name]));
  Object.assign(process.env, user);
  const environments = [];
  const { spawn } = fakeSpawn();
  const recording = (command, args, options) => {
    if (args[0] === "view") environments.push(options.env);
    return spawn(command, args, options);
  };
  assert.equal(publish({ dir: release(t), tag: "latest", registry: REGISTRY, spawn: recording, platform: "linux" }), 0);
  assert.equal(environments.length, 7);
  const settings = Object.entries(environments[0])
    .map(([name, value]) => [name.toLowerCase().replaceAll("-", "_"), value])
    .filter(([name]) => /^npm_config_(json|loglevel|update_notifier)$/.test(name));
  assert.deepEqual(settings.sort(), [
    ["npm_config_json", "false"],
    ["npm_config_loglevel", "error"],
    ["npm_config_update_notifier", "false"],
  ]);
});

test("an E404 of an npm view that was interrupted does not count as not published", (t) => {
  output(t);
  for (const end of [{ status: null }, { status: null, signal: "SIGTERM" }, { status: 0 }]) {
    const npm = fakeNpm({ view: () => ({ ...NOT_FOUND, ...end }) });
    assert.equal(publish({ dir: release(t), tag: "latest", run: npm.run }), 1);
    assert.deepEqual(npm.published, []);
  }
});

// T15
test("an unclear npm view of the last package stops the run before anything is published", (t) => {
  const { err } = output(t);
  const unclear = { status: 1, stdout: "", stderr: "npm error code E500\n" };
  const npm = fakeNpm({ view: (spec) => (spec === `${main}@1.0.0` ? unclear : NOT_FOUND) });
  assert.equal(publish({ dir: release(t), tag: "latest", run: npm.run }), 1);
  assert.deepEqual(npm.published, []);
  assertOneLine(err, /logcraft-cli@1\.0\.0: npm view failed.*E500/);
});

test("an npm view that answers something else than the version stops the run", (t) => {
  const { err } = output(t);
  const npm = fakeNpm({ view: () => ({ status: 0, stdout: "9.9.9\nfoo\n", stderr: "" }) });
  assert.equal(publish({ dir: release(t), tag: "latest", run: npm.run }), 1);
  assert.deepEqual(npm.published, []);
  assertOneLine(err, /logcraft-cli\/[a-z0-9-]+@1\.0\.0: npm view did not answer with the version/);
});

/** The `npm view` calls of a release where nothing is published yet. */
const lookups = (...registryArgs) =>
  [...NAMES.slice(1), main].map((name) => ["view", `${name}@1.0.0`, "version", ...registryArgs]);

test("the registry is asked for the version of every package", (t) => {
  output(t);
  const npm = fakeNpm();
  assert.equal(publish({ dir: release(t), tag: "latest", run: npm.run }), 0);
  assert.deepEqual(npm.calls.filter(([verb]) => verb === "view"), lookups());
});

test("--registry is passed to npm view and npm publish", (t) => {
  output(t);
  const npm = fakeNpm();
  assert.equal(publish({ dir: release(t), tag: "latest", registry: REGISTRY, run: npm.run }), 0);
  assert.deepEqual(npm.calls.filter(([verb]) => verb === "view"), lookups("--registry", REGISTRY));
  const publishes = npm.calls.filter(([verb]) => verb === "publish");
  assert.equal(publishes.length, 7);
  for (const args of publishes) assert.deepEqual(args.slice(-2), ["--registry", REGISTRY]);
});

// What publish() hands to the operating system. On Windows npm is npm.cmd, which Node only
// starts through cmd.exe; the npm script beside Node needs no shell.
test("on Windows the npm beside Node is started without a shell, arguments unchanged", (t) => {
  output(t);
  const { options, npmCli } = windows(t, { npmBesideNode: true });
  const { spawn, started } = fakeSpawn();
  const dir = release(t, { folder: "my tarballs! 100% & more" });
  const registry = `${REGISTRY}/%41!`;
  assert.equal(publish({ dir, tag: "latest", registry, spawn, ...options }), 0);
  assert.equal(started.length, 14);
  assert.deepEqual(started[0], {
    command: options.execPath,
    args: [npmCli, "view", `${NAMES[1]}@1.0.0`, "version", "--registry", registry],
    shell: false,
  });
  assert.deepEqual(started.at(-1), {
    command: options.execPath,
    args: [
      npmCli,
      ...["publish", join(dir, "0.tgz"), "--access", "public", "--tag", "latest"],
      ...["--registry", registry],
    ],
    shell: false,
  });
});

test("on Windows without an npm beside Node, npm is started through the shell, quoted", (t) => {
  output(t);
  const { options } = windows(t, { npmBesideNode: false });
  const { spawn, started } = fakeSpawn();
  const dir = release(t, { folder: "my tarballs & more" });
  // Node reads \" as a quote inside the argument, so the last backslash must be doubled.
  const registry = `${REGISTRY}/?a=1&b=2\\`;
  assert.equal(publish({ dir, tag: "latest", registry, spawn, ...options }), 0);
  assert.equal(started.length, 14);
  assert.deepEqual(started[0], {
    command: `npm "view" "${NAMES[1]}@1.0.0" "version" "--registry" "${registry}\\"`,
    args: [],
    shell: true,
  });
  assert.deepEqual(started.at(-1), {
    command: `npm "publish" "${join(dir, "0.tgz")}" "--access" "public" "--tag" "latest" "--registry" "${registry}\\"`,
    args: [],
    shell: true,
  });
});

test("on other platforms npm is started without a shell, arguments unchanged", (t) => {
  output(t);
  const { options } = windows(t, { npmBesideNode: true });
  const { spawn, started } = fakeSpawn();
  const dir = release(t, { folder: "my tarballs! 100% $(calc) & more" });
  assert.equal(
    publish({ dir, tag: "next", registry: REGISTRY, spawn, ...options, platform: "linux" }),
    0,
  );
  assert.deepEqual(started.at(-1), {
    command: "npm",
    args: [
      ...["publish", join(dir, "0.tgz"), "--access", "public", "--tag", "next"],
      ...["--registry", REGISTRY],
    ],
    shell: false,
  });
});

// T15
test("a path the Windows shell would change stops the run before npm is started", (t) => {
  const { err } = output(t);
  const { options } = windows(t, { npmBesideNode: false });
  // Windows itself allows only the first two in a file name.
  const names = ["0%PATH%.tgz", "0!PATH!.tgz"];
  if (process.platform !== "win32") names.push('0" & calc & ".tgz', "0\ncalc.tgz");
  for (const name of names) {
    const { spawn, started } = fakeSpawn();
    const dir = release(t);
    // The main tarball is the last of the publish order: a late check would come after the others.
    renameSync(join(dir, "0.tgz"), join(dir, name));
    assert.equal(publish({ dir, tag: "latest", registry: REGISTRY, spawn, ...options }), 1);
    assert.deepEqual(started, []);
    assert.match(err.at(-1), /Windows/);
  }
});

const onlyWindows = {
  skip: process.platform !== "win32" && "needs cmd.exe and npm.cmd, which only Windows has",
};

test("cmd.exe and npm.cmd pass every argument on whole", onlyWindows, (t) => {
  output(t);
  const bin = tempDir(t);
  const log = join(bin, "arguments.log");
  const record = join(bin, "record.mjs");
  writeFileSync(
    record,
    `import { appendFileSync } from "node:fs";
    const args = process.argv.slice(2);
    appendFileSync(${JSON.stringify(log)}, JSON.stringify(args) + "\\n");
    if (args[0] === "view") {
      console.error("npm error code E404");
      process.exitCode = 1;
    }`,
  );
  writeFileSync(join(bin, "npm.cmd"), `@"${process.execPath}" "${record}" %*\r\n`);
  const { PATH } = process.env;
  t.after(() => (process.env.PATH = PATH));
  process.env.PATH = `${bin}${delimiter}${PATH}`;

  const { options } = windows(t, { npmBesideNode: false });
  const dir = release(t, { folder: "my tarballs & (more) ^x" });
  const registry = `${REGISTRY}/?a=1&b=2`;
  assert.equal(publish({ dir, tag: "latest", registry, ...options }), 0);
  const received = readFileSync(log, "utf8").trim().split("\n").map((line) => JSON.parse(line));
  assert.equal(received.length, 14);
  assert.deepEqual(received.slice(0, 7), lookups("--registry", registry));
  assert.deepEqual(received.at(-1), [
    ...["publish", join(dir, "0.tgz"), "--access", "public", "--tag", "latest"],
    ...["--registry", registry],
  ]);
});

/** Runs the script. `npm` is the source of a stand-in for npm, the only one on the PATH. */
function cli(t, args, npm = "process.exit(99)") {
  const bin = tempDir(t);
  writeFileSync(join(bin, "npm"), `#!${process.execPath}\n${npm}\n`, { mode: 0o755 });
  return spawnSync(process.execPath, [SCRIPT, ...args], {
    env: { ...process.env, PATH: `${bin}${delimiter}${process.env.PATH}` },
    encoding: "utf8",
  });
}

test("a missing --tag exits 2 and is named", (t) => {
  const { status, stderr } = cli(t, ["--dir", "x"]);
  assert.equal(status, 2);
  assert.match(stderr, /--tag/);
});

test("a missing --dir exits 2 and is named", (t) => {
  const { status, stderr } = cli(t, ["--tag", "next"]);
  assert.equal(status, 2);
  assert.match(stderr, /--dir/);
});

test("a tag other than latest or next exits 2", (t) => {
  const { status, stderr } = cli(t, ["--dir", "x", "--tag", "beta"]);
  assert.equal(status, 2);
  assert.match(stderr, /--tag.*beta/);
});

// npm ignores a registry it cannot parse and publishes to the public one instead.
test("a --registry that is not a URL exits 2", (t) => {
  for (const registry of ["", "localhost:4873"]) {
    const { status, stderr } = cli(t, ["--dir", "x", "--tag", "next", "--registry", registry]);
    assert.equal(status, 2);
    assert.match(stderr, /--registry/);
  }
});

// Every credential in these tests is made up and holds this text.
const SECRET = "s3cret";

test("no credential in what npm says is printed", (t) => {
  const { out, err } = output(t);
  const said = [
    `request to https://user:${SECRET}@registry.example/x failed`,
    `request to https://${SECRET}@registry.example/x failed`,
    `request to https://user:${SECRET}/${SECRET}@registry.example/x failed`,
    `request to https://user:1234${SECRET}@[::1]:4873/x failed`,
    `token npm_${SECRET} is expired`,
    `//registry.example/:_authToken=${SECRET}`,
    `//registry.example/:_auth = "${SECRET} ${SECRET}"`,
    `//registry.example/:_password=${SECRET}==`,
    `{"_authToken":"${SECRET}"}`,
    `NODE_AUTH_TOKEN=${SECRET}`,
    `Authorization: Basic ${SECRET}`,
    `authorization: ${SECRET}`,
    `{ authorization: [ 'Bearer ${SECRET}' ] }`,
    `sent Bearer ${SECRET}`,
    `OIDC token eyJ${SECRET}.eyJ${SECRET}.${SECRET}`,
  ];
  const dir = release(t);
  for (const text of said) {
    const failure = { status: 1, stdout: "", stderr: `npm error code E401\nnpm error ${text}\n` };
    const answer = { status: 0, stdout: text, stderr: "" };
    for (const npm of [
      fakeNpm({ view: () => failure }),
      fakeNpm({ view: () => answer }),
      fakeNpm({ publish: () => failure }),
    ]) {
      assert.equal(publish({ dir, tag: "latest", run: npm.run }), 1);
      assert.ok(![...out, ...err].join("\n").includes(SECRET), err.at(-1));
    }
    assert.match(err.at(-1), /npm publish failed.*E401/);
  }
});

test("the address in an npm error stays readable", (t) => {
  const { err } = output(t);
  const text = "request to http://user:pw@localhost:4873/@logcraft-cli%2fdarwin-arm64 failed";
  const stderr = `npm error code E500\nnpm error ${text}\n`;
  const npm = fakeNpm({ view: () => ({ status: 1, stdout: "", stderr }) });
  assert.equal(publish({ dir: release(t), tag: "latest", run: npm.run }), 1);
  assertOneLine(err, /@localhost:4873\/@logcraft-cli%2fdarwin-arm64 failed/);
});

test("no credential in a wrong command line is printed", (t) => {
  const wrong = [
    ["--registry", `ftp://user:${SECRET}@registry.example`],
    ["--registry", `user:${SECRET}@registry.example`],
    ["--registry", `https://user:${SECRET}/x@registry.example`],
    ["--registry", REGISTRY, `user:${SECRET}@registry.example`],
    ["--tag", `https://user:${SECRET}@registry.example`],
  ];
  for (const args of wrong) {
    const { status, stdout, stderr } = cli(t, ["--dir", "x", "--tag", "next", ...args]);
    assert.equal(status, 2);
    assert.ok(!(stdout + stderr).includes(SECRET), stderr);
  }
});

// Node refuses to start a program with such an argument, and its error quotes the argument.
test("a registry with a control character is refused without printing it", (t) => {
  const { err } = output(t);
  const registry = `https://user:${SECRET}@registry.example/\0`;
  assert.equal(publish({ dir: release(t), tag: "latest", registry }), 2);
  assertOneLine(err, /--registry must be a full URL/);
  assert.ok(!err[0].includes(SECRET));
});

test("no credential in a registry that Windows cannot take is printed", (t) => {
  const { err } = output(t);
  const { options } = windows(t, { npmBesideNode: false });
  const { spawn, started } = fakeSpawn();
  const dir = release(t);
  for (const registry of [`https://user:${SECRET}%21@registry.example`, `https://u:${SECRET} %@r.example`]) {
    assert.equal(publish({ dir, tag: "latest", registry, spawn, ...options }), 1);
    assert.deepEqual(started, []);
    assert.match(err.at(-1), /--registry.*Windows/);
    assert.ok(!err.at(-1).includes(SECRET), err.at(-1));
  }
});

test("a directory that cannot be read exits 1 and is named", (t) => {
  const { status, stderr } = cli(t, ["--dir", "/missing/tarballs", "--tag", "next"]);
  assert.equal(status, 1);
  assert.match(stderr, /\/missing\/tarballs/);
});

const posix = {
  skip:
    process.platform === "win32" &&
    "the stand-in for npm is a script with a shebang, which Windows cannot start",
};

test("a whole release is published by the npm on the PATH", posix, (t) => {
  const npm = `if (process.argv[2] === "view") {
    console.error("npm error code E404");
    process.exit(1);
  }`;
  const { status, stdout, stderr } = cli(t, ["--dir", release(t), "--tag", "latest"], npm);
  assert.equal(stderr, "");
  assert.equal(status, 0);
  assert.match(stdout, /logcraft-cli@1\.0\.0: published[^\n]*\n$/);
});

// T15
test("a failure of npm exits 1 with its reason on one line", posix, (t) => {
  const npm = `console.error("npm error code E500\\nnpm error first\\rsecond\\u2028third");
  process.exit(1);`;
  const { status, stdout, stderr } = cli(t, ["--dir", release(t), "--tag", "latest"], npm);
  assert.equal(status, 1);
  assert.equal(stdout, "");
  assert.match(stderr, /^[^\r\n\u2028]*npm view failed[^\r\n\u2028]*E500[^\r\n\u2028]*third[^\r\n\u2028]*\n$/);
});
