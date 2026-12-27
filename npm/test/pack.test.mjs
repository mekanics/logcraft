// The packer: what it writes from release archives, and what it refuses to pack.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  chmodSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  realpathSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, dirname, join, resolve } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const PACKER = fileURLToPath(new URL("../pack.mjs", import.meta.url));
const { targets, notShipped } = JSON.parse(
  readFileSync(new URL("../targets.json", import.meta.url), "utf8"),
);
const PLATFORM_PACKAGES = Object.values(targets).map((target) => target.package);
const ALL_PACKAGES = ["logcraft-cli", ...PLATFORM_PACKAGES];

/** Its real path, because the packer prints real paths and the macOS temp directory is a link. */
function tempDir(t) {
  const dir = realpathSync(mkdtempSync(join(tmpdir(), "logcraft-pack-test-")));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  return dir;
}

function run(command, args, options = {}) {
  const result = spawnSync(command, args, { encoding: "utf8", ...options });
  assert.equal(result.status, 0, `${command} ${args.join(" ")}: ${result.error ?? result.stderr}`);
  return result.stdout;
}

const pack = (args, env = {}) =>
  spawnSync(process.execPath, [PACKER, ...args], {
    encoding: "utf8",
    env: { ...process.env, ...env },
  });

const fakeBinary = (target) => `fake logcraft for ${target}\n`;

/**
 * A release as dist leaves it: one archive and one `.sha256` per target, and the plan.
 * Like the real ones, a `.tar.gz` holds its files in a directory and a `.zip` at the top level.
 * `putExecutable(path, target)` replaces how the executable is written before archiving.
 */
function buildRelease(t, { version = "1.2.3", putExecutable } = {}) {
  const root = tempDir(t);
  const dist = join(root, "dist");
  mkdirSync(dist);
  const write =
    putExecutable ?? ((path, target) => writeFileSync(path, fakeBinary(target), { mode: 0o755 }));

  const artifacts = {};
  for (const target of [...Object.keys(targets), ...Object.keys(notShipped)]) {
    const windows = target.includes("-windows-");
    const exe = windows ? "logcraft.exe" : "logcraft";
    const stem = `logcraft-${target}`;
    const name = `${stem}${windows ? ".zip" : ".tar.gz"}`;
    const staged = join(root, "staged", stem);
    mkdirSync(staged, { recursive: true });
    writeFileSync(join(staged, "LICENSE"), "license\n");
    write(join(staged, exe), target);
    if (windows) run("zip", ["-q", "-r", join(dist, name), "."], { cwd: staged });
    else run("tar", ["-czf", join(dist, name), "-C", dirname(staged), stem]);

    const digest = createHash("sha256").update(readFileSync(join(dist, name))).digest("hex");
    writeFileSync(join(dist, `${name}.sha256`), `${digest} *${name}\n\n`);
    artifacts[name] = {
      name,
      kind: "executable-zip",
      target_triples: [target],
      checksum: `${name}.sha256`,
      assets: [
        { name: "LICENSE", path: "LICENSE", kind: "license" },
        { name: "logcraft", path: exe, kind: "executable" },
      ],
    };
    artifacts[`${name}.sha256`] = {
      name: `${name}.sha256`,
      kind: "checksum",
      target_triples: [target],
    };
  }

  const plan = {
    releases: [{ app_name: "logcraft", app_version: version, artifacts: Object.keys(artifacts) }],
    artifacts,
  };
  const out = join(root, "out");
  return {
    dist,
    out,
    plan,
    artifact: (target) =>
      Object.values(artifacts).find(
        ({ kind, target_triples }) => kind === "executable-zip" && target_triples[0] === target,
      ),
    pack(env) {
      const planFile = join(root, "dist-manifest.json");
      writeFileSync(planFile, JSON.stringify(plan));
      return pack(["--dist", dist, "--plan", planFile, "--out", out], env);
    },
  };
}

/**
 * Replaces the `.tar.gz` of one target by one with its files at the top level, checksum
 * included. `put(dir)` writes the files; the plan then names `exe` as the executable.
 */
function repackFlat(t, release, target, exe, put) {
  const { name, checksum, assets } = release.artifact(target);
  const staged = tempDir(t);
  put(staged);
  const archive = join(release.dist, name);
  run("tar", ["-czf", archive, "-C", staged, ...readdirSync(staged)]);
  const digest = createHash("sha256").update(readFileSync(archive)).digest("hex");
  writeFileSync(join(release.dist, checksum), `${digest} *${name}\n`);
  assets.find(({ kind }) => kind === "executable").path = exe;
}

