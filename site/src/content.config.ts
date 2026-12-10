import { defineCollection } from 'astro:content';
import { glob } from 'astro/loaders';
import { i18nLoader } from '@astrojs/starlight/loaders';
import { docsSchema, i18nSchema } from '@astrojs/starlight/schema';

// Plain Markdown documentation lives in `../docs/`. The repo-root documents listed in
// `docs.config.mjs` are synced with Starlight frontmatter into `site/.generated/` at build time.
const SOURCES = ['site/.generated/', 'docs/'];

export const collections = {
  docs: defineCollection({
    loader: glob({
      base: '..',
      pattern: ['docs/**/*.{md,mdx}', 'site/.generated/**/*.md'],
      generateId: ({ entry }) => {
        const prefix = SOURCES.find((p) => entry.startsWith(p)) ?? '';
        return entry.slice(prefix.length).replace(/\.(md|mdx)$/, '');
      },
    }),
    schema: docsSchema(),
  }),
  // The interface text of Starlight: `src/content/i18n/en.json` overrides a string.
  i18n: defineCollection({ loader: i18nLoader(), schema: i18nSchema() }),
};
