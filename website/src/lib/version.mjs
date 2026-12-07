// The release version and the `{version}` placeholder.
//
// The version is never typed by hand (content book 8.6 and 9.1): it is read
// from Cargo.toml at the commit being built, which in production is the
// release tag. Authors write `{version}` anywhere in a page, including inside
// inline code and fenced code blocks, and the build fills it in:
//
// - HTML: `versionPlugin` below, a Sätteri mdast plugin registered in
//   astro.config.mjs. It runs before Expressive Code highlights code blocks.
// - Markdown twins, llms.txt, llms-full.txt: `fillVersion` in lib/agent-markdown.ts.
// - <title>, meta description, H1: routeData.ts and the PageTitle override.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

export const PLACEHOLDER = '{version}';

/** `version` from [package] or [workspace.package] in the repository's Cargo.toml. */
export function readVersion(repoDir = resolve(process.cwd(), process.env.LOGCRAFT_REPO ?? '..')) {
  const cargo = readFileSync(resolve(repoDir, 'Cargo.toml'), 'utf8');
  const match = cargo.match(/^\[(?:workspace\.)?package\][^[]*?^version\s*=\s*"([^"]+)"/ms);
  if (!match) throw new Error('Cargo.toml: no package version found');
  return match[1];
}

/** @param {string} text @param {string} version */
export const fillVersion = (text, version) => text.replaceAll(PLACEHOLDER, version);

/**
 * Sätteri mdast plugin: replace `{version}` in prose, inline code, code
 * blocks, link and image URLs, and raw HTML.
 * @param {string} version
 */
export function versionPlugin(version) {
  const value = (node, ctx) => {
    if (typeof node.value === 'string' && node.value.includes(PLACEHOLDER)) {
      ctx.setField(node, 'value', fillVersion(node.value, version));
    }
  };
  const url = (node, ctx) => {
    if (typeof node.url === 'string' && node.url.includes(PLACEHOLDER)) {
      ctx.setField(node, 'url', fillVersion(node.url, version));
    }
  };
  return {
    name: 'logcraft-version',
    text: value,
    inlineCode: value,
    code: value,
    html: value,
    link: url,
    image: url,
    definition: url,
  };
}