const manifest = (out, name) =>
  JSON.parse(readFileSync(join(out, "packages", name, "package.json"), "utf8"));

const tarballName = (name, version) => `${name.replace("@", "").replace("/", "-")}-${version}.tgz`;

const tarballs = (out) =>
  existsSync(out)
    ? readdirSync(out)
        .filter((file) => file.endsWith(".tgz"))
        .sort()
    : [];

function assertPacked(result) {
  assert.equal(result.status, 0, result.stderr);
}

/** Every path below `dir` with the bytes of each file. */
const snapshot = (dir) =>
  Object.fromEntries(
    readdirSync(dir, { recursive: true, withFileTypes: true }).map((entry) => {
      const path = join(entry.parentPath, entry.name);
      return [path, entry.isFile() ? readFileSync(path, "latin1") : null];
    }),
  );

/** Exit 1, one line on stderr that contains every `named` text. */
function assertOneLineFailure(result, ...named) {
  assert.equal(result.status, 1, `stdout: ${result.stdout}\nstderr: ${result.stderr}`);
  assert.match(result.stderr, /^[^\p{Cc}\p{Zl}\p{Zp}]+\n$/u);
  for (const text of named) {
    assert.ok(result.stderr.includes(text), `${JSON.stringify(result.stderr)} names ${text}`);
  }
}

/** A one-line failure that leaves no tarball. */
function assertRefused(result, out, ...named) {
  assertOneLineFailure(result, ...named);
  assert.deepEqual(tarballs(out), []);
}

// T8
test("every package, and every pin of the main package, has the version of the plan", (t) => {
  const release = buildRelease(t, { version: "1.2.3" });
  assertPacked(release.pack());

  for (const name of ALL_PACKAGES) {
    assert.equal(manifest(release.out, name).name, name);
    assert.equal(manifest(release.out, name).version, "1.2.3");
  }
  assert.deepEqual(
    manifest(release.out, "logcraft-cli").optionalDependencies,
    Object.fromEntries(PLATFORM_PACKAGES.map((name) => [name, "1.2.3"])),
  );
});

// T8
test("the main package installs the launcher as logcraft and as logcraft-cli", (t) => {
  const release = buildRelease(t);
  assertPacked(release.pack());
  assert.deepEqual(manifest(release.out, "logcraft-cli").bin, {
    logcraft: "bin/logcraft.js",
    "logcraft-cli": "bin/logcraft.js",
  });

  // The packed launcher runs from the tarball alone, without the repository around it.
  const dir = tempDir(t);
  run("tar", ["-xzf", join(release.out, "logcraft-cli-1.2.3.tgz"), "-C", dir]);
  const launcher = spawnSync(process.execPath, [join(dir, "package/bin/logcraft.js")], {
    encoding: "utf8",
    env: { ...process.env, LOGCRAFT_BINARY: "" },
  });
  assert.equal(launcher.status, 127);
  assert.match(launcher.stderr, /^logcraft-cli: /);
});

// T8
test("seven tarballs are written, and stdout names each with its package", (t) => {
  const release = buildRelease(t, { version: "1.2.3-rc.1" });
  const result = release.pack();
  assertPacked(result);

  const expected = ALL_PACKAGES.map((name) => tarballName(name, "1.2.3-rc.1"));
  assert.deepEqual(tarballs(release.out), [...expected].sort());
  assert.deepEqual(
    result.stdout.trimEnd().split("\n").sort(),
    ALL_PACKAGES.map(
      (name, index) => `packed ${name}@1.2.3-rc.1 ${join(release.out, expected[index])}`,
    ).sort(),
  );
});

// T9
test("each platform tarball holds the executable of its own target, mode 755", (t) => {
  const release = buildRelease(t);
  assertPacked(release.pack());

  for (const [target, { package: name, exe }] of Object.entries(targets)) {
    const tarball = join(release.out, tarballName(name, "1.2.3"));
    const entry = `package/bin/${exe}`;
    assert.equal(run("tar", ["-xOzf", tarball, entry]), fakeBinary(target));
    const listing = run("tar", ["-tvzf", tarball]).split("\n");
    assert.match(
      listing.find((line) => line.endsWith(entry)),
      /^-rwxr-xr-x/,
    );
  }
});

