// Starlight route middleware: what every docs page adds to its <head>.
//
// - <link rel="alternate" type="text/markdown"> to the page's Markdown twin
// - <link rel="describedby"> to llms.txt (content book 7.3)
// - JSON-LD: TechArticle and BreadcrumbList (content book 7.5, tech-stack)
// - the changelog's <title> from content book 3.3
import { defineRouteMiddleware } from '@astrojs/starlight/route-data';
import { sidebarSlugs } from './sidebar.mjs';
import { absolute, href, siteUrl, twinPath, version } from './lib/site';
import { softwareApplication } from './lib/structured-data';

const groupOf = new Map(sidebarSlugs().map(({ slug, group }) => [slug, group]));

export const onRequest = defineRouteMiddleware((context) => {
  const route = context.locals.starlightRoute;
  const { entry, head } = route;
  const pagePath = entry.id === 'index' ? '/' : `/${entry.id}/`;

  if (entry.id === 'changelog') {
    const title = head.find((h) => h.tag === 'title');
    if (title) title.content = 'Changelog — logcraft';
  }

  head.push(
    { tag: 'link', attrs: { rel: 'alternate', type: 'text/markdown', href: href(twinPath(pagePath)) } },
    { tag: 'link', attrs: { rel: 'describedby', href: href('/llms.txt'), type: 'text/plain' } },
  );

  const group = groupOf.get(entry.id);
  const crumbs = [
    { name: 'logcraft', item: siteUrl },
    ...(entry.id.startsWith('docs/') && entry.id !== 'docs' ? [{ name: 'Docs', item: absolute('/docs/') }] : []),
    ...(group && entry.id !== 'docs' ? [{ name: group }] : []),
    { name: entry.data.title, item: absolute(pagePath) },
  ];
  const graph = [
    {
      '@type': 'TechArticle',
      headline: entry.data.title,
      description: entry.data.description,
      url: absolute(pagePath),
      ...(route.lastUpdated ? { dateModified: route.lastUpdated.toISOString().slice(0, 10) } : {}),
      about: softwareApplication(version),
    },
    {
      '@type': 'BreadcrumbList',
      itemListElement: crumbs.map((c, i) => ({ '@type': 'ListItem', position: i + 1, ...c })),
    },
  ];
  head.push({
    tag: 'script',
    attrs: { type: 'application/ld+json' },
    content: JSON.stringify({ '@context': 'https://schema.org', '@graph': graph }),
  });
});
