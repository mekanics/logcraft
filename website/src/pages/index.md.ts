// /index.md: the Markdown twin of Home, from the same entry as the page.
import type { APIRoute } from 'astro';
import { markdownResponse } from '../lib/agent-markdown';
import { home, homeTwin } from '../lib/pages';

export const GET: APIRoute = async () => markdownResponse(homeTwin(await home()));
