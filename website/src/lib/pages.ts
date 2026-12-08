// The marketing pages' content model (src/content/pages/*.md) and their
// Markdown twins. The .astro page and the twin render from the same entry,
// so the twin cannot drift from the page (tech-stack, "Page and content model").
import { getEntry } from 'astro:content';
import { absolutizeLinks, frontMatter, tidy } from './agent-markdown';
import { fill } from './markdown';
import { href, version } from './site';

/** `{version}` filled in every string of a page's front matter, so no field can miss it. */
function fillAll<T>(value: T): T {
  if (typeof value === 'string') return fill(value) as T;
  if (Array.isArray(value)) return value.map(fillAll) as T;
  if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, fillAll(v)])) as T;
  return value;
}

export interface Link { label: string; href: string }
interface Section { label: string; title: string; body?: string; link?: Link }
type Block =
  | { terminal: string; branch?: string; cwd?: string; context?: string }
  | { file: string; lang: 'yaml' | 'sh'; code: string; note?: string; copy?: boolean };

export interface InstallTab { id: string; label: string; code?: string; link?: Link; note: string }
/** The "Set it up with your agent" button: copies `prompt`, which is also shown on request. */
export interface AgentPrompt { label: string; copied: string; reveal: string; prompt: string }
interface Session { title: string; session: string }

export interface HomeData {
  title: string;
  description: string;
  ogTitle?: string;
  h1: string;
  hero: {
    eyebrow: string[];
    highlight: string;
    lede: string;
    install: { label: string; tabs: InstallTab[]; more: Link };
    agent: AgentPrompt;
    secondary: Link;
    caption: string;
    terminal: { session: string; cwd?: string; branch?: string };
  };
  problem: Section & { before: Session; after: Session; note: string };
  how: Section & { steps: { title: string; body: string; blocks: Block[] }[] };
  alternatives: Section & { rows: { when: string; use: string; self?: boolean }[] };
  agents: Section & { error: string; points: { lead: string; text: string }[]; json: string };
  reviewers: Section;
  versions: Section & { table: string; note: string };
  proof: Section & { links: Link[] };
  install: Section & { archive: { body: string; code: string }; source: { body: string; code: string } };
  faq: Section & { items: { q: string; a: string; link?: Link }[] };
  cta: { title: string; body: string; code: string; primary: Link; secondary: Link };
}

export interface WhyData {
  title: string;
  description: string;
  h1: string;
  lede: string;
  sections: (Section & { id: string })[];
  cta: Link;
}

export async function home(): Promise<HomeData> {
  const entry = await getEntry('pages', 'home');
  if (!entry) throw new Error('src/content/pages/home.md is missing');
  return fillAll(entry.data as unknown as HomeData);
}

export async function why(): Promise<WhyData> {
  const entry = await getEntry('pages', 'why');
  if (!entry) throw new Error('src/content/pages/why.md is missing');
  return fillAll(entry.data as unknown as WhyData);
}

const fence = (lang: string, code: string) => `\`\`\`${lang}\n${code.replace(/\n$/, '')}\n\`\`\``;
const mdLink = (l: Link) => `[${l.label}](${l.href})`;

function blockMarkdown(b: Block): string {
  if ('terminal' in b) return fence('console', b.terminal);
  return [fence(b.lang, `# ${b.file}\n${b.code}`), b.note].filter(Boolean).join('\n\n');
}

function twin(path: string, title: string, body: string): string {
  return `${frontMatter({ title, url: href(path), applies_to: `logcraft ${version}`, type: 'marketing' })}\n${tidy(
    absolutizeLinks(fill(body), path),
  )}\n`;
}

/** /index.md: the copy and the terminal blocks; buttons become links (content book 7.3, rule 9). */
export function homeTwin(d: HomeData): string {
  const h = d.hero;
  const parts = [
    `# ${d.h1}`,
    h.eyebrow.join(' · '),
    h.lede,
    `**${h.install.label}:**`,
    h.install.tabs.map((t) => `- ${t.label}: ${t.code ? `\`${t.code}\`` : mdLink(t.link!)}. ${t.note}`).join('\n'),
    mdLink(h.install.more),
    `**${h.agent.label}:** paste this prompt into your coding agent.`,
    fence('text', h.agent.prompt),
    `- ${mdLink(h.secondary)}`,
    fence('console', h.terminal.session),
    h.caption,
    `## ${d.problem.title}`,
    d.problem.body,
    `**${d.problem.before.title}**`,
    fence('console', d.problem.before.session),
    `**${d.problem.after.title}**`,
    fence('console', d.problem.after.session),
    d.problem.note,
    `## ${d.how.title}`,
    ...d.how.steps.flatMap((s) => [`**${s.title}**`, s.body, ...s.blocks.map(blockMarkdown)]),
    mdLink(d.how.link!),
    `## ${d.alternatives.title}`,
    d.alternatives.body,
    d.alternatives.rows.map((r) => `- ${r.when} ${r.use}`).join('\n'),
    mdLink(d.alternatives.link!),
    `## ${d.agents.title}`,
    d.agents.body,
    fence('console', d.agents.error),
    d.agents.points.map((p) => `- **${p.lead}** ${p.text}`).join('\n'),
    fence('console', d.agents.json),
    mdLink(d.agents.link!),
    `## ${d.reviewers.title}`,
    d.reviewers.body,
    mdLink(d.reviewers.link!),
    `## ${d.versions.title}`,
    d.versions.body,
    d.versions.table,
    d.versions.note,
    `## ${d.proof.title}`,
    d.proof.body,
    d.proof.links.map((l) => `- ${mdLink(l)}`).join('\n'),
    `## ${d.install.title}`,
    d.install.source.body,
    fence('sh', d.install.source.code),
    d.install.archive.body,
    fence('sh', d.install.archive.code),
    mdLink(d.install.link!),
    `## ${d.faq.title}`,
    ...d.faq.items.flatMap((i) => [`### ${i.q}`, i.a, ...(i.link ? [mdLink(i.link)] : [])]),
    `## ${d.cta.title}`,
    d.cta.body,
    fence('sh', d.cta.code),
    `- ${mdLink(d.cta.primary)}`,
    `- ${mdLink(d.cta.secondary)}`,
  ];
  return twin('/', d.title, parts.map((p) => (p ?? '').trim()).filter(Boolean).join('\n\n'));
}

/** /why.md */
export function whyTwin(d: WhyData): string {
  const parts = [`# ${d.h1}`, d.lede, ...d.sections.flatMap((s) => [`## ${s.title}`, s.body ?? '']), mdLink(d.cta)];
  return twin('/why/', d.title, parts.map((p) => (p ?? '').trim()).filter(Boolean).join('\n\n'));
}
