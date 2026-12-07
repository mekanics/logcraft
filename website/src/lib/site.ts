// Facts about the release and the site root, shared by pages, endpoints, and
// the Starlight overrides. Nothing here is typed by hand: the version comes
// from Cargo.toml at the commit being built (the release tag in production).
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { base, repo, siteUrl } from '../../site.config.mjs';
import { rewriteHref } from './link-plugin.mjs';

const repoDir = resolve(process.cwd(), process.env.LOGCRAFT_REPO ?? '..');

function readVersion(): string {
  const cargo = readFileSync(resolve(repoDir, 'Cargo.toml'), 'utf8');
  // The first `version = "..."` under [package] or [workspace.package].
  const match = cargo.match(/^\[(?:workspace\.)?package\][^[]*?^version\s*=\s*"([^"]+)"/ms);
  if (!match) throw new Error('Cargo.toml: no package version found');
  return match[1];
}

export const version = readVersion();
export const repoUrl = repo;
export { base, siteUrl };

/** A site path with the base prefixed and the trailing-slash rule applied: `/docs/install` -> `/logcraft/docs/install/`. */
export const href = (path: string) => rewriteHref(path, base);

/** Absolute URL for a site path. */
export const absolute = (path: string) => new URL(href(path), siteUrl).href;

/** The Markdown twin of a page path: `/` -> `/index.md`, `/docs/quickstart/` -> `/docs/quickstart.md`. */
export function twinPath(pagePath: string): string {
  const clean = pagePath.replace(/^\/+|\/+$/g, '');
  return `/${clean || 'index'}.md`;
}

export const links = {
  github: repo,
  issues: `${repo}/issues`,
  contributing: `${repo}/blob/main/CONTRIBUTING.md`,
  license: `${repo}/blob/main/LICENSE`,
  pendingEntries: `${repo}/tree/main/.changelogs`,
};

/** The header's primary links (content book 2.3), in order. */
export const navLinks = [
  { label: 'Docs', path: '/docs/', match: (p: string) => p.startsWith('/docs/') && !p.startsWith('/docs/quickstart/') && !p.startsWith('/docs/guides/coding-agents/') },
  { label: 'Quickstart', path: '/docs/quickstart/', match: (p: string) => p.startsWith('/docs/quickstart/') },
  { label: 'For agents', path: '/docs/guides/coding-agents/', match: (p: string) => p.startsWith('/docs/guides/coding-agents/') },
  { label: 'Why logcraft', path: '/why/', match: (p: string) => p.startsWith('/why/') },
  { label: 'Changelog', path: '/changelog/', match: (p: string) => p.startsWith('/changelog/') },
];

/** Strip the base from a pathname: `/logcraft/docs/` -> `/docs/`. */
export function sitePath(pathname: string): string {
  return pathname.startsWith(base) ? `/${pathname.slice(base.length)}` : pathname;
}
