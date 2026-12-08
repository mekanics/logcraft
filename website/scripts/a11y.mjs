#!/usr/bin/env node
// Accessibility check: axe over every page in the sitemap, plus the 404 page,
// in the light and the dark theme (tech-stack, "PR checks"). WCAG 2.0/2.1/2.2
// A and AA rules; experimental rules stay off.
//
// Needs a running preview (`pnpm preview`). PREVIEW_URL is the local root that
// stands in for SITE_URL; it defaults to http://localhost:4321 plus the base.
// Exits 1 when any page has a violation, 2 when it could not check.
import { chromium } from 'playwright';
import { AxeBuilder } from '@axe-core/playwright';
import { base, siteUrl } from '../site.config.mjs';

const local = new URL(process.env.PREVIEW_URL ?? `http://localhost:4321${base}`);
const toLocal = (url) => new URL(url.replace(siteUrl, ''), local).href;

async function sitemapUrls() {
  const index = await fetch(new URL('sitemap-index.xml', local));
  if (!index.ok) throw new Error(`sitemap-index.xml: HTTP ${index.status} from ${local}`);
  const maps = [...(await index.text()).matchAll(/<loc>([^<]+)<\/loc>/g)].map((m) => toLocal(m[1]));
  const urls = [];
  for (const map of maps) {
    const res = await fetch(map);
    if (!res.ok) throw new Error(`${map}: HTTP ${res.status}`);
    urls.push(...[...(await res.text()).matchAll(/<loc>([^<]+)<\/loc>/g)].map((m) => toLocal(m[1])));
  }
  return [...urls, new URL('404.html', local).href];
}

let urls;
try {
  urls = await sitemapUrls();
} catch (error) {
  console.error(`a11y: could not read the sitemap. Is \`pnpm preview\` running?\n${error.message}`);
  process.exit(2);
}

const browser = await chromium.launch();
let failures = 0;
for (const theme of ['light', 'dark']) {
  const context = await browser.newContext({ colorScheme: theme });
  // The same key Starlight's ThemeProvider and the site's toggle read.
  await context.addInitScript((t) => localStorage.setItem('starlight-theme', t), theme);
  const page = await context.newPage();
  for (const url of urls) {
    await page.goto(url, { waitUntil: 'networkidle' });
    const actual = await page.evaluate(() => document.documentElement.dataset.theme);
    if (actual !== theme) {
      console.error(`${theme} ${url}: page rendered in "${actual}", not "${theme}"`);
      failures++;
      continue;
    }
    const { violations } = await new AxeBuilder({ page })
      .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
      .analyze();
    for (const v of violations) {
      failures++;
      console.error(`${theme} ${url}\n  ${v.id} (${v.impact}): ${v.help}`);
      for (const node of v.nodes.slice(0, 5)) console.error(`    ${node.target.join(' ')}\n      ${node.failureSummary?.split('\n').join('\n      ')}`);
    }
  }
  await context.close();
}
await browser.close();

if (failures) {
  console.error(`\na11y: ${failures} violation(s) across ${urls.length} URLs x 2 themes`);
  process.exit(1);
}
console.log(`a11y: ${urls.length} URLs x 2 themes: no violations`);
