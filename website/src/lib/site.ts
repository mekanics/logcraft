// Facts about the release and the site root, shared by pages, endpoints, and
// the Starlight overrides. Nothing here is typed by hand: the version comes
// from Cargo.toml at the commit being built (the release tag in production).
import { base, repo, siteUrl } from '../../site.config.mjs';
import { rewriteHref } from './link-plugin.mjs';
import { fillVersion, readVersion } from './version.mjs';

export const version = readVersion();
/**
 * Replace `{version}` with the release version (src/lib/version.mjs) and
 * `{site}` with the absolute site root, such as `https://mekanics.github.io/logcraft/`.
 */
export const fill = (text: string) => fillVersion(text, version).replaceAll('{site}', siteUrl);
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

/** The social card (scripts/og-image.mjs), for og:image on every page. */
export const ogImage = {
  url: absolute('/og.png'),
  width: '1200',
  height: '630',
  alt: 'A merge that conflicts in CHANGELOG.md next to the same merge with logcraft, which merges clean.',
};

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