// Packer interface: generated manifests
test("the manifests have exactly the fields of the interface", (t) => {
  const release = buildRelease(t);
  assertPacked(release.pack());
  const shared = {
    version: "1.2.3",
    files: ["bin", "README.md", "LICENSE"],
    license: "MIT",
    repository: {
      type: "git",
      url: "git+https://github.com/mekanics/logcraft.git",
      directory: "npm",
    },
  };

  assert.deepEqual(manifest(release.out, "logcraft-cli"), {
    ...shared,
    name: "logcraft-cli",
    description: "Conflict-free changelog management for teams",
    homepage: "https://mekanics.github.io/logcraft/",
    bin: { logcraft: "bin/logcraft.js", "logcraft-cli": "bin/logcraft.js" },
    engines: { node: ">=18" },
    optionalDependencies: Object.fromEntries(PLATFORM_PACKAGES.map((name) => [name, "1.2.3"])),
  });
  for (const { package: name, os, cpu } of Object.values(targets)) {
    const { description, ...fields } = manifest(release.out, name);
    assert.match(description, /^The logcraft binary for .+\. Install logcraft-cli instead\.$/);
    // Without libc, pnpm 11.6 and later takes it from "musl" in the name and skips the package on
    // glibc systems. The static binary runs on both.
    const libc = os === "linux" ? { libc: ["glibc", "musl"] } : {};
    const platform = { os: [os], cpu: [cpu], ...libc, preferUnplugged: true };
    assert.deepEqual(fields, { ...shared, name, ...platform });
  }
});

// T9
test("an archive that does not match its checksum is refused by name", (t) => {
  const release = buildRelease(t);
  const { name } = release.artifact("x86_64-unknown-linux-musl");
  const archive = join(release.dist, name);
  const bytes = readFileSync(archive);
  bytes[4] ^= 1; // the modification time in the gzip header: tar still extracts the archive
  writeFileSync(archive, bytes);
  run("tar", ["-tzf", archive]);
  assertRefused(release.pack(), release.out, `"${name}" does not match its checksum`);
});

// T9
test("a checksum file without a digest is refused", (t) => {
  const release = buildRelease(t);
  const { checksum } = release.artifact("aarch64-apple-darwin");
  writeFileSync(join(release.dist, checksum), "\n");
  assertRefused(release.pack(), release.out, checksum);
});

// T9
test("an archive without the executable of the plan is refused by name", (t) => {
  const release = buildRelease(t);
  const artifact = release.artifact("aarch64-apple-darwin");
  artifact.assets.find(({ kind }) => kind === "executable").path = "renamed";
  assertRefused(release.pack(), release.out, artifact.name, "renamed");
});

// T9
test("a link in place of the executable is refused, not followed out of the archive", (t) => {
  const outside = join(tempDir(t), "outside");
  writeFileSync(outside, "not from the archive\n");
  const release = buildRelease(t, {
    putExecutable: (path, target) =>
      target === "aarch64-apple-darwin"
        ? symlinkSync(outside, path)
        : writeFileSync(path, fakeBinary(target)),
  });
  assertRefused(release.pack(), release.out, release.artifact("aarch64-apple-darwin").name);
});

// T9
test("a top-level executable named like its archive is packed", (t) => {
  const release = buildRelease(t);
  const target = "aarch64-apple-darwin";
  const exe = `logcraft-${target}`;
  repackFlat(t, release, target, exe, (dir) => {
    writeFileSync(join(dir, exe), "named like the archive\n", { mode: 0o755 });
    writeFileSync(join(dir, "LICENSE"), "license\n");
  });
  assertPacked(release.pack());
  assert.equal(tarballs(release.out).length, 7);
  const tarball = join(release.out, tarballName(targets[target].package, "1.2.3"));
  assert.equal(run("tar", ["-xOzf", tarball, "package/bin/logcraft"]), "named like the archive\n");
});

// T9
test("a top-level link named like the archive is refused, not followed", (t) => {
  const target = "aarch64-apple-darwin";
  const stem = `logcraft-${target}`;
  const outside = join(tempDir(t), "outside");
  writeFileSync(outside, "not from the archive\n");
  for (const [destination, exe] of [
    [outside, stem], // the link is the executable
    ["logcraft", stem],
    [".", "logcraft"], // the link is the directory around the executable
  ]) {
    const release = buildRelease(t);
    repackFlat(t, release, target, exe, (dir) => {
      writeFileSync(join(dir, "logcraft"), "the executable\n", { mode: 0o755 });
      symlinkSync(destination, join(dir, stem));
    });
    assertRefused(release.pack(), release.out, release.artifact(target).name);
  }
});

