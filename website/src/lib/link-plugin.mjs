// A Sätteri hast plugin that makes Markdown links work under the base path.
//
// Authors write root paths as the content book does (`/docs/quickstart`) or
// relative links (`../install`). Without a custom domain the site lives under
// `/logcraft/`, and every page URL ends in a slash (`trailingSlash: 'always'`).
// This plugin prefixes root paths with the base and adds the trailing slash to
// page links, so the HTML never relies on a redirect. Twins keep the authored
// form; lib/agent-markdown.ts resolves them separately.

const hasExtension = (path) => /\.[a-z0-9]+$/i.test(path.split('/').pop() ?? '');

/** @param {string} href @param {string} base */
export function rewriteHref(href, base) {
  if (!href || /^[a-z][a-z0-9+.-]*:/i.test(href) || href.startsWith('//') || href.startsWith('#')) return href;
  const cut = href.search(/[?#]/);
  let path = cut === -1 ? href : href.slice(0, cut);
  const rest = cut === -1 ? '' : href.slice(cut);
  if (path.startsWith('/') && !(path + '/').startsWith(base)) path = base + path.slice(1);
  if (path && !path.endsWith('/') && !hasExtension(path)) path += '/';
  return path + rest;
}

/** @param {string} base */
export function baseLinksPlugin(base) {
  return {
    name: 'logcraft-base-links',
    element: {
      filter: ['a'],
      visit(node, ctx) {
        const href = node.properties?.href;
        if (typeof href !== 'string') return;
        const next = rewriteHref(href, base);
        if (next !== href) ctx.setProperty(node, 'href', next);
      },
    },
  };
}

/**
 * Wide Markdown tables scroll inside themselves (DESIGN.md "Tables"), so each
 * one is focusable: axe's scrollable-region-focusable rule (WCAG 2.1.1).
 */
export function focusableTablesPlugin() {
  return {
    name: 'logcraft-focusable-tables',
    element: {
      filter: ['table'],
      visit(node, ctx) {
        if (node.properties?.tabindex === undefined) ctx.setProperty(node, 'tabindex', '0');
      },
    },
  };
}
