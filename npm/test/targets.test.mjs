// The platform map against the targets the release builds.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");

/** The `targets = [ ... ]` array of the `[dist]` table, comments left out. */
function distTargets(toml) {
  const lines = toml.split(/\r?\n/);
  const start = lines.indexOf("[dist]");
  assert.notEqual(start, -1, "dist-workspace.toml has no [dist] table");
  const table = lines
    .slice(start + 1)
    .map((line) => line.replace(/#.*$/, ""))
    .join("\n")
    .split(/^\[/m)[0];
  const array = table.match(/^targets\s*=\s*\[([^\]]*)\]/m);
  assert.ok(array, "the [dist] table of dist-workspace.toml has no targets array");
  const entries = array[1].split(",").map((entry) => entry.trim());
  if (entries.at(-1) === "") entries.pop(); // trailing comma
  return entries.map((entry) => {
    const string = entry.match(/^(?:"([^"\\]+)"|'([^']+)')$/);
    assert.ok(string, `cannot read the dist target ${entry} in dist-workspace.toml`);
    return string[1] ?? string[2];
  });
}

// T7
test("every dist target is either shipped to npm or listed as not shipped", () => {
  const { targets, notShipped } = JSON.parse(read("../targets.json"));
  assert.deepEqual(
    [...Object.keys(targets), ...Object.keys(notShipped)].sort(),
    distTargets(read("../../dist-workspace.toml")).sort(),
  );
});

// T7
test("a dist target in single quotes is read like one in double quotes", () => {
  const toml = `[dist]\ntargets = [\n  "x86_64-apple-darwin", 'x86_64-unknown-freebsd',\n]\n`;
  assert.deepEqual(distTargets(toml), ["x86_64-apple-darwin", "x86_64-unknown-freebsd"]);
});

// T7
test("a dist target entry that cannot be read is an error, not a skip", () => {
  const toml = `[dist]\ntargets = ["x86_64-apple-darwin", x86_64-unknown-freebsd]\n`;
  assert.throws(() => distTargets(toml), /x86_64-unknown-freebsd/);
});
