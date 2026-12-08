// One sidebar definition. Starlight's docs navigation, the order of
// llms.txt and llms-full.txt, and the Next links all read it.
//
// Groups and labels: content book 2.3 ("Docs sidebar"). Group labels are not
// links. Slugs: content book 2.2. A slug that has no page fails the build.

/** @param {string} label @param {string} slug */
const page = (label, slug) => ({ label, slug });
/** A CLI command: mono, without the `logcraft` prefix (DESIGN.md, docs sidebar). */
const command = (name) => ({ label: name, slug: `docs/reference/cli/${name}`, attrs: { class: 'cli' } });

export const commands = ['init', 'gen', 'list', 'status', 'version', 'check', 'agents', 'bundle'];

export const sidebar = [
  {
    label: 'Get started',
    items: [
      page('What is logcraft?', 'docs'),
      page('Install', 'docs/install'),
      page('Quickstart', 'docs/quickstart'),
    ],
  },
  {
    label: 'Guides',
    items: [
      page('Use logcraft from a coding agent', 'docs/guides/coding-agents'),
      page('Add logcraft to an existing project', 'docs/guides/add-to-an-existing-project'),
      page('Write a good entry', 'docs/guides/write-an-entry'),
      page('Require entries in CI and git hooks', 'docs/guides/enforce-in-ci'),
      page('Skip the entry requirement', 'docs/guides/skip-a-change'),
      page('Review entries in pull requests', 'docs/guides/review-pull-requests'),
      page('Cut a release', 'docs/guides/cut-a-release'),
      page('Write the version into your manifests', 'docs/guides/version-files'),
      page('Customize entry types and headings', 'docs/guides/custom-types'),
      page('Validate entries in your editor', 'docs/guides/editor-validation'),
    ],
  },
  {
    label: 'Reference',
    items: [
      page('CLI overview', 'docs/reference/cli'),
      { label: 'Commands', items: commands.map(command) },
      page('Configuration', 'docs/reference/config'),
      page('Entry file format', 'docs/reference/entry-file'),
      page('Supported version files', 'docs/reference/version-files'),
      page('JSON output', 'docs/reference/json-output'),
      page('Exit codes and errors', 'docs/reference/exit-codes'),
      page('Glossary', 'docs/reference/glossary'),
    ],
  },
  {
    label: 'Concepts',
    items: [
      page('How logcraft works', 'docs/concepts/how-it-works'),
      page('Why entries and not commit messages', 'docs/concepts/entries-not-commits'),
      page('Designed for callers without a terminal', 'docs/concepts/built-for-agents'),
      page('Monorepos and workspaces', 'docs/concepts/monorepos'),
      page('Design decisions', 'docs/concepts/decisions'),
    ],
  },
];

/** Every slug in sidebar order, with the label of the group it sits in. */
export function sidebarSlugs() {
  /** @type {{ slug: string, group: string }[]} */
  const out = [];
  const walk = (items, group) => {
    for (const item of items) {
      if ('slug' in item) out.push({ slug: item.slug, group });
      else if ('items' in item) walk(item.items, group);
    }
  };
  for (const group of sidebar) walk(group.items, group.label);
  return out;
}
