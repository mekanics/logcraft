// /llms-full.txt (content book 7.2): the twin of every page linked from
// llms.txt, in the same order, each opened by a `source:` separator.
import type { APIRoute } from 'astro';
import { docBody, publishedDocs, textResponse } from '../lib/agent-markdown';
import { llmsTxt, twinLinks } from '../lib/llms';
import { home, homeTwin, why, whyTwin } from '../lib/pages';
import { href } from '../lib/site';

const stripFrontMatter = (md: string) => md.replace(/^---\n[\s\S]*?\n---\n+/, '');

export const GET: APIRoute = async () => {
  const docs = await publishedDocs();
  const marketing: Record<string, () => Promise<string>> = {
    'index.md': async () => stripFrontMatter(homeTwin(await home())),
    'why.md': async () => stripFrontMatter(whyTwin(await why())),
  };
  const pages = await Promise.all(
    twinLinks(await llmsTxt()).map(async (link) => {
      const slug = link.replace(/\.md$/, '');
      const pagePath = slug === 'index' ? '/' : `/${slug}/`;
      const doc = docs.find((d) => d.id === slug);
      const body = doc ? docBody(doc) : await marketing[link]?.();
      if (!body) throw new Error(`llms-full.txt: no page for ${link}`);
      return `---\nsource: ${href(pagePath)}\n---\n\n${body.trim()}\n`;
    }),
  );
  return textResponse(pages.join('\n'));
};
