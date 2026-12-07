#!/usr/bin/env node
// Renders repository sources into site content before `dev`, `check`, and
// `build`. Every output is gitignored; the sources stay where they are
// (tech-stack.md, "Sources that are already files").
//
//   CHANGELOG.md     -> src/content/docs/generated/changelog.md   (/changelog/)
//   docs/glossary.md -> src/content/docs/generated/glossary.md    (/docs/reference/glossary/)
//   docs/adr/*.md    -> src/content/docs/generated/decisions.md   (/docs/concepts/decisions/)
//   schemas/*.json   -> public/schemas/*.json                     (/schemas/*.schema.json)
//
// Set LOGCRAFT_REPO to read the sources from another checkout (default: ..).
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const website = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repoDir = resolve(website, process.env.LOGCRAFT_REPO ?? '..');
const GITHUB = 'https://github.com/mekanics/logcraft';
const generatedDir = join(website, 'src/content/docs/generated');

const read = (path) => readFileSync(join(repoDir, path), 'utf8');

/** Last commit date (YYYY-MM-DD) of a repository path, or undefined outside git. */
function lastCommitDate(path) {
  try {
    const out = execFileSync('git', ['log', '-1', '--format=%cs', '--', path], { cwd: repoDir, encoding: 'utf8' }).trim();
    return out || undefined;
  } catch {
    return undefined;
  }
}

/**
 * YAML front matter from a flat object. Strings are JSON-quoted, which YAML
 * accepts. `lastUpdated` stays unquoted so YAML reads it as a date.
 */
function frontMatter(data) {
  const lines = Object.entries(data)
    .filter(([, v]) => v !== undefined)
    .map(([k, v]) => `${k}: ${typeof v === 'string' && k !== 'lastUpdated' ? JSON.stringify(v) : v}`);
  return `---\n${lines.join('\n')}\n---\n`;
}

/** Turn a link relative to `fromDir` in the repository into a GitHub URL at main. */
function githubUrl(href, fromDir) {
  if (/^[a-z]+:/i.test(href) || href.startsWith('#')) return href;
  const [path, hash = ''] = href.split('#');
  const target = relative(repoDir, resolve(repoDir, fromDir, path)).split('\\').join('/');
  return `${GITHUB}/blob/main/${target}${hash ? `#${hash}` : ''}`;
}

const rewriteRepoLinks = (markdown, fromDir) =>
  markdown.replace(/\]\(([^)\s]+)\)/g, (_, href) => `](${githubUrl(href, fromDir)})`);

// ---------------------------------------------------------------- changelog
// Content book 3.3. Each release becomes a row: the version, date, bump, and
// a Download link on the left; the sections on the right. The wrapper lines
// are layout only, and the Markdown twin drops them (lib/agent-markdown.ts).
function parseVersion(v) {
  return v.split('.').map(Number);
}
function bumpBetween(newer, older) {
  if (!older) return undefined;
  const [a, b] = [parseVersion(newer), parseVersion(older)];
  if (a[0] !== b[0]) return 'major';
  if (a[1] !== b[1]) return 'minor';
  return 'patch';
}

