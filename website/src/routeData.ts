// Starlight route middleware: what every docs page adds to its <head>.
//
// - <link rel="alternate" type="text/markdown"> to the page's Markdown twin
// - <link rel="describedby"> to llms.txt (content book 7.3)
// - JSON-LD: TechArticle and BreadcrumbList (content book 7.5, tech-stack)
// - the changelog's <title> from content book 3.3
// - `{version}` filled in the title and meta tags (src/lib/version.mjs)
import { defineRouteMiddleware } from '@astrojs/starlight/route-data';
import { sidebarSlugs } from './sidebar.mjs';
import { absolute, fill, href, ogImage, siteUrl, twinPath, version } from './lib/site';
import { softwareApplication } from './lib/structured-data';

const slugs = sidebarSlugs();
const groupOf = new Map(slugs.map(({ slug, group }) => [slug, group]));
/** A sidebar group has no page of its own; its breadcrumb points at the group's first page. */
const firstPageOf = new Map<string, string>();
for (const { slug, group } of slugs) if (!firstPageOf.has(group)) firstPageOf.set(group, slug);

export const onRequest = defineRouteMiddleware((context) => {
  const route = context.locals.starlightRoute;
  const { entry, head } = route;
  const pagePath = entry.id === 'index' ? '/' : `/${entry.id}/`;

  for (const tag of head) {
    if (tag.content) tag.content = fill(tag.content);
    for (const [key, value] of Object.entries(tag.attrs ?? {})) {
      if (typeof value === 'string') tag.attrs![key] = fill(value);
    }
  }
  const title = fill(entry.data.title);
  const description = entry.data.description ? fill(entry.data.description) : undefined;

  if (entry.id === 'changelog') {
    const titleTag = head.find((h) => h.tag === 'title');
    if (titleTag) titleTag.content = 'Changelog — logcraft';
  }

  head.push(
    { tag: 'link', attrs: { rel: 'alternate', type: 'text/markdown', href: href(twinPath(pagePath)) } },
    { tag: 'link', attrs: { rel: 'describedby', href: href('/llms.txt'), type: 'text/plain' } },
    // Starlight already sets twitter:card to summary_large_image; this is the image.
    { tag: 'meta', attrs: { property: 'og:image', content: ogImage.url } },
    { tag: 'meta', attrs: { property: 'og:image:width', content: ogImage.width } },
    { tag: 'meta', attrs: { property: 'og:image:height', content: ogImage.height } },
    { tag: 'meta', attrs: { property: 'og:image:alt', content: ogImage.alt } },
  );

  // Every crumb but the last needs an `item` URL. The group crumb links to the
  // group's first page, and is left out when that page is the docs home
  // (already a crumb) or the page itself.
  const group = groupOf.get(entry.id);
  const groupPage = group ? firstPageOf.get(group) : undefined;
  const crumbs = [
    { name: 'logcraft', item: siteUrl },
    ...(entry.id.startsWith('docs/') ? [{ name: 'Docs', item: absolute('/docs/') }] : []),
    ...(group && groupPage && groupPage !== 'docs' && groupPage !== entry.id
      ? [{ name: group, item: absolute(`/${groupPage}/`) }]
      : []),
    { name: title, item: absolute(pagePath) },
  ];
  const graph = [
    {
      '@type': 'TechArticle',
      headline: title,
      description,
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
