// robots.txt: allow every crawler, including AI crawlers; the docs exist to be
// read (content book 2.2). An endpoint, not a file in public/, so the Sitemap
// line follows SITE_URL.
import type { APIRoute } from 'astro';
import { textResponse } from '../lib/agent-markdown';
import { absolute } from '../lib/site';

export const GET: APIRoute = () =>
  textResponse(`User-agent: *\nAllow: /\n\nSitemap: ${absolute('/sitemap-index.xml')}\n`);
