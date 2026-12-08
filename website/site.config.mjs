// The one place that decides where the site lives.
//
// SITE_URL is the full URL of the site root, with a trailing slash. Everything
// else (Astro's `site` and `base`, canonical URLs, the sitemap, robots.txt,
// llms.txt, JSON-LD, the CI link check) is derived from it.
//
// Default: the GitHub Pages project site. To move to a custom domain, set
// SITE_URL to the domain root (for example https://logcraft.example/), add
// public/CNAME, and set the domain in Settings -> Pages. See
// docs/website/tech-stack.md, "Switching to a custom domain".
const DEFAULT_SITE_URL = 'https://mekanics.github.io/logcraft/';

const raw = process.env.SITE_URL || DEFAULT_SITE_URL;
const url = new URL(raw.endsWith('/') ? raw : `${raw}/`);

/** Origin only, for Astro's `site`. */
export const site = url.origin;
/** Path prefix with leading and trailing slash: `/logcraft/` or `/`. */
export const base = url.pathname;
/** The full root URL, with a trailing slash. */
export const siteUrl = url.href;

export const repo = 'https://github.com/mekanics/logcraft';
