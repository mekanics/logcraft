import { defineCollection } from 'astro:content';
import { glob } from 'astro/loaders';
import { z } from 'astro/zod';
import { docsLoader, i18nLoader } from '@astrojs/starlight/loaders';
import { docsSchema, i18nSchema } from '@astrojs/starlight/schema';

export const collections = {
  // Starlight's docs: src/content/docs/** (hand-written) plus the generated
  // pages that scripts/sync-content.mjs writes to src/content/docs/generated/.
  docs: defineCollection({
    loader: docsLoader(),
    schema: docsSchema({
      extend: z.object({
        /** Diátaxis type, written into the Markdown twin's front matter (content book 7.3). */
        type: z.string().optional(),
        /** Set by sync-content.mjs on generated pages: the edit link names the source instead. */
        generated: z.boolean().optional(),
      }),
    }),
  }),
  i18n: defineCollection({ loader: i18nLoader(), schema: i18nSchema() }),
  // Marketing copy: one Markdown file per bespoke page. The .astro page and
  // its Markdown twin both render from the same entry.
  pages: defineCollection({
    loader: glob({ base: './src/content/pages', pattern: '*.md' }),
    schema: z
      .object({
        title: z.string(),
        description: z.string(),
        ogTitle: z.string().optional(),
        h1: z.string(),
      })
      .loose(),
  }),
};
