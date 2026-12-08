// Renders public/og.png, the 1200x630 social card: the home page's
// "Today / With logcraft" merge, the conflict next to the clean merge.
// The text is the home page's own captured output (src/content/pages/home.md,
// section `problem`), so the card cannot say anything the page does not.
//
// Usage, from website/: pnpm og-image   (needs `pnpm exec playwright install chromium` once)
// Re-run it when the home page's headline or the problem sessions change.
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const require = createRequire(join(root, 'package.json'));
const out = join(root, 'public/og.png');

const source = readFileSync(join(root, 'src/content/pages/home.md'), 'utf8');

/** A plain scalar such as `h1: ...` at the given indent. Enough YAML for this file, no dependency. */
function scalar(key, indent = '') {
  const match = source.match(new RegExp(`^${indent}${key}: (.+)$`, 'm'));
  if (!match) throw new Error(`og-image: no ${key} in home.md`);
  return match[1].trim().replace(/^"(.*)"$/, '$1');
}
/** The `session: |` block under `problem.<side>`. */
function session(side) {
  const match = source.match(new RegExp(`^  ${side}:\\n(?:    .*\\n)*?    session: \\|\\n((?:      .*\\n|\\n)+)`, 'm'));
  if (!match) throw new Error(`og-image: no problem.${side}.session in home.md`);
  return match[1].replace(/^ {6}/gm, '').replace(/\n+$/, '\n');
}
const home = {
  h1: scalar('h1'),
  hero: { highlight: scalar('highlight', '  ') },
  problem: { before: { session: session('before') }, after: { session: session('after') } },
};
// Inlined: a page made with setContent cannot load file:// fonts.
const font = (spec) => `data:font/woff2;base64,${readFileSync(require.resolve(spec)).toString('base64')}`;

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
/** The terminal lines worth a thumbnail: the merge result and the file it leaves. */
function lines(session, keep) {
  return session
    .replace(/\n$/, '')
    .split('\n')
    .filter((l) => keep(l))
    .map((l) => {
      if (l.startsWith('$ ')) return `<span class="p">$ </span><span class="cmd">${esc(l.slice(2))}</span>`;
      if (/^(CONFLICT|<{7}|={7}|>{7})/.test(l)) return `<span class="err">${esc(l)}</span>`;
      if (/^Merge made by/.test(l)) return `<span class="ok">${esc(l)}</span>`;
      return `<span class="o">${esc(l)}</span>`;
    })
    .join('\n');
}

const before = lines(home.problem.before.session, (l) => l && !/^(Auto-merging|Automatic merge failed|# Changelog|## \[1\.4\.2\]|- Fix the CSV)/.test(l));
const after = lines(home.problem.after.session, (l) => l && l !== 'config.yml');
const [h1Before] = home.h1.split(home.hero.highlight);

const html = `<!doctype html><html><head><meta charset="utf-8"><style>
@font-face { font-family: Plex; font-weight: 400; src: url(${font('@fontsource/ibm-plex-mono/files/ibm-plex-mono-latin-400-normal.woff2')}); }
@font-face { font-family: Plex; font-weight: 600; src: url(${font('@fontsource/ibm-plex-mono/files/ibm-plex-mono-latin-600-normal.woff2')}); }
@font-face { font-family: Grotesk; font-weight: 100 900; src: url(${font('@fontsource-variable/schibsted-grotesk/files/schibsted-grotesk-latin-wght-normal.woff2')}); }
* { box-sizing: border-box; margin: 0; }
body { width: 1200px; height: 630px; background: #111210; color: #F2F1EA; font-family: Grotesk; padding: 48px 64px 52px; display: flex; flex-direction: column; }
.top { display: flex; align-items: center; gap: 14px; font: 600 26px Plex; }
.mark { width: 34px; height: 34px; border-radius: 4px; background: #F2CC1D; display: grid; place-items: center; }
.mark i { display: block; width: 18px; height: 3px; background: #111210; box-shadow: 0 -7px 0 #111210, 0 7px 0 #111210; }
h1 { margin-top: 26px; font-size: 52px; line-height: 1.02; letter-spacing: -0.035em; font-weight: 700; }
h1 span { background: #F2CC1D; color: #111210; padding: 0 6px; box-decoration-break: clone; -webkit-box-decoration-break: clone; }
.cols { margin-top: auto; display: grid; grid-template-columns: 1fr 1fr; gap: 24px; }
.t { background: #0A0B09; border: 1px solid #2E2F29; border-radius: 6px; overflow: hidden; }
.bar { font: 400 14px Plex; color: #A09E95; background: #1B1C18; padding: 8px 16px; border-bottom: 1px solid #2E2F29; }
.bar b { color: #F2F1EA; font-weight: 600; }
pre { font: 400 14px/1.5 Plex; padding: 12px 16px; white-space: pre-wrap; overflow-wrap: anywhere; color: #F2F1EA; }
.p { color: #F2CC1D; } .cmd { font-weight: 600; } .o { color: #A09E95; } .err { color: #FF7A6B; } .ok { color: #6FD08C; }
</style></head><body>
<div class="top"><div class="mark"><i></i></div>logcraft</div>
<h1>${esc(h1Before.trim())}<br><span>${esc(home.hero.highlight)}</span></h1>
<div class="cols">
  <div class="t"><div class="bar"><b>Today</b> · one shared CHANGELOG.md</div><pre>${before}</pre></div>
  <div class="t"><div class="bar"><b>With logcraft</b> · one file per change</div><pre>${after}</pre></div>
</div>
</body></html>`;

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1 });
await page.setContent(html, { waitUntil: 'load' });
await page.evaluate(() => document.fonts.ready);
await page.screenshot({ path: out, type: 'png' });
await browser.close();
console.log(`og-image: wrote ${out}`);
