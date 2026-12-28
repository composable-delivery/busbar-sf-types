// @ts-check
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'astro/config';
import { unified } from '@astrojs/markdown-remark';
import starlight from '@astrojs/starlight';
import { uxKitStarlightPlugin } from '@composable-delivery/generic-ux-kit/starlight';
import { API_DOCS_URL, DOCS_BASE, DOCS_ORIGIN, DOCS_URL, REPO_URL, ROOT_DOCS } from './docs.config.mjs';
import {
  loadStarlightPlugins,
  remarkDocLinks,
  remarkGithubAlerts,
  remarkStripLeadingH1,
  remarkUxBlocks,
  resolveSiteEnv,
} from '@composable-delivery/generic-ux-kit/node';

const siteDir = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(siteDir, '..');
const docsRoot = path.join(repoRoot, 'docs');
const generatedRoot = path.join(siteDir, '.generated');

// ASTRO_SITE and ASTRO_BASE override these: the GitHub Pages workflow sets both from the
// repository's Pages settings.
const { site, base, outDir } = resolveSiteEnv({
  defaultSite: DOCS_ORIGIN,
  defaultBase: DOCS_BASE,
  vercelBase: DOCS_BASE, // Vercel serves this site under /<repo-name>/ too (see vercel.json rewrites)
});

// generic-ux-kit is always used. The MuseLab brand layer is opt-in (MUSELAB_BRAND=true, set by the
// Vercel deployment) and fails loudly if it cannot be loaded.
const extra = await loadStarlightPlugins({
  optIn: {
    envVar: 'MUSELAB_BRAND',
    entry: '@composable-delivery/muselab-ux-kit/starlight#muselabStarlightPlugin',
  },
});

export default defineConfig({
  site,
  base,
  outDir,
  vite: {
    ssr: { noExternal: ['@composable-delivery/generic-ux-kit', ...extra.packages] },
  },
  markdown: {
    processor: unified({
      remarkPlugins: [
        remarkStripLeadingH1,
        // `> [!NOTE]` (GitHub alerts) -> styled asides.
        remarkGithubAlerts,
        // Turns the marked sections of docs/index.md (plain Markdown) into cards.
        remarkUxBlocks,
        [
          remarkDocLinks,
          {
            repoRoot,
            docsRoot,
            generatedRoot,
            base,
            canonicalUrl: DOCS_URL,
            repoBlobUrl: `${REPO_URL}/blob/main/`,
            generatedOrigins: Object.fromEntries(ROOT_DOCS.map((doc) => [`${doc.slug}.md`, doc.source])),
            rootDocs: Object.fromEntries(ROOT_DOCS.map((doc) => [doc.source, doc.slug])),
          },
        ],
      ],
    }),
  },
  integrations: [
    starlight({
      title: 'busbar-sf-types',
      description:
        'Rust types for Salesforce metadata: the documents of the Metadata API, org settings, packaging records and a few standard objects.',
      social: [{ icon: 'github', label: 'GitHub', href: REPO_URL }],
      plugins: [uxKitStarlightPlugin(), ...extra.plugins],
      // docs/404.md is the not-found page, built as an ordinary page of the docs collection.
      disable404Route: true,
      sidebar: [
        {
          label: 'Start here',
          items: [
            { label: 'Overview', link: '/' },
            { label: 'Getting started', slug: 'getting-started' },
          ],
        },
        {
          label: 'How-to guides',
          items: [
            { label: 'Read and write a metadata document', slug: 'how-to/read-and-write-a-document' },
            { label: 'Change a document and keep the rest', slug: 'how-to/change-a-document' },
            { label: 'Compare two copies of a component', slug: 'how-to/compare-two-copies-of-a-component' },
            { label: 'Build a component in Rust', slug: 'how-to/build-a-component' },
            { label: 'Parse a document by the name of its type', slug: 'how-to/parse-by-type-name' },
            { label: 'Look up a metadata type', slug: 'how-to/look-up-a-metadata-type' },
            { label: 'Link a type to its documentation', slug: 'how-to/link-a-type-to-its-documentation' },
            { label: 'Find which input declared a field', slug: 'how-to/find-which-input-declared-a-field' },
            { label: 'Check what an org does not declare', slug: 'how-to/check-what-an-org-declares' },
            { label: 'Find the scratch org features you need', slug: 'how-to/find-scratch-org-requirements' },
            { label: 'Check a document as an API version', slug: 'how-to/check-as-an-api-version' },
            { label: 'Check JSON against a schema', slug: 'how-to/check-json-against-a-schema' },
            { label: 'Read query results into records', slug: 'how-to/read-query-results-into-records' },
            { label: 'Choose Cargo features', slug: 'how-to/choose-features' },
            { label: 'Upgrade from 0.0.1', slug: 'how-to/upgrade-from-0-0-1' },
          ],
        },
        {
          label: 'Reference',
          items: [
            { label: 'Cargo features', slug: 'reference/features' },
            { label: 'Modules', slug: 'reference/modules' },
            { label: 'Stability and support', slug: 'reference/stability' },
            { label: 'Benchmarks', slug: 'reference/benchmarks' },
            { label: 'Generated API docs', link: API_DOCS_URL, attrs: { rel: 'external' } },
            { label: 'Release notes', slug: 'reference/release-notes' },
          ],
        },
        {
          label: 'Explanation',
          items: [
            { label: 'How the types are generated', slug: 'explanation/how-the-types-are-generated' },
            { label: 'Documents, components and nested types', slug: 'explanation/documents-and-components' },
            { label: 'Why docs.rs is built without schemars', slug: 'explanation/docs-rs-without-schemars' },
          ],
        },
        {
          label: 'Project',
          items: [{ label: 'Contributing', slug: 'contributing' }],
        },
      ],
    }),
  ],
});