// T9
test("an archive name that leaves the dist directory is refused", (t) => {
  const release = buildRelease(t);
  const artifact = release.artifact("aarch64-apple-darwin");
  artifact.name = `../dist/${artifact.name}`;
  assertRefused(release.pack(), release.out, artifact.name);
});

// T9
test("an executable path that only names a member once normalized is refused", (t) => {
  for (const [target, path] of [
    ["aarch64-apple-darwin", "/logcraft"],
    ["x86_64-pc-windows-msvc", "../logcraft.exe"],
    ["aarch64-apple-darwin", "./logcraft"],
    ["aarch64-apple-darwin", "LICENSE/../logcraft"],
    ["aarch64-apple-darwin", "../../logcraft"],
    ["x86_64-pc-windows-msvc", "C:logcraft.exe"],
    ["x86_64-pc-windows-msvc", ".\\logcraft.exe"],
    ["aarch64-apple-darwin", "LOGCRAFT"], // the same file on a case-insensitive disk
  ]) {
    const release = buildRelease(t);
    const { name, assets } = release.artifact(target);
    assets.find(({ kind }) => kind === "executable").path = path;
    assertRefused(release.pack(), release.out, name, JSON.stringify(path));
  }
});

// T10
test("a mapped target without an archive in the plan is refused by name", (t) => {
  const release = buildRelease(t);
  const target = "aarch64-pc-windows-msvc";
  const { name } = release.artifact(target);
  delete release.plan.artifacts[name];
  release.plan.releases[0].artifacts = release.plan.releases[0].artifacts.filter(
    (id) => id !== name,
  );
  assertRefused(release.pack(), release.out, target);
});

// T10
test("no tarball stays behind when npm fails on a later package", (t) => {
  const release = buildRelease(t);
  const shim = tempDir(t);
  // Packs for real until it reaches this package, so tarballs exist when it fails.
  writeFileSync(
    join(shim, "npm"),
    `#!/bin/sh
case "$PWD" in */win32-x64) echo "npm error boom" >&2; exit 1 ;; esac
PATH="\${PATH#*:}" exec npm "$@"
`,
  );
  chmodSync(join(shim, "npm"), 0o755);
  const result = release.pack({ PATH: `${shim}${delimiter}${process.env.PATH}` });
  assertRefused(result, release.out, targets["x86_64-pc-windows-msvc"].package, "boom");
});

// Packer interface: the packer owns <out>
test("a refused plan leaves no tarball of an earlier run in the same directory", (t) => {
  const release = buildRelease(t);
  assertPacked(release.pack());
  release.plan.releases.push({ ...release.plan.releases[0], app_name: "other" });
  assertRefused(release.pack(), release.out, "release");
});

// Packer interface: the packer owns <out>
test("an input that cannot be read leaves no tarball of an earlier run", (t) => {
  const dir = tempDir(t);
  const out = join(dir, "out");
  writeFileSync(join(dir, "file"), "");
  symlinkSync("loop", join(dir, "loop"));
  mkdirSync(out);
  for (const binary of ["missing", "file/below", "loop", "."]) {
    writeFileSync(join(out, "logcraft-cli-0.0.1.tgz"), "an earlier run\n");
    const args = ["--host-binary", join(dir, binary), "--version", "9.9.9", "--out", out];
    assertRefused(pack(args), out);
  }
});

// Packer interface: the packer owns <out>
test("a new version replaces the tarballs of an earlier run", (t) => {
  const release = buildRelease(t, { version: "1.2.3" });
  assertPacked(release.pack());
  release.plan.releases[0].app_version = "1.2.4";
  assertPacked(release.pack());
  assert.deepEqual(
    tarballs(release.out),
    ALL_PACKAGES.map((name) => tarballName(name, "1.2.4")).sort(),
  );
});

