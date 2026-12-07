// Markdown strings from the `pages` collection (marketing copy in front
// matter) rendered to HTML with the same Sätteri pipeline as the docs, at
// build time. Links get the base path and trailing slash like docs links do.
import { createSatteriMarkdownProcessor } from '@astrojs/markdown-satteri';
import { base } from '../../site.config.mjs';
import { baseLinksPlugin } from './link-plugin.mjs';
import { version } from './site';

const processor = createSatteriMarkdownProcessor({
  syntaxHighlight: false,
  smartypants: false,
  hastPlugins: [baseLinksPlugin(base)],
});

/** Fill `{version}` placeholders: the version is never typed by hand (content book 8.6). */
export const fill = (text: string) => text.replaceAll('{version}', version);

/** Block Markdown to HTML. */
export async function md(text: string | undefined): Promise<string> {
  if (!text) return '';
  const { code } = await (await processor).render(fill(text));
  return code;
}

/** One line of inline Markdown to HTML, without the wrapping <p>. */
export async function mdInline(text: string | undefined): Promise<string> {
  const html = await md(text);
  return html.trim().replace(/^<p>([\s\S]*)<\/p>$/, '$1');
}

/** Wrap every <table> in a labelled, focusable scroll region (DESIGN.md "Tables"). */
export function wrapTables(html: string, label: string): string {
  return html
    .replace(/<table>/g, `<div class="table-wrap" role="region" aria-label="${label}" tabindex="0"><table class="tbl">`)
    .replace(/<\/table>/g, '</table></div>');
}
