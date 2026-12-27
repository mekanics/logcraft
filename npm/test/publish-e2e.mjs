// Publishes packed releases to a local registry and looks at what is there afterwards.
//
//   node npm/test/publish-e2e.mjs --host-binary <path>
//
// Prints `ok <row> npm <detail>` per row. Stops at the first row that fails, with a FAILED
// line on stderr and exit code 1. Exit code 2 when the command line is wrong.

import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

import { distTagFor } from "../publish.mjs";
import { check, describe, getJson, ok, publishTo, runScript, startRegistry, UsageError } from "./registry.mjs";

const PACK = fileURLToPath(new URL("../pack.mjs", import.meta.url));
const { main, targets } = JSON.parse(readFileSync(new URL("../targets.json", import.meta.url), "utf8"));
const NAMES = [...Object.values(targets).map((target) => target.package), main];

const STABLE = "1.0.0";
const CANDIDATE = "1.1.0-rc.1";

function parse() {
  const { values } = parseArgs({ options: { "host-binary": { type: "string" } } });
  if (!values["host-binary"]) {
    throw new UsageError("missing --host-binary. Usage: node npm/test/publish-e2e.mjs --host-binary <path>");
  }
  return { binary: resolve(values["host-binary"]) };
}

async function packRelease(sandbox, binary, version) {
  const { base, run } = sandbox.place();
  const out = join(base, "tarballs");
  const result = await run(process.execPath, [PACK, "--host-binary", binary, "--version", version, "--out", out]);
  if (result.status !== 0) throw new Error(`cannot pack ${version}: ${describe(result)}`);
  return out;
}

await runScript(parse, async ({ binary }, sandbox) => {
  const stable = await packRelease(sandbox, binary, STABLE);
  const candidate = await packRelease(sandbox, binary, CANDIDATE);
  const registry = await startRegistry(sandbox);
  const lines = ({ stdout }) => stdout.trimEnd().split(/\r?\n/);

  // T13
  const first = await publishTo(registry, sandbox, { dir: stable, tag: distTagFor(STABLE) });
  check("T13", "npm", first.status === 0, `the publish of ${STABLE} to exit 0`, describe(first));
  const published = lines(first).map((line) => /^(\S+)@1\.0\.0: published/.exec(line)?.[1]);
  check(
    "T13",
    "npm",
    published.length === NAMES.length && NAMES.every((name) => published.includes(name)) && published.at(-1) === main,
    `${NAMES.length} published packages, ${main} last`,
    describe(first),
  );
  ok("T13", "npm", `published ${published.length} packages, ${published.at(-1)} last`);

  // T14
  const second = await publishTo(registry, sandbox, { dir: stable, tag: distTagFor(STABLE) });
  const skipped = lines(second).filter((line) => line.endsWith(": already published, skipping"));
  check(
    "T14",
    "npm",
    second.status === 0 && skipped.length === NAMES.length && lines(second).length === NAMES.length,
    `exit 0 and ${NAMES.length} "already published, skipping" lines, nothing else`,
    describe(second),
  );
  ok("T14", "npm", `a second run skipped ${skipped.length} packages`);

  // T23
  const third = await publishTo(registry, sandbox, { dir: candidate, tag: distTagFor(CANDIDATE) });
  check("T23", "npm", third.status === 0, `the publish of ${CANDIDATE} to exit 0`, describe(third));
  for (const name of NAMES) {
    const tags = (await getJson(`${registry.url}/${name.replace("/", "%2f")}`))?.["dist-tags"];
    check(
      "T23",
      "npm",
      tags?.latest === STABLE && tags.next === CANDIDATE,
      `${name} to have latest ${STABLE} and next ${CANDIDATE}`,
      JSON.stringify(tags),
    );
  }
  ok("T23", "npm", `latest is ${STABLE} and next is ${CANDIDATE}`);
});
