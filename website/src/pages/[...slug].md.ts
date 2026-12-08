// The Markdown twin of every docs page: /docs/quickstart/ -> /docs/quickstart.md
// (content book 7.3). The twin of `/` is index.md.ts; of `/why/`, why.md.ts.
import type { APIRoute, GetStaticPaths } from 'astro';
import type { CollectionEntry } from 'astro:content';
import { docTwin, markdownResponse, publishedDocs } from '../lib/agent-markdown';

export const getStaticPaths: GetStaticPaths = async () =>
  (await publishedDocs())
    .filter((doc) => doc.id !== 'index')
    .map((doc) => ({ params: { slug: doc.id }, props: { doc } }));

export const GET: APIRoute<{ doc: CollectionEntry<'docs'> }> = ({ props }) => markdownResponse(docTwin(props.doc));
