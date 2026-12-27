// The publish script: what it publishes, in which order, and when it stops.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  realpathSync,
  renameSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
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
const NOT_FOUND = { status: 1, stdout: "", stderr: "npm error code E404\n" };
const OK = { status: 0, stdout: "", stderr: "" };

/** Its real path, because npm is given real paths and the macOS temp directory is a link. */
function tempDir(t) {
  const dir = realpathSync.native(mkdtempSync(join(tmpdir(), "logcraft-publish-")));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  return dir;
}

/** Writes `<file>` in `dir`, a tarball holding only `package/package.json`. */
function pack(t, dir, file, manifest) {
  packText(t, dir, file, JSON.stringify(manifest));
}

function packText(t, dir, file, manifest) {
  const source = tempDir(t);
  mkdirSync(join(source, "package"));
  writeFileSync(join(source, "package", "package.json"), manifest);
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

/** A scripted npm; `view` gets the package and the environment of the lookup. `published` lists the packages `npm publish` was called for, in order. */
function fakeNpm({ view = () => NOT_FOUND, publish: answer = () => OK } = {}) {
  const calls = [];
  const published = [];
  const run = (command, args, options) => {
    assert.equal(command, "npm");
    calls.push(args);
    if (args[0] === "view") return view(args[1], options?.env ?? {});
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
  assert.throws(() => distTagFor("1.0.0_rc1"), /not a version npm can publish/);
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
test("an npm publish that was interrupted counts as a failure", (t) => {
  const { err } = output(t);
  for (const end of [{ status: null }, { status: 0, signal: "SIGTERM" }]) {
    const npm = fakeNpm({ publish: () => ({ ...OK, ...end }) });
    assert.equal(publish({ dir: release(t), tag: "latest", run: npm.run }), 1);
    assert.equal(npm.published.length, 1);
    assert.match(err.at(-1), /npm publish failed: it was stopped before it ended/);
  }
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
  assertOneLine(err, /7\.tgz.*npm\/targets\.json/);
});

// T15
test("a version with a line break is refused, on one line", (t) => {
  const { err } = output(t);
  const npm = fakeNpm();
  const dir = release(t, { version: "1.0.0\n" });
  assert.equal(publish({ dir, tag: "latest", run: npm.run }), 1);
  assert.deepEqual(npm.published, []);
  assertOneLine(err, /\.tgz.*version/);
});

/** Runs a release where one tarball has the given extra manifest fields. Nothing may be started. */
function refusedManifest(t, file, fields, tag = "latest") {
  const { err } = output(t);
  const npm = fakeNpm();
  const version = tag === "next" ? "1.0.0-rc.1" : "1.0.0";
  const dir = release(t, { version });
  pack(t, dir, `${file}.tgz`, { name: NAMES[file], version, ...fields });
  assert.equal(publish({ dir, tag, run: npm.run }), 1, JSON.stringify(fields));
  assert.deepEqual(npm.calls, []);
  assertOneLine(err, new RegExp(`${file}\\.tgz.*Nothing was published`));
  t.mock.restoreAll();
  return err[0];
}

// T15
test("a private package stops the run before anything is published", (t) => {
  // npm refuses every value that is not false, 0 or empty, not only true.
  for (const [file, value] of [[0, true], [3, true], [0, "false"], [0, 1]]) {
    assert.match(refusedManifest(t, file, { private: value }), /private/);
  }
});

// Publish script: knowable problems rule
test("a package that says it is not private is published", (t) => {
  output(t);
  const npm = fakeNpm();
  const dir = release(t);
  pack(t, dir, "0.tgz", { name: main, version: "1.0.0", private: false });
  assert.equal(publish({ dir, tag: "latest", run: npm.run }), 0);
});

// T12: npm takes the `tag` of a manifest over --tag, so a release candidate could become latest.
test("a manifest that sets its own dist-tag stops the run before anything is published", (t) => {
  assert.match(refusedManifest(t, 0, { tag: "latest" }, "next"), /tag/);
});

// T12, T15, and Publish script: any publishConfig is refused
test("a manifest with a publishConfig or a tag is refused, whatever it holds", (t) => {
  const configs = [
    // npm refuses these two only when it publishes, after the packages before.
    { "provenance-file": true },
    { "provenance-file": "/missing/provenance.json" },
    { provenance: true },
    { registry: REGISTRY },
    { "@logcraft-cli:registry": REGISTRY },
    { tag: "latest" },
    { access: "public" },
    {},
    null,
    false,
    "",
    [],
  ];
  const fields = [
    ...configs.map((publishConfig) => ["publishConfig", { publishConfig }]),
    ["tag", { tag: "latest" }],
    ["tag", { tag: null }],
  ];
  for (const [index, [field, extra]] of fields.entries()) {
    const file = index % 2 === 0 ? 0 : 3;
    const line = refusedManifest(t, file, extra);
    assert.ok(line.includes(`(${NAMES[file]})`), line);
    assert.ok(line.includes(`"${field}"`), line);
  }
});

// T15
test("a manifest that npm cannot read stops the run before anything is published", (t) => {
  assert.match(refusedManifest(t, 0, { main: {} }), /main/);
  assert.match(refusedManifest(t, 0, { readme: 5 }), /readme/);
  // Semantic Versioning allows these two; npm does not.
  assert.match(refusedManifest(t, 0, { version: "99999999999999999999.0.0" }), /version/);
  assert.match(refusedManifest(t, 0, { version: `1.0.0-${"a".repeat(300)}` }), /version/);
});

// Publish script: skip rule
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

// Publish script: reading npm view
test("an npm view that fails without E404 stops the run", (t) => {
  const { err } = output(t);
  // The text mentions E404, but the error code is another one.
  const stderr = "npm error code ECONNREFUSED\nnpm error request to http://E404/ failed\n";
  const npm = fakeNpm({ view: () => ({ status: 1, stdout: "", stderr }) });
  assert.equal(publish({ dir: release(t), tag: "latest", run: npm.run }), 1);
  assert.deepEqual(npm.published, []);
  assertOneLine(err, /npm view failed.*ECONNREFUSED/);
});

// Publish script: reading npm view
test("an E404 quoted inside another npm view error does not count as not published", (t) => {
  output(t);
  for (const lineBreak of ["\r", "\u2028"]) {
    const stderr = `npm error bad response${lineBreak}npm error code E404\n`;
    const npm = fakeNpm({ view: () => ({ status: 1, stdout: "", stderr }) });
    assert.equal(publish({ dir: release(t), tag: "latest", run: npm.run }), 1);
    assert.deepEqual(npm.published, []);
  }
});

/** Runs a release whose last lookup gives `answer`. Every other package is not published. */
function publishWithLastLookup(dir, answer, options = {}) {
  const npm = fakeNpm({ view: (spec) => (spec.startsWith(`${main}@`) ? answer : NOT_FOUND) });
  const status = publish({ dir, tag: "latest", run: npm.run, ...options });
  return { status, published: npm.published };
}

const NPMJS = "Not Found - GET https://registry.npmjs.org/logcraft-cli - Not found";
const NO_LOG = "npm error Log files were not written due to the config logs-max=0";

/** What npm 11 and 12 write when logcraft-cli@1.0.0 does not exist, line by line. */
const report = (reason = NPMJS) => [
  "npm error code E404",
  `npm error 404 ${reason}`,
  "npm error 404",
  "npm error 404  The requested resource 'logcraft-cli@1.0.0' could not be found or you do not have permission to access it.",
  "npm error 404",
  "npm error 404 Note that you can also install from a",
  "npm error 404 tarball, folder, http url, or git url.",
  NO_LOG,
];

/** The same report as npm 10.9 and 11.0 write it, and as npm 10.0 to 10.5 do. */
const report109 = (reason) =>
  report(reason).with(3, "npm error 404  'logcraft-cli@1.0.0' is not in this registry.");
const report100 = (reason) =>
  report109(reason)
    .map((line) => line.replace("npm error", "npm ERR!").replace(/ 404$/, " 404 "))
    .toSpliced(7, 0, "");

const failure = (lines, lineBreak = "\n") => ({
  status: 1,
  stdout: "",
  stderr: lines.map((line) => line + lineBreak).join(""),
});

// Publish script: reading npm view
test("the E404 report of every npm version counts as not published", (t) => {
  output(t);
  const dir = release(t);
  for (const lines of [report, report109, report100]) {
    // The package does not exist; or it does, without this version.
    for (const reason of [NPMJS, "No match found for version 1.0.0"]) {
      for (const lineBreak of ["\n", "\r\n"]) {
        // With and without the line that says that no log file was written.
        for (const written of [lines(reason), lines(reason).slice(0, -1)]) {
          const { status, published } = publishWithLastLookup(dir, failure(written, lineBreak));
          assert.equal(status, 0, written.join("\n"));
          assert.equal(published.length, 7);
        }
      }
    }
  }
});

// Publish script: reading npm view
test("the E404 report of the registry given with --registry counts as not published", (t) => {
  output(t);
  const dir = release(t);
  // The address as given, and as npm writes it: normalised, with the password hidden.
  for (const [registry, written] of [
    ["http://127.0.0.1:4873", "http://127.0.0.1:4873"],
    ["http://127.0.0.1:4873/", "http://127.0.0.1:4873"],
    ["HTTP://LOCALHOST:4873/npm/", "http://localhost:4873/npm"],
    ["http://me:pass@127.0.0.1:4873", "http://me:***@127.0.0.1:4873"],
  ]) {
    for (const reason of [" - no such package available", ""]) {
      const answer = failure(report(`Not Found - GET ${written}/logcraft-cli${reason}`));
      const { status, published } = publishWithLastLookup(dir, answer, { registry });
      assert.equal(status, 0, `${registry} ${reason}`);
      assert.equal(published.length, 7);
    }
  }
});

// Publish script: reading npm view
test("an E404 report with any other line in it does not count as not published", (t) => {
  output(t);
  const others = [
    // A line about npm's log in another form than npm gives it when it writes none.
    `${NO_LOG} econnreset`,
    `${NO_LOG}0`,
    NO_LOG.replace("npm error", "npm error 404"),
    NO_LOG.replace("npm error", "npm ERR!"),
    "npm error Log files were not written due to an error writing to the directory: /home/me/.npm/_logs",
    // Another address, package, version or reason.
    "npm error 404 Not Found - GET https://registry.example/logcraft-cli - Not found",
    "npm error 404 Not Found - GET https://registry.npmjs.org/econnreset/logcraft-cli - Not found",
    "npm error 404 Not Found - GET https://registry.npmjs.org/another-package - Not found",
    "npm error 404 Not Found - GET https://registry.npmjs.org/logcraft-cli - ECONNRESET",
    "npm error 404 Not Found - GET https://registry.npmjs.org/logcraft-cli - Not found econnreset",
    "npm error 404  'another-package@1.0.0' is not in this registry.",
    "npm error 404 No match found for version 9.9.9",
    // Another code, in several forms.
    "npm error code E500",
    "npm error Code e500",
    "npm  error  code  ECONNRESET",
    "npm error\tcode\tE500",
    "npm error code\nnpm error E500",
    "npm error errno ECONNRESET",
    "npm error   code: 'ECONNRESET',",
    '{ "error": { "code" : "E500" } }',
    "npm error network request failed, reason: read ECONNRESET",
    "npm error 404 Not Found\rnpm error code E500",
    "npm error 404 Not Found\u2028npm error code E500",
    "\u001b[31mnpm error code E500\u001b[0m",
    "yarn error code E500",
    "npm warn something else",
    // Lines of a report in another shape than npm gives them.
    " npm error 404",
    "npm error  404",
    "npm error 404 not found",
    "npm ERR! 404 ",
    "404",
  ];
  const dir = release(t);
  for (const other of others) {
    for (const place of [
      (lines, line) => failure(lines.toSpliced(1, 0, line)),
      (lines, line) => failure([line, ...lines]),
      (lines, line) => failure([...lines, line]),
      (lines, line) => ({ ...failure(lines), stdout: line }),
    ]) {
      const answer = place(report(), other);
      const { status, published } = publishWithLastLookup(dir, answer);
      assert.equal(status, 1, JSON.stringify(answer));
      assert.deepEqual(published, []);
    }
  }
});

// Publish script: reading npm view
test("without --registry, a report of another registry stops the run and names the flag", (t) => {
  const { err } = output(t);
  const reason = "Not Found - GET http://127.0.0.1:4873/logcraft-cli - no such package available";
  const { status, published } = publishWithLastLookup(release(t), failure(report(reason)));
  assert.equal(status, 1);
  assert.deepEqual(published, []);
  assertOneLine(err, /logcraft-cli@1\.0\.0: npm view failed.*another registry.*--registry/);
});

// Publish script: reading npm view
test("an E404 report that names a log file does not count as not published", (t) => {
  output(t);
  const dir = release(t);
  const name = "2026-12-27T07_45_03_907Z-debug-0.log";
  // The folder npm was told to use, and others.
  for (const folder of [undefined, tmpdir(), "/home/me/.npm/_logs", "/tmp/***/_logs"]) {
    const npm = fakeNpm({
      view: (spec, env) => {
        if (!spec.startsWith(`${main}@`)) return NOT_FOUND;
        const path = join(folder ?? env.npm_config_logs_dir, name);
        return failure(report().with(-1, `npm error A complete log of this run can be found in: ${path}`));
      },
    });
    assert.equal(publish({ dir, tag: "latest", run: npm.run }), 1, folder);
    assert.deepEqual(npm.published, []);
  }
});

// The variables that name the temporary directory, as they are before any test.
const TEMP_VARIABLES = ["TMPDIR", "TEMP", "TMP"].map((name) => [name, process.env[name]]);

/** Makes `dir` the temporary directory of the system until the test ends. */
function useTempDir(t, dir) {
  t.after(() => {
    for (const [name, value] of TEMP_VARIABLES) {
      if (value === undefined) delete process.env[name];
      else process.env[name] = value;
    }
  });
  for (const [name] of TEMP_VARIABLES) process.env[name] = dir;
}

/** What npm says at the end about its log: it writes `***` for a UUID in a path. */
function aboutLog(env) {
  if (env.npm_config_logs_max === "0") return NO_LOG;
  const path = join(env.npm_config_logs_dir, "2026-12-27T07_45_03_907Z-debug-0.log");
  const hidden = path.replace(/[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}/g, "***");
  return `npm error A complete log of this run can be found in: ${hidden}`;
}

// T14, and Publish script: reading npm view
test("a lookup gives the same answer whatever the path of the temporary directory", (t) => {
  output(t);
  const dir = release(t);
  const parent = tempDir(t);
  for (const name of ["plain", "3f2c9a54-1b7e-4c21-9d0a-5e6f7a8b9c0d", "with a space"]) {
    const temporary = join(parent, name);
    mkdirSync(temporary);
    useTempDir(t, temporary);
    const npm = fakeNpm({
      view: (spec, env) =>
        spec.startsWith(`${main}@`) ? failure(report().with(-1, aboutLog(env))) : NOT_FOUND,
    });
    assert.equal(publish({ dir, tag: "latest", run: npm.run }), 0, name);
    assert.equal(npm.published.length, 7);
  }
});

// Without a folder of its own, npm deletes the user's logs from its default one.
// Publish script: reading npm view
test("every lookup turns npm's log file off and gives npm an empty log folder of its own", (t) => {
  output(t);
  const dir = release(t);
  const temporary = tempDir(t);
  useTempDir(t, temporary);
  const folders = [];
  const npm = fakeNpm({
    view: (spec, env) => {
      assert.equal(env.npm_config_logs_max, "0");
      assert.equal(dirname(env.npm_config_logs_dir ?? ""), temporary);
      assert.deepEqual(readdirSync(env.npm_config_logs_dir), []);
      folders.push(env.npm_config_logs_dir);
      return NOT_FOUND;
    },
  });
  assert.equal(publish({ dir, tag: "latest", run: npm.run }), 0);
  assert.equal(new Set(folders).size, 7);
});

// Publish script: reading npm view
test("the log folder of a lookup is removed, also when the lookup fails or throws", (t) => {
  output(t);
  const dir = release(t);
  const temporary = tempDir(t);
  useTempDir(t, temporary);
  let used;
  const lookUp = (view) => {
    used = 0;
    const npm = fakeNpm({
      view: (spec, env) => {
        // Something is in it, as an npm that logs all the same would leave it.
        writeFileSync(join(env.npm_config_logs_dir, "npm.log"), "");
        used += 1;
        return view();
      },
    });
    return publish({ dir, tag: "latest", run: npm.run });
  };
  assert.equal(lookUp(() => NOT_FOUND), 0);
  assert.equal(used, 7);
  assert.deepEqual(readdirSync(temporary), []);

  assert.equal(lookUp(() => ({ status: 1, stdout: "", stderr: "npm error code E500\n" })), 1);
  assert.equal(used, 1);
  assert.deepEqual(readdirSync(temporary), []);

  const broken = () => {
    throw new Error("npm broke");
  };
  assert.throws(() => lookUp(broken), /npm broke/);
  assert.equal(used, 1);
  assert.deepEqual(readdirSync(temporary), []);
});

// Publish script: reading npm view
test("without a place for the log folder, the run stops before npm is started", (t) => {
  const { err } = output(t);
  const npm = fakeNpm();
  const dir = release(t);
  useTempDir(t, join(dir, "missing-s3cret"));
  // The tarballs are read without the temporary directory.
  assert.equal(publish({ dir, tag: "latest", run: npm.run }), 1);
  assert.deepEqual(npm.calls, []);
  assert.deepEqual(err, [
    "publish: cannot create a folder for npm's log in the temporary directory of the system. Check that TMPDIR (TEMP on Windows) names one that can be written to. Nothing was published.",
  ]);
});

// Publish script: reading npm view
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

// Publish script: reading npm view
test("npm settings of the user do not change how a lookup is reported", (t) => {
  output(t);
  const user = {
    npm_config_json: "true",
    NPM_CONFIG_LOGLEVEL: "silly",
    "npm_config_update-notifier": "true",
    "NPM_CONFIG_LOGS-DIR": "/tmp/econnreset",
    NPM_CONFIG_LOGS_MAX: "10",
  };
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
    .filter(([name]) => /^npm_config_(json|loglevel|logs_max|update_notifier)$/.test(name));
  const logFolders = Object.entries(environments[0]).filter(([name]) => /logs.dir$/i.test(name));
  assert.equal(logFolders.length, 1);
  assert.notEqual(logFolders[0][1], "/tmp/econnreset");
  assert.deepEqual(settings.sort(), [
    ["npm_config_json", "false"],
    ["npm_config_loglevel", "error"],
    ["npm_config_logs_max", "0"],
    ["npm_config_update_notifier", "false"],
  ]);
});

// Publish script: reading npm view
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

// Publish script: reading npm view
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

// Publish script: npm view arguments
test("the registry is asked for the version of every package", (t) => {
  output(t);
  const npm = fakeNpm();
  assert.equal(publish({ dir: release(t), tag: "latest", run: npm.run }), 0);
  assert.deepEqual(npm.calls.filter(([verb]) => verb === "view"), lookups());
});

// Publish script: --registry rule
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
// Publish script: starting npm on Windows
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

// Publish script: Windows fallback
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

// Publish script: starting npm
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
  const characters = ["%", "!", "\u007f", "\u0080", "\u0085", "\u009f", "\u2028", "\u2029", "\u200b", "\u202e"];
  // Windows itself allows none of these in a file name.
  if (process.platform !== "win32") characters.push('"', "\u0001", "\t", "\n", "\r", "\u001f");
  const names = characters.map((character) => `0${character}x.tgz`);
  for (const name of names) {
    const { spawn, started } = fakeSpawn();
    const dir = release(t);
    // The main tarball is the last of the publish order: a late check would come after the others.
    renameSync(join(dir, "0.tgz"), join(dir, name));
    assert.equal(publish({ dir, tag: "latest", registry: REGISTRY, spawn, ...options }), 1);
    assert.deepEqual(started, [], JSON.stringify(name));
    assert.match(err.at(-1), /Windows/);
    assert.doesNotMatch(err.at(-1), /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/u);
  }
});

const onlyWindows = {
  skip: process.platform !== "win32" && "needs cmd.exe and npm.cmd, which only Windows has",
};

// Publish script: Windows fallback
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

// Publish script: missing flag rule
test("a missing --tag exits 2 and is named", (t) => {
  const { status, stderr } = cli(t, ["--dir", "x"]);
  assert.equal(status, 2);
  assert.match(stderr, /--tag/);
});

// Publish script: missing flag rule
test("a missing --dir exits 2 and is named", (t) => {
  const { status, stderr } = cli(t, ["--tag", "next"]);
  assert.equal(status, 2);
  assert.match(stderr, /--dir/);
});

// Publish script: --tag rule
test("a tag other than latest or next exits 2", (t) => {
  const { status, stderr } = cli(t, ["--dir", "x", "--tag", "beta"]);
  assert.equal(status, 2);
  assert.match(stderr, /--tag must be latest or next/);
});

// npm ignores a registry it cannot parse and publishes to the public one instead.
// Publish script: --registry rule
test("a --registry that is not a URL exits 2", (t) => {
  for (const registry of ["", "localhost:4873"]) {
    const { status, stderr } = cli(t, ["--dir", "x", "--tag", "next", "--registry", registry]);
    assert.equal(status, 2);
    assert.match(stderr, /--registry/);
  }
});

// Planted in everything that comes from outside. The script must never print it, nor half of it.
const SECRET = "s3cret-half0ther";
const assertNoSecret = (text) => assert.doesNotMatch(text, /s3cret|half0ther/i);

// Texts of npm that hold a credential, some of them cut up by what surrounds or splits it.
const LEAKS = [
  SECRET,
  `npm error request to https://user:${SECRET}@registry.example/x failed`,
  "npm error request to https://user:s3cret half0ther@registry.example/x failed",
  "npm error token npm_s3cret\u0000half0ther is expired",
  "npm error \u001b[31mnpm_s3cret\u001b[0mhalf0ther",
  `npm error //registry.example/:_authToken          =          ${SECRET}`,
  `npm error Authorization: Bearer\nnpm error ${SECRET}`,
  `npm error code ${SECRET}`,
  `npm error code E403 ${SECRET}`,
  `npm error code\nnpm error ${SECRET}`,
  `npm error code E403\r${SECRET}`,
];

// Publish script: what it may print
test("what npm says is not printed, only its exit status and error codes", (t) => {
  const { out, err } = output(t);
  const dir = release(t);
  const publishWith = (npm) => {
    assert.equal(publish({ dir, tag: "latest", run: npm.run }), 1);
    return err.at(-1);
  };
  const refused = (text) => ({ status: 7, stdout: text, stderr: `npm error code E401\n${text}\n` });
  const lookup = (text) => publishWith(fakeNpm({ view: () => refused(text) }));
  const answer = (text) => publishWith(fakeNpm({ view: () => ({ status: 0, stdout: text, stderr: "" }) }));
  const publishing = (text) => publishWith(fakeNpm({ publish: () => refused(text) }));

  assert.match(lookup(""), /darwin-arm64@1\.0\.0: npm view failed.*exit status 7.*E401.*not shown.*credentials/);
  assert.match(publishing(""), /darwin-arm64@1\.0\.0: npm publish failed.*exit status 7.*E401.*not shown.*credentials/);
  for (const text of LEAKS) {
    // The same line as without the text: nothing of it gets through in any form.
    assert.equal(lookup(text), lookup(""));
    assert.equal(answer(text), answer("something else"));
    assert.equal(publishing(text), publishing(""));
  }
  assertNoSecret([...out, ...err].join("\n"));
});

// Publish script: what it may print
test("a manifest that is refused is not quoted", (t) => {
  const { err } = output(t);
  const run = fakeNpm();
  const manifests = [
    { name: SECRET, version: "1.0.0" },
    { name: main, version: SECRET },
    { name: main, version: `1.0.0+${SECRET}` },
    SECRET,
  ];
  for (const manifest of manifests) {
    const dir = release(t);
    pack(t, dir, "0.tgz", manifest);
    assert.equal(publish({ dir, tag: "latest", run: run.run }), 1);
    assert.match(err.at(-1), /0\.tgz/);
  }
  assert.deepEqual(run.calls, []);
  assertNoSecret(err.join("\n"));
});

// Publish script: what it may print
test("a manifest that is not JSON is refused and not quoted", (t) => {
  const { err } = output(t);
  const npm = fakeNpm();
  const dir = release(t);
  packText(t, dir, "0.tgz", `${SECRET} {`);
  assert.equal(publish({ dir, tag: "latest", run: npm.run }), 1);
  assert.deepEqual(npm.calls, []);
  assertOneLine(err, /0\.tgz.*package\/package\.json.*JSON/);
  assertNoSecret(err[0]);
});

// Publish script: what it may print
test("a version that looks like a credential is printed as it is", (t) => {
  const { out } = output(t);
  for (const version of ["1.0.0-token", "1.0.0-eyJhbGciOi.eyJzdWIi.c2ln", "1.0.0-npm-abc"]) {
    const npm = fakeNpm({
      view: (spec) => (spec.startsWith(main) ? { ...NOT_FOUND } : { status: 0, stdout: version, stderr: "" }),
    });
    assert.equal(publish({ dir: release(t, { version }), tag: "next", run: npm.run }), 0);
    assert.deepEqual(out.splice(0), [
      ...NAMES.slice(1).map((name) => `${name}@${version}: already published, skipping`),
      `${main}@${version}: published under next`,
    ]);
  }
});

// Publish script: what it may print
test("a wrong command line exits 2 and is not quoted", (t) => {
  const wrong = [
    ["--registry", `ftp://user:${SECRET}@registry.example`],
    ["--registry", `user:${SECRET}@registry.example`],
    ["--registry", `https://user:${SECRET}/x@registry.example`],
    ["--registry", REGISTRY, `user:${SECRET}@registry.example`],
    ["--tag", SECRET],
    ["--dir", `https://user:${SECRET}@registry.example`],
    [`--${SECRET}`],
    [`--${SECRET}=${SECRET}`],
    [`-${SECRET}`],
  ];
  for (const args of wrong) {
    const { status, stdout, stderr } = cli(t, ["--dir", "x", "--tag", "next", ...args]);
    assert.equal(status, 2, args.join(" "));
    assert.match(stderr, /^publish: [^\n]*Usage: [^\n]*\n$/);
    assertNoSecret(stdout + stderr);
  }
});

// Publish script: missing flag rule
test("a flag without its value exits 2 and is named", (t) => {
  for (const [flag, args] of [
    ["--tag", ["--dir", "x", "--tag"]],
    ["--dir", ["--dir", "--tag", "next"]],
    ["--registry", ["--dir", "x", "--tag", "next", "--registry"]],
  ]) {
    const { status, stderr } = cli(t, args);
    assert.equal(status, 2);
    assert.match(stderr, new RegExp(`^publish: ${flag} [^\\n]*\\n$`));
  }
});

/** Makes the given standard streams terminals, and the others not. */
function terminal(t, ...names) {
  for (const name of ["stdin", "stdout", "stderr"]) {
    const before = Object.getOwnPropertyDescriptor(process[name], "isTTY");
    Object.defineProperty(process[name], "isTTY", { configurable: true, value: names.includes(name) });
    t.after(() => {
      delete process[name].isTTY;
      if (before) Object.defineProperty(process[name], "isTTY", before);
    });
  }
}

/** Publishes with a `spawnSync` whose `npm publish` fails, and returns the `stdio` of each start. */
function failingPublish(t) {
  const stdio = { view: [], publish: [] };
  const spawn = (command, args, options) => {
    stdio[args[0]].push(options.stdio);
    if (args[0] === "view") return NOT_FOUND;
    // What the child writes to an inherited stream never comes back.
    if (options.stdio === "inherit") return { status: 1, stdout: null, stderr: null };
    return { status: 1, stdout: SECRET, stderr: `npm error code EOTP\nnpm error ${SECRET}\n` };
  };
  const options = { dir: release(t), tag: "latest", registry: REGISTRY, platform: "linux" };
  assert.equal(publish({ ...options, spawn }), 1);
  return stdio;
}

const CAPTURED = ["ignore", "pipe", "pipe"];

// Publish script: terminal rule
test("in a terminal, npm publish gets the terminal, to ask for a one-time password", (t) => {
  const { out, err } = output(t);
  terminal(t, "stdin", "stderr");
  assert.deepEqual(failingPublish(t), { view: Array(7).fill(CAPTURED), publish: ["inherit"] });
  assert.deepEqual(out, []);
  assertOneLine(err, /^publish: @logcraft-cli\/darwin-arm64@1\.0\.0: npm publish failed.*exit status 1/);
});

// Publish script: terminal rule
test("without a terminal, what npm publish writes is captured and not shown", (t) => {
  const { out, err } = output(t);
  for (const names of [[], ["stdin"], ["stderr"], ["stdin", "stdout"]]) {
    terminal(t, ...names);
    assert.deepEqual(failingPublish(t), { view: Array(7).fill(CAPTURED), publish: [CAPTURED] });
    assert.match(err.at(-1), /npm publish failed.*exit status 1.*EOTP.*not shown/);
  }
  assertNoSecret([...out, ...err].join("\n"));
});

// Publish script: stop at the first failure
test("an npm that cannot be started stops the run", (t) => {
  const { err } = output(t);
  const dir = release(t);
  const missing = Object.assign(new Error(`spawnSync ${SECRET} ENOENT`), { code: "ENOENT" });
  const refused = new TypeError(`The argument is wrong. Received '${SECRET}'`);
  for (const spawn of [
    () => ({ status: null, stdout: null, stderr: null, error: missing }),
    () => {
      throw refused;
    },
  ]) {
    assert.equal(publish({ dir, tag: "latest", registry: REGISTRY, spawn }), 1);
    assert.match(err.at(-1), /npm view failed.*npm (?:was not found|could not be started)/);
  }
  assertNoSecret(err.join("\n"));
});

// Node refuses to start a program with such an argument, and its error quotes the argument.
// Publish script: what it may print
test("a registry with a control character is refused without printing it", (t) => {
  const { err } = output(t);
  const registry = `https://user:${SECRET}@registry.example/\0`;
  assert.equal(publish({ dir: release(t), tag: "latest", registry }), 2);
  assertOneLine(err, /--registry must be a full URL/);
  assertNoSecret(err[0]);
});

// Publish script: Windows fallback
test("a registry that Windows cannot take is refused and not quoted", (t) => {
  const { err } = output(t);
  const { options } = windows(t, { npmBesideNode: false });
  const { spawn, started } = fakeSpawn();
  const dir = release(t);
  for (const registry of [`https://user:${SECRET}%21@registry.example`, `https://u:${SECRET} %@r.example`]) {
    assert.equal(publish({ dir, tag: "latest", registry, spawn, ...options }), 1);
    assert.deepEqual(started, []);
    assert.match(err.at(-1), /--registry.*Windows/);
  }
  assertNoSecret(err.join("\n"));
});

// Publish script: --dir rule
test("a directory that cannot be read exits 1 and is named", (t) => {
  const { status, stderr } = cli(t, ["--dir", "/missing/tarballs", "--tag", "next"]);
  assert.equal(status, 1);
  assert.match(stderr, /\/missing\/tarballs/);
});

const linkParent = {
  skip: process.platform === "win32" && "Windows itself drops `link/..` from a path as text",
};

/**
 * Two releases with the same file names: 1.0.0 in `actual/out`, and 2.0.0 in `out`, which has
 * one more file. `dir` names the first one for the operating system, and the second one when
 * `alias/..` is dropped as text, as join() would do here.
 */
function releaseBehindLink(t) {
  const root = tempDir(t);
  const named = join(root, "actual", "out");
  const other = join(root, "out");
  mkdirSync(join(root, "actual", "child"), { recursive: true });
  symlinkSync(join("actual", "child"), join(root, "alias"));
  for (const [dir, version] of [[named, "1.0.0"], [other, "2.0.0"]]) {
    mkdirSync(dir);
    NAMES.forEach((name, index) => pack(t, dir, `${index}.tgz`, { name, version }));
  }
  writeFileSync(join(other, "7.tgz"), "not an archive");
  return { dir: `${root}/alias/../out`, named };
}

// Publish script: the directory
test("--dir through link/.. publishes the tarballs the operating system finds there", linkParent, (t) => {
  output(t);
  const { dir, named } = releaseBehindLink(t);
  const npm = fakeNpm();
  assert.equal(publish({ dir, tag: "latest", run: npm.run }), 0);
  const publishes = [1, 2, 3, 4, 5, 6, 0].map((index) =>
    ["publish", join(named, `${index}.tgz`), "--access", "public", "--tag", "latest"],
  );
  assert.deepEqual(npm.calls, [...lookups(), ...publishes]);
});

// Publish script: the directory. "Remove it" must not send the reader to the other directory.
test("a refused tarball behind link/.. is named by the path that was given", linkParent, (t) => {
  const { err } = output(t);
  const npm = fakeNpm();
  const { dir, named } = releaseBehindLink(t);
  const refuse = () => {
    assert.equal(publish({ dir, tag: "latest", run: npm.run }), 1);
    return err.at(-1);
  };
  pack(t, named, "3.tgz", { name: "unknown", version: "1.0.0" });
  assert.ok(refuse().startsWith(`publish: ${dir}/3.tgz holds a package`), err.at(-1));
  pack(t, named, "3.tgz", { name: NAMES[3], version: "1.0.0", private: true });
  assert.ok(refuse().startsWith(`publish: ${dir}/3.tgz (${NAMES[3]}): `), err.at(-1));
  packText(t, named, "3.tgz", "{");
  assert.ok(refuse().startsWith(`publish: ${dir}/3.tgz: cannot read package/package.json`), err.at(-1));
  assert.deepEqual(npm.calls, []);
});

// Publish script: --dir rule
test("a --dir that goes through a file exits 1 and says it is not a directory", linkParent, (t) => {
  const { err } = output(t);
  const npm = fakeNpm();
  const dir = release(t);
  // realpath on macOS takes the second one for the directory of the file.
  for (const path of [join(dir, "0.tgz"), `${dir}/0.tgz/..`]) {
    assert.equal(publish({ dir: path, tag: "latest", run: npm.run }), 1);
    assert.equal(
      err.at(-1),
      `publish: cannot read the directory ${path}: it is not a directory. Nothing was published.`,
    );
  }
  assert.deepEqual(npm.calls, []);
});

const posix = {
  skip:
    process.platform === "win32" &&
    "the stand-in for npm is a script with a shebang, which Windows cannot start",
};

// Publish script: starting npm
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
test("a failure of npm exits 1 with its status and code on one line", posix, (t) => {
  const npm = `console.error("npm error code E500\\nnpm error first\\rsecond\\u2028third");
  process.exit(1);`;
  const { status, stdout, stderr } = cli(t, ["--dir", release(t), "--tag", "latest"], npm);
  assert.equal(status, 1);
  assert.equal(stdout, "");
  assert.match(stderr, /^[^\r\n\u2028]*npm view failed[^\r\n\u2028]*exit status 1[^\r\n\u2028]*E500[^\r\n\u2028]*\n$/);
  assert.doesNotMatch(stderr, /first|second|third/);
});
