// The platform map against the targets the release builds.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");

/** The `targets = [ ... ]` array of the `[dist]` table, comments left out. */
function distTargets() {
  const lines = read("../../dist-workspace.toml").split(/\r?\n/);
  const start = lines.indexOf("[dist]");
  assert.notEqual(start, -1, "dist-workspace.toml has no [dist] table");
  const table = lines
    .slice(start + 1)
    .map((line) => line.replace(/^\s*#.*$/, ""))
    .join("\n")
    .split(/^\[/m)[0];
  const array = table.match(/^targets\s*=\s*\[([^\]]*)\]/m);
  assert.ok(array, "the [dist] table of dist-workspace.toml has no targets array");
  return [...array[1].matchAll(/"([^"]+)"/g)].map((match) => match[1]);
}

// T7
test("every dist target is either shipped to npm or listed as not shipped", () => {
  const { targets, notShipped } = JSON.parse(read("../targets.json"));
  assert.deepEqual(
    [...Object.keys(targets), ...Object.keys(notShipped)].sort(),
    distTargets().sort(),
  );
});
