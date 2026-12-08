// /llms.txt (content book 7.1).
import type { APIRoute } from 'astro';
import { textResponse } from '../lib/agent-markdown';
import { llmsTxt } from '../lib/llms';

export const GET: APIRoute = async () => textResponse(await llmsTxt());