// Packer interface: the packer owns <out>
test("an output directory with anything the packer did not write is refused, untouched", (t) => {
  const release = buildRelease(t);
  for (const [foreign, create] of [
    ["other-package-1.0.0.tgz", (path) => writeFileSync(path, "other\n")],
    ["notes.txt", (path) => writeFileSync(path, "notes\n")],
    ["evil\nname", (path) => writeFileSync(path, "evil\n")],
    ["logcraft-cli-9.9.9.tgz", (path) => mkdirSync(path)],
    ["logcraft-cli-9.9.9.tgz", (path) => symlinkSync(join(release.dist, "kept"), path)],
    ["packages", (path) => symlinkSync(release.dist, path)],
  ]) {
    writeFileSync(join(release.dist, "kept"), "kept\n");
    const distBefore = snapshot(release.dist);
    rmSync(release.out, { recursive: true, force: true });
    mkdirSync(release.out);
    writeFileSync(join(release.out, "logcraft-cli-1.0.0.tgz"), "an earlier run\n");
    create(join(release.out, foreign));
    const before = snapshot(release.out);
    assertOneLineFailure(release.pack(), foreign.split("\n")[0]);
    assert.deepEqual(snapshot(release.out), before);
    assert.deepEqual(snapshot(release.dist), distBefore);
  }
});

// Packer interface: the packer owns <out>
test("an output directory that is a link is refused, and nothing behind it changes", (t) => {
  const dir = tempDir(t);
  const behind = join(dir, "behind");
  const out = join(dir, "out");
  const binary = join(dir, "built");
  writeFileSync(binary, "the host binary\n");
  mkdirSync(join(behind, "packages"), { recursive: true });
  writeFileSync(join(behind, "packages", "kept"), "kept\n");
  writeFileSync(join(behind, "logcraft-cli-0.0.1.tgz"), "kept\n");
  symlinkSync(behind, out);
  symlinkSync(join(dir, "missing"), join(dir, "dangling"));

  const before = snapshot(dir);
  for (const [path, version] of [
    [out, "9.9.9"],
    [out, "not-a-version"],
    [`${out}/`, "9.9.9"],
    [join(dir, "dangling"), "9.9.9"],
  ]) {
    const result = pack(["--host-binary", binary, "--version", version, "--out", path]);
    assertOneLineFailure(result, "link");
    assert.deepEqual(snapshot(dir), before);
  }
});

// Packer interface: the packer owns <out>
test("a link inside the packages of an earlier run is removed, not followed", (t) => {
  const dir = tempDir(t);
  const outside = join(dir, "outside");
  const out = join(dir, "out");
  const binary = join(dir, "built");
  writeFileSync(binary, "the host binary\n");
  mkdirSync(outside);
  writeFileSync(join(outside, "kept"), "kept\n");
  mkdirSync(join(out, "packages"), { recursive: true });
  symlinkSync(outside, join(out, "packages", "logcraft-cli"));

  assertPacked(pack(["--host-binary", binary, "--version", "9.9.9", "--out", out]));
  assert.deepEqual(readdirSync(outside), ["kept"]);
  assert.equal(manifest(out, "logcraft-cli").version, "9.9.9");
});

// Packer interface: the packer owns <out>, a usage error changes nothing
test("an input inside the output directory exits 2 and is not deleted by the cleanup", (t) => {
  const dir = tempDir(t);
  const out = join(dir, "out");
  const release = join(out, "packages", "release");
  mkdirSync(release, { recursive: true });
  writeFileSync(join(release, "dist-manifest.json"), "{}\n");
  writeFileSync(join(release, "logcraft"), "the host binary\n");
  writeFileSync(join(out, "logcraft-cli-0.0.1.tgz"), "an earlier run\n");
  symlinkSync(join(release, "logcraft"), join(dir, "linked"));

  const before = snapshot(dir);
  const plan = join(release, "dist-manifest.json");
  for (const [args, flag] of [
    [["--dist", release, "--plan", plan], "--dist"],
    [["--dist", dir, "--plan", plan], "--plan"],
    [["--host-binary", join(release, "logcraft"), "--version", "9.9.9"], "--host-binary"],
    [["--host-binary", join(dir, "linked"), "--version", "9.9.9"], "--host-binary"],
  ]) {
    const result = pack([...args, "--out", out]);
    assert.equal(result.status, 2, result.stderr);
    assert.match(result.stderr, /^[^\p{Cc}]+\n$/u);
    assert.ok(result.stderr.startsWith(`pack.mjs: ${flag} `), result.stderr);
    assert.deepEqual(snapshot(dir), before);
  }
});

