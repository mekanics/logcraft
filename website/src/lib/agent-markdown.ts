// Markdown twins, llms.txt, and llms-full.txt (content book chapter 7).
//
// A twin is the authored Markdown with a few string transforms (tech-stack,
// "Agent-readable outputs"):
//   1. front matter: title, url, applies_to, type
//   2. every link becomes a root path (with the base while there is no custom domain)
//   3. Starlight asides become blockquotes with a bold label
//   4. <!-- generated:... --> fences stay
//   5. MDX imports go; <TabItem label="X"> becomes ### X
//   6. layout-only HTML wrapper lines (the changelog's release rows) go
import { getCollection, type CollectionEntry } from 'astro:content';
import { sidebarSlugs } from '../sidebar.mjs';
import { base, fill, href, version } from './site';
import { rewriteHref } from './link-plugin.mjs';

type Doc = CollectionEntry<'docs'>;

/** Site path of a docs entry: `docs/install` -> `/docs/install/`. */
export const docPath = (doc: Doc) => (doc.id === 'index' ? '/' : `/${doc.id}/`);

/** Apply `fn` to the parts of a Markdown string outside fenced code blocks. */
function outsideFences(markdown: string, fn: (text: string) => string): string {
  const parts = markdown.split(/(^(?:```|~~~)[^\n]*\n[\s\S]*?^(?:```|~~~)[ \t]*$)/m);
  return parts.map((part, i) => (i % 2 === 1 ? part : fn(part))).join('');
}

/** Resolve a link the way the HTML page does, then express it as a root path. */
export function rootPath(link: string, pagePath: string): string {
  if (/^[a-z][a-z0-9+.-]*:/i.test(link) || link.startsWith('#') || link.startsWith('//')) return link;
  if (link.startsWith('/')) return rewriteHref(link, base);
  const resolved = new URL(link, new URL(href(pagePath), 'https://site.invalid'));
  return rewriteHref(resolved.pathname, base) + resolved.search + resolved.hash;
}

/** Content rule 6: every link is an absolute path, so a twin read alone still resolves. */
export function absolutizeLinks(markdown: string, pagePath: string): string {
  return outsideFences(markdown, (text) =>
    text
      // inline links and images: [text](href "title")
      .replace(/(\]\()(<[^>]*>|[^)\s]+)((?:\s+"[^"]*")?\))/g, (_m, open, target, close) => {
        const bare = target.replace(/^<|>$/g, '');
        return `${open}${rootPath(bare, pagePath)}${close}`;
      })
      // reference definitions: [label]: href
      .replace(/^(\s{0,3}\[[^\]]+\]:\s*)(\S+)/gm, (_m, lead, target) => `${lead}${rootPath(target, pagePath)}`),
  );
}

const ASIDE_LABELS: Record<string, string> = { note: 'Note', tip: 'Note', caution: 'Important', danger: 'Important' };

/** Content rule 4: `:::note[Label]` ... `:::` becomes `> **Label** — ...`. */
export function asidesToBlockquotes(markdown: string): string {
  return markdown.replace(
    /^:::(note|tip|caution|danger)(?:\[([^\]]*)\])?[^\n]*\n([\s\S]*?)^:::[ \t]*$/gm,
    (_m, kind: string, label: string | undefined, body: string) => {
      const lines = body.replace(/\n+$/, '').split('\n');
      const heading = `**${label?.trim() || ASIDE_LABELS[kind]}** — `;
      return lines.map((line, i) => (i === 0 ? `> ${heading}${line}` : line ? `> ${line}` : '>')).join('\n');
    },
  );
}

/** Tabs become sections; MDX imports go. */
function flattenMdx(markdown: string): string {
  return markdown
    .replace(/^import\s.+from\s.+;?\s*$/gm, '')
    .replace(/^\s*<TabItem\s+label="([^"]+)"[^>]*>\s*$/gm, '### $1')
    .replace(/^\s*<\/?(Tabs|TabItem)[^>]*>\s*$/gm, '');
}

/** Layout-only wrapper lines in generated pages: `<section ...>`, `</div>`, and the like. */
const stripLayoutHtml = (markdown: string) =>
  outsideFences(markdown, (text) => text.replace(/^<\/?(section|div)\b[^>]*>[ \t]*\n?/gm, ''));

const tidy = (markdown: string) => markdown.replace(/\n{3,}/g, '\n\n').trim();

function frontMatter(fields: Record<string, string | undefined>): string {
  const lines = Object.entries(fields)
    .filter(([, v]) => v)
    .map(([k, v]) => `${k}: ${/[:#'"\[\]{}]|^\s|\s$/.test(v!) ? JSON.stringify(v) : v}`);
  return `---\n${lines.join('\n')}\n---\n`;
}

/** The body of a docs twin: H1 and the transformed Markdown, without front matter. */
export function docBody(doc: Doc): string {
  const pagePath = docPath(doc);
  let body = doc.body ?? '';
  body = flattenMdx(body);
  body = asidesToBlockquotes(body);
  body = stripLayoutHtml(body);
  body = absolutizeLinks(body, pagePath);
  return fill(`# ${doc.data.title}\n\n${tidy(body)}\n`);
}

/** A complete docs twin. */
export function docTwin(doc: Doc): string {
  return `${frontMatter({
    title: fill(doc.data.title),
    url: href(docPath(doc)),
    applies_to: `logcraft ${version}`,
    type: doc.data.type?.toLowerCase(),
  })}\n${docBody(doc)}`;
}

/** Every docs entry that has a page (not drafts). */
export async function publishedDocs(): Promise<Doc[]> {
  return (await getCollection('docs')).filter((d) => !d.data.draft);
}

/** Docs in sidebar order, grouped by sidebar group; pages outside the sidebar are left out. */
export async function docsBySidebarGroup(): Promise<{ group: string; docs: Doc[] }[]> {
  const docs = await publishedDocs();
  const byId = new Map(docs.map((d) => [d.id, d]));
  const groups: { group: string; docs: Doc[] }[] = [];
  for (const { slug, group } of sidebarSlugs()) {
    const doc = byId.get(slug);
    if (!doc) continue;
    let g = groups.find((x) => x.group === group);
    if (!g) groups.push((g = { group, docs: [] }));
    g.docs.push(doc);
  }
  return groups;
}

export const markdownResponse = (body: string) =>
  new Response(body, { headers: { 'Content-Type': 'text/markdown; charset=utf-8' } });
export const textResponse = (body: string) =>
  new Response(body, { headers: { 'Content-Type': 'text/plain; charset=utf-8' } });

export { frontMatter, tidy };
