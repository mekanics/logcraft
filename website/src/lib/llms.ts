// llms.txt and llms-full.txt (content book 7.1 and 7.2).
//
// The wording is src/llms-template.md, from content book 7.1. `{{version}}`
// is the release version. `{{sidebar}}` becomes one H2 per sidebar group, in
// sidebar order, each page linked to its twin with its front-matter
// description as the note. A page already linked above the marker ("Start
// here") is not repeated. A template section after the marker whose heading
// names a sidebar group is appended to that group (the schemas under
// Reference, Why logcraft under Concepts).
import template from '../llms-template.md?raw';
import { docPath, docsBySidebarGroup } from './agent-markdown';
import { fill, version } from './site';

/** `/docs/install/` -> `docs/install.md`, relative to llms.txt so it resolves with or without the base. */
const relativeTwin = (pagePath: string) => `${pagePath.replace(/^\/+|\/+$/g, '') || 'index'}.md`;

function splitSections(markdown: string): { heading: string; body: string }[] {
  return markdown
    .split(/^## /m)
    .filter((s) => s.trim())
    .map((s) => {
      const [heading, ...rest] = s.split('\n');
      return { heading: heading.trim(), body: rest.join('\n').trim() };
    });
}

export async function llmsTxt(): Promise<string> {
  const filled = template.replaceAll('{{version}}', version);
  const [head, tail = ''] = filled.split('{{sidebar}}');
  const linked = new Set([...head.matchAll(/\]\(([^)]+)\)/g)].map((m) => m[1]));
  const extras = splitSections(tail);
  const groups = await docsBySidebarGroup();

  const generated = groups
    .map(({ group, docs }) => {
      const lines = docs
        .map((doc) => ({ doc, link: relativeTwin(docPath(doc)) }))
        .filter(({ link }) => !linked.has(link))
        .map(({ doc, link }) => fill(`- [${doc.data.title}](${link})${doc.data.description ? `: ${doc.data.description}` : ''}`));
      const extra = extras.find((e) => e.heading === group);
      if (extra) lines.push(extra.body);
      return lines.length ? `## ${group}\n\n${lines.join('\n')}` : '';
    })
    .filter(Boolean);
  const rest = extras.filter((e) => !groups.some((g) => g.group === e.heading)).map((e) => `## ${e.heading}\n\n${e.body}`);

  return `${[head.trim(), ...generated, ...rest].join('\n\n')}\n`;
}

/** Every Markdown twin linked from llms.txt (not the schemas), in that order. */
export function twinLinks(llms: string): string[] {
  return [...llms.matchAll(/\]\(([^)]+\.md)\)/g)].map((m) => m[1]);
}
