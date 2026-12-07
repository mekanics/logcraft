// /why.md: the Markdown twin of Why logcraft, from the same entry as the page.
import type { APIRoute } from 'astro';
import { markdownResponse } from '../lib/agent-markdown';
import { why, whyTwin } from '../lib/pages';

export const GET: APIRoute = async () => markdownResponse(whyTwin(await why()));
