// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import { satteri } from '@astrojs/markdown-satteri';
import { base, site, repo } from './site.config.mjs';
import { sidebar } from './src/sidebar.mjs';
import { baseLinksPlugin, focusableTablesPlugin } from './src/lib/link-plugin.mjs';
import { readVersion, versionPlugin } from './src/lib/version.mjs';

export default defineConfig({
  site,
  base,
  // Directory output with a trailing slash. `build.format: 'file'` makes
  // Starlight write `.html` into every sidebar link (tech-stack, spike finding).
  trailingSlash: 'always',
  markdown: {
    // `--base` must stay two hyphens in prose; smart punctuation would make it an en dash.
    smartypants: false,
    processor: satteri({
      features: { smartPunctuation: false },
      // `{version}` -> the Cargo.toml version, in prose and code (src/lib/version.mjs).
      mdastPlugins: [versionPlugin(readVersion())],
      hastPlugins: [baseLinksPlugin(base), focusableTablesPlugin()],
    }),
  },
  integrations: [
    starlight({
      title: 'logcraft docs',
      titleDelimiter: '—',
      description:
        'One YAML file per change, so parallel pull requests from people and coding agents never conflict. CI checks it; bundle writes CHANGELOG.md and the version.',
      favicon: '/favicon.svg',
      customCss: [
        './src/styles/tokens.css',
        './src/styles/fonts.css',
        './src/styles/site.css',
        './src/styles/starlight.css',
      ],
      components: {
        Header: './src/components/starlight/Header.astro',
        Footer: './src/components/starlight/Footer.astro',
        PageTitle: './src/components/starlight/PageTitle.astro',
      },
      routeMiddleware: './src/routeData.ts',
      sidebar,
      editLink: { baseUrl: `${repo}/edit/main/website/` },
      lastUpdated: true,
      // The 404 page is our own (src/pages/404.astro), with the content book's copy.
      disable404Route: true,
      tableOfContents: { minHeadingLevel: 2, maxHeadingLevel: 3 },
    }),
  ],
});