// Packer interface: paths are resolved by the file system. These tests write `link/..` in
// template strings, because join() would collapse it before the packer sees it.
test("--out through link/.. that names a link is refused, and no other directory changes", (t) => {
  const dir = tempDir(t);
  mkdirSync(join(dir, "sub", "child"), { recursive: true });
  mkdirSync(join(dir, "sibling"));
  mkdirSync(join(dir, "out"));
  symlinkSync("sub/child", join(dir, "alias"));
  symlinkSync(join(dir, "sibling"), join(dir, "sub", "out"));
  writeFileSync(join(dir, "out", "logcraft-cli-0.0.1.tgz"), "unrelated\n");
  writeFileSync(join(dir, "built"), "the host binary\n");

  const before = snapshot(dir);
  for (const version of ["9.9.9", "not-a-version"]) {
    const args = ["--host-binary", join(dir, "built"), "--version", version];
    assertOneLineFailure(pack([...args, "--out", `${dir}/alias/../out`]), "link");
    assert.deepEqual(snapshot(dir), before);
  }
});

// Packer interface: paths are resolved by the file system
test("--out through link/.. writes where the operating system would, and nowhere else", (t) => {
  const dir = tempDir(t);
  mkdirSync(join(dir, "sub", "child"), { recursive: true });
  mkdirSync(join(dir, "out"));
  symlinkSync("sub/child", join(dir, "alias"));
  writeFileSync(join(dir, "out", "logcraft-cli-0.0.1.tgz"), "unrelated\n");
  writeFileSync(join(dir, "built"), "the host binary\n");

  const args = ["--host-binary", join(dir, "built"), "--version", "9.9.9"];
  const result = pack([...args, "--out", `${dir}/alias/../out`]);
  assertPacked(result);
  assert.equal(tarballs(join(dir, "sub", "out")).length, 7);
  assert.ok(result.stdout.includes(` ${join(dir, "sub", "out", "logcraft-cli-9.9.9.tgz")}\n`));
  assert.deepEqual(readdirSync(join(dir, "out")), ["logcraft-cli-0.0.1.tgz"]);
});

// Packer interface: paths are resolved by the file system
test("an input that link/.. places inside the output directory exits 2, unchanged", (t) => {
  const dir = tempDir(t);
  const out = join(dir, "out");
  const release = join(out, "packages", "release");
  mkdirSync(join(release, "child"), { recursive: true });
  symlinkSync("out/packages/release/child", join(dir, "nested"));
  writeFileSync(join(release, "input"), "{}\n");
  writeFileSync(join(out, "logcraft-cli-0.0.1.tgz"), "an earlier run\n");

  const before = snapshot(dir);
  const input = `${dir}/nested/../input`;
  for (const [args, flag] of [
    [["--host-binary", input, "--version", "9.9.9"], "--host-binary"],
    [["--dist", dir, "--plan", input], "--plan"],
    [["--dist", `${dir}/nested/..`, "--plan", join(dir, "plan.json")], "--dist"],
  ]) {
    const result = pack([...args, "--out", out]);
    assert.equal(result.status, 2, result.stderr);
    assert.match(result.stderr, /^[^\p{Cc}]+\n$/u);
    assert.ok(result.stderr.startsWith(`pack.mjs: ${flag} `), result.stderr);
    assert.deepEqual(snapshot(dir), before);
  }
});

// Packer interface: paths are resolved by the file system
test("--dist through link/.. reads the directory the operating system would open", (t) => {
  const release = buildRelease(t);
  const dir = dirname(release.dist);
  const plan = join(dir, "dist-manifest.json");
  writeFileSync(plan, JSON.stringify(release.plan));
  mkdirSync(join(dir, "sub", "child"), { recursive: true });
  mkdirSync(join(dir, "sub", "dist"));
  symlinkSync("sub/child", join(dir, "alias"));

  // `dist` holds the release, but the path names the empty `sub/dist`.
  const before = snapshot(release.dist);
  const args = ["--dist", `${dir}/alias/../dist`, "--plan", plan, "--out", release.out];
  assertRefused(pack(args), release.out, join(dir, "sub", "dist"));
  assert.deepEqual(snapshot(release.dist), before);
  assert.deepEqual(readdirSync(join(dir, "sub", "dist")), []);
});