function renderChangelog() {
  const source = read('CHANGELOG.md');
  const releasePattern = /^## \[(\d+\.\d+\.\d+(?:\.\d+)?)\] - (\d{4}-\d{2}-\d{2})\s*$/gm;
  const matches = [...source.matchAll(releasePattern)];
  const releases = matches.map((m, i) => ({
    version: m[1],
    date: m[2],
    body: source.slice(m.index + m[0].length, matches[i + 1]?.index ?? source.length).trim(),
  }));

  const linkIssues = (line) =>
    line.replace(/\(#(\d+)\)/g, (_, n) => `([#${n}](${GITHUB}/issues/${n}))`);

  const rows = releases.map((r, i) => {
    const anchor = `${r.version.replace(/\./g, '')}---${r.date}`;
    const bump = bumpBetween(r.version, releases[i + 1]?.version);
    const tags = [bump, i === 0 ? 'latest' : undefined].filter(Boolean).join(' · ');
    const body = r.body
      .split('\n')
      .map((line) => (line.startsWith('- ') ? linkIssues(line) : line))
      .join('\n');
    return [
      `<section class="lc-release" id="${anchor}">`,
      `<div class="lc-release-meta">`,
      '',
      `## ${r.version}`,
      '',
      r.date,
      '',
      ...(tags ? [tags, ''] : []),
      `[Download v${r.version}](${GITHUB}/releases/tag/v${r.version})`,
      '',
      `</div>`,
      `<div class="lc-release-body">`,
      '',
      body,
      '',
      `</div>`,
      `</section>`,
    ].join('\n');
  });

  const page = [
    frontMatter({
      title: 'Changelog',
      description: 'Every logcraft release and what changed for users, written with logcraft itself.',
      slug: 'changelog',
      type: 'reference',
      generated: true,
      editUrl: `${GITHUB}/tree/main/.changelogs`,
      lastUpdated: lastCommitDate('CHANGELOG.md'),
    }),
    "What changed in each logcraft release. logcraft writes this page's source with its own `bundle` command, from the entries each pull request added.",
    '',
    ...rows.flatMap((row) => [row, '']),
    '<div class="lc-changelog-foot">',
    '',
    `Unreleased changes are in [\`.changelogs/\` on GitHub](${GITHUB}/tree/main/.changelogs).`,
    '',
    '</div>',
    '',
  ].join('\n');
  return page;
}

// ----------------------------------------------------------------- glossary
// Content book 4, /docs/reference/glossary: each term is an H3 so it has an
// anchor; relative links to ADRs become GitHub URLs.
function renderGlossary() {
  const source = read('docs/glossary.md');
  const paragraphs = source.split(/\n{2,}/);
  // The file's intro note ends with the tag legend; keep the legend, drop the rest.
  const legend = source
    .match(/^> Tag legend:([\s\S]*?)(?=\n\n|\n[^>])/m)?.[0]
    .replace(/^> ?/gm, '')
    .replace(/\s*\n\s*/g, ' ')
    .trim();
  const out = [];
  for (const raw of paragraphs) {
    const p = raw.trim();
    if (!p || p.startsWith('# ') || p.startsWith('>')) continue; // file title and its intro note
    const term = p.match(/^\*\*(.+?)\*\*\s*(?:_\((.+?)\)_)?\s*—\s*([\s\S]*)$/);
    if (term) {
      const [, name, tag, definition] = term;
      out.push(`### ${name}`);
      if (tag) out.push(`_(${tag})_`);
      out.push(definition.charAt(0).toUpperCase() + definition.slice(1));
    } else {
      out.push(p);
    }
  }
  return [
    frontMatter({
      title: 'Glossary',
      description: "Definitions of the terms used in logcraft's documentation and CLI output.",
      slug: 'docs/reference/glossary',
      type: 'reference',
      generated: true,
      editUrl: `${GITHUB}/edit/main/docs/glossary.md`,
      lastUpdated: lastCommitDate('docs/glossary.md'),
    }),
    "Definitions of the terms used in logcraft's documentation and CLI output.",
    '',
    ...(legend ? [legend, ''] : []),
    rewriteRepoLinks(out.join('\n\n'), 'docs'),
    '',
  ].join('\n');
}

// ---------------------------------------------------------------- decisions
// Content book 4, /docs/concepts/decisions: number, title, status, from docs/adr/.
function renderDecisions() {
  const dir = 'docs/adr';
  const adrs = readdirSync(join(repoDir, dir))
    .filter((f) => /^ADR-\d+.*\.md$/.test(f))
    .sort()
    .map((file) => {
      const text = read(`${dir}/${file}`);
      const heading = text.match(/^# (ADR-\d+): (.+)$/m);
      const status = text.match(/^\*\*Status\*\*:\s*(.+)$/m)?.[1].trim() ?? 'Unknown';
      return {
        number: heading?.[1] ?? file.slice(0, 7),
        title: heading?.[2].trim() ?? file,
        status: rewriteRepoLinks(status, dir),
        url: `${GITHUB}/blob/main/${dir}/${file}`,
      };
    });
  const table = (rows) =>
    [
      '| ADR | Decision | Status |',
      '| --- | --- | --- |',
      ...rows.map((a) => `| [${a.number}](${a.url}) | ${a.title.replace(/\|/g, '\\|')} | ${a.status} |`),
    ].join('\n');
  const superseded = adrs.filter((a) => /^Superseded/i.test(a.status));
  const proposed = adrs.filter((a) => /^Proposed/i.test(a.status));
  const accepted = adrs.filter((a) => !superseded.includes(a) && !proposed.includes(a));
  const sections = [
    ['Accepted decisions', accepted],
    ['Proposed', proposed],
    ['Superseded', superseded],
  ].filter(([, rows]) => rows.length);
  return [
    frontMatter({
      title: 'Design decisions',
      description:
        'Every design decision in logcraft is recorded as an ADR in the repository; this page lists them with one line each.',
      slug: 'docs/concepts/decisions',
      type: 'explanation',
      generated: true,
      editUrl: `${GITHUB}/tree/main/docs/adr`,
      lastUpdated: lastCommitDate('docs/adr'),
    }),
    'Every design decision in logcraft is recorded as an ADR in the repository; this page lists them with one line each.',
    '',
    ...sections.flatMap(([heading, rows]) => [`## ${heading}`, '', table(rows), '']),
  ].join('\n');
}

// -------------------------------------------------------------------- write
rmSync(generatedDir, { recursive: true, force: true });
mkdirSync(generatedDir, { recursive: true });
writeFileSync(join(generatedDir, 'changelog.md'), renderChangelog());
writeFileSync(join(generatedDir, 'glossary.md'), renderGlossary());
writeFileSync(join(generatedDir, 'decisions.md'), renderDecisions());

const schemasOut = join(website, 'public/schemas');
mkdirSync(schemasOut, { recursive: true });
for (const file of readdirSync(join(repoDir, 'schemas')).filter((f) => f.endsWith('.schema.json'))) {
  copyFileSync(join(repoDir, 'schemas', file), join(schemasOut, file));
}

console.log(`sync-content: changelog, glossary, decisions, schemas from ${relative(website, repoDir) || '.'}`);