// Packer interface: paths are resolved by the file system, a usage error changes nothing
test("a .. after a part that does not exist exits 2 and names the flag", (t) => {
  const dir = tempDir(t);
  const out = join(dir, "out");
  mkdirSync(out);
  writeFileSync(join(out, "logcraft-cli-0.0.1.tgz"), "an earlier run\n");
  writeFileSync(join(dir, "built"), "the host binary\n");
  const binary = join(dir, "built");

  const before = snapshot(dir);
  for (const [input, output, flag] of [
    [binary, `${dir}/missing/../out`, "--out"],
    [binary, `${dir}/missing/../../new`, "--out"],
    [binary, `${binary}/../out`, "--out"], // a file, not a directory
    [`${dir}/missing/../built`, out, "--host-binary"],
  ]) {
    const result = pack(["--host-binary", input, "--version", "9.9.9", "--out", output]);
    assert.equal(result.status, 2, `${output}: ${result.stderr}`);
    assert.match(result.stderr, /^[^\p{Cc}]+\n$/u);
    assert.ok(result.stderr.startsWith(`pack.mjs: ${flag} `), result.stderr);
    assert.deepEqual(snapshot(dir), before);
  }
});

// Packer interface: paths are resolved by the file system
test("a release packs when the directory above it is reached through a link", (t) => {
  const release = buildRelease(t);
  const link = join(tempDir(t), "link");
  symlinkSync(dirname(release.dist), link);
  writeFileSync(join(link, "dist-manifest.json"), JSON.stringify(release.plan));

  const plan = join(link, "dist-manifest.json");
  assertPacked(pack(["--dist", join(link, "dist"), "--plan", plan, "--out", join(link, "out")]));
  assert.equal(tarballs(release.out).length, 7);
});

// Packer interface: the packer owns <out>
test("a signal during npm pack leaves seven tarballs or none", (t) => {
  for (const signal of ["INT", "TERM", "HUP"]) {
    const dir = tempDir(t);
    const out = join(dir, "out");
    const binary = join(dir, "built");
    writeFileSync(binary, "the host binary\n");
    // Signals the packer while it waits for npm on one of the last packages.
    writeFileSync(
      join(dir, "npm"),
      `#!/bin/sh
case "$PWD" in */win32-x64) kill -${signal} "$PPID" ;; esac
PATH="\${PATH#*:}" exec npm "$@"
`,
    );
    chmodSync(join(dir, "npm"), 0o755);
    const result = pack(["--host-binary", binary, "--version", "9.9.9", "--out", out], {
      PATH: `${dir}${delimiter}${process.env.PATH}`,
    });
    assert.equal(tarballs(out).length, result.status === 0 ? 7 : 0, signal);
  }
});

// Packer interface: a usage error changes nothing
test("a usage error leaves the output of an earlier run untouched", (t) => {
  const dir = tempDir(t);
  const out = join(dir, "out");
  const binary = join(dir, "built");
  writeFileSync(binary, "the host binary\n");
  assertPacked(pack(["--host-binary", binary, "--version", "9.9.9", "--out", out]));
  const before = snapshot(out);
  assert.equal(pack(["--host-binary", binary, "--out", out]).status, 2);
  assert.deepEqual(snapshot(out), before);
});

// T11
test("a plan with two releases is refused", (t) => {
  const release = buildRelease(t);
  release.plan.releases.push({ ...release.plan.releases[0], app_name: "other" });
  assertRefused(release.pack(), release.out, "release");
});

// T11
test("a plan for another app is refused by name", (t) => {
  const release = buildRelease(t);
  release.plan.releases[0].app_name = "other";
  assertRefused(release.pack(), release.out, "other");
});

// T11
test("a plan target that is neither mapped nor listed as not shipped is refused by name", (t) => {
  // The second name exists on every JavaScript object, the third would add lines to the message.
  for (const [target, shown] of [
    ["x86_64-unknown-freebsd", "x86_64-unknown-freebsd"],
    ["constructor", "constructor"],
    ["evil\npacked logcraft-cli@1.2.3 /ok \u001b[2K", "evil"],
  ]) {
    const release = buildRelease(t);
    release.artifact("x86_64-unknown-linux-gnu").target_triples = [target];
    assertRefused(release.pack(), release.out, shown);
  }
});

// T11
test("two archives for one target are refused by the name of the target", (t) => {
  const release = buildRelease(t);
  const target = "aarch64-apple-darwin";
  release.artifact("x86_64-unknown-linux-gnu").target_triples = [target];
  assertRefused(release.pack(), release.out, target);
});

// T11
test("a version npm would not keep as written is refused", (t) => {
  for (const version of ["v1.2.3", "1.2.3+build", "../../1.2.3", "1.2.3\n", "1.2.3.", null]) {
    const release = buildRelease(t, { version });
    assertRefused(release.pack(), release.out, "version");
  }
});

// T8
test("--host-binary packs the given file for this platform, and seven tarballs", (t) => {
  const dir = tempDir(t);
  const binary = join(dir, "built");
  const out = join(dir, "my out");
  writeFileSync(binary, "the host binary\n");
  assertPacked(pack(["--host-binary", binary, "--version", "9.9.9", "--out", out]));

  assert.deepEqual(
    tarballs(out),
    ALL_PACKAGES.map((name) => tarballName(name, "9.9.9")).sort(),
  );
  for (const { package: name, os, cpu, exe } of Object.values(targets)) {
    const packed = readFileSync(join(out, "packages", name, "bin", exe), "utf8");
    const isHost = os === process.platform && cpu === process.arch;
    assert.equal(packed === "the host binary\n", isHost, name);
  }
});

/**
 * Packs a host binary on a pretended platform, in this process. Returns the calls that
 * reached the spawn function, which writes the tarball npm would write.
 */
async function packOn(t, platform) {
  const { pack: packInProcess } = await import("../pack.mjs");
  const dir = tempDir(t);
  const binary = join(dir, "built");
  const out = join(dir, "my out & more");
  writeFileSync(binary, "the host binary\n");

  const calls = [];
  const spawn = (command, args, options) => {
    calls.push({ command, args, options });
    const { name, version } = JSON.parse(readFileSync(join(options.cwd, "package.json"), "utf8"));
    const destination = [command, ...args].join(" ").split(" ").at(-1);
    writeFileSync(join(resolve(options.cwd, destination), tarballName(name, version)), "");
    return { status: 0, signal: null, stderr: "" };
  };
  packInProcess(["--host-binary", binary, "--version", "9.9.9", "--out", out], {
    platform,
    arch: "x64",
    spawn,
  });
  assert.deepEqual(
    calls.map(({ options }) => options.cwd).sort(),
    ALL_PACKAGES.map((name) => join(out, "packages", name)).sort(),
  );
  return { out, calls };
}

// T8
test("on Windows npm starts through a shell, with no outside path in the line", async (t) => {
  const { out, calls } = await packOn(t, "win32");
  for (const { command, args, options } of calls) {
    // npm is npm.cmd there. A shell splits the line at spaces and acts on characters such as &.
    assert.equal(options.shell, true);
    assert.deepEqual(args, []);
    const [npm, subcommand, flag, destination, ...rest] = command.split(" ");
    assert.deepEqual([npm, subcommand, flag, rest], ["npm", "pack", "--pack-destination", []]);
    assert.match(destination, /^[./\\]+$/);
    assert.equal(resolve(options.cwd, destination), out);
  }
  assert.equal(
    readFileSync(join(out, "packages/@logcraft-cli/win32-x64/bin/logcraft.exe"), "utf8"),
    "the host binary\n",
  );
});

// T8
test("on macOS and Linux npm starts without a shell", async (t) => {
  for (const platform of ["darwin", "linux"]) {
    const { out, calls } = await packOn(t, platform);
    for (const { command, args, options } of calls) {
      assert.ok(!options.shell);
      assert.equal(command, "npm");
      assert.deepEqual(args.slice(0, -1), ["pack", "--pack-destination"]);
      assert.equal(resolve(options.cwd, args.at(-1)), out);
    }
  }
});

// Packer interface: flags, exit 2
test("a missing, unknown, or misplaced flag exits 2 and is named", (t) => {
  const out = join(tempDir(t), "out");
  for (const [args, flag] of [
    [["--dist", "d", "--out", out], "--plan"],
    [["--dist", "d", "--plan", "p"], "--out"],
    [["--host-binary", "b", "--out", out], "--version"],
    [["--out", out], "--host-binary"],
    [["--dist", "d", "--out", out, "--plan"], "--plan"],
    [["--dist", "d", "--plan", "--out", out], "--plan"],
    [["--dist", "d", "--plan", "p", "--out", out, "--dry-run"], "--dry-run"],
    [["--dist", "d", "--plan", "p", "--out", out, "--version", "1.2.3"], "--version"],
    [["--dist", "d", "--plan", "p", "--out", out, "--evil\nok"], "--evil"],
  ]) {
    const result = pack(args);
    assert.equal(result.status, 2, `${args.join(" ")}: ${result.stderr}`);
    assert.match(result.stderr, /^[^\p{Cc}]+\n$/u);
    assert.ok(result.stderr.includes(flag), `${result.stderr} names ${flag}`);
    assert.ok(!existsSync(out), "the output directory is not created");
  }
});
