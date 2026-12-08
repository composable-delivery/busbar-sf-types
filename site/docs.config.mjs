// Single source of truth for where these docs are published and which repo they document.
// The published URL is always <origin>/<repo-name>/ (the shared docs host serves one path per repo).
// Everything that needs the URL imports it from here; scripts/check-docs-url.mjs verifies the places
// that cannot import it (Markdown and vercel.json) agree with it.
export const DOCS_ORIGIN = 'https://docs.muselab.com';
export const GITHUB_ORG = 'composable-delivery';
export const REPO_NAME = 'busbar-sf-types';

export const DOCS_BASE = `/${REPO_NAME}`;
export const DOCS_URL = `${DOCS_ORIGIN}${DOCS_BASE}/`;
export const REPO_URL = `https://github.com/${GITHUB_ORG}/${REPO_NAME}`;

// The generated API documentation is published by docs.rs, not by this site.
export const API_DOCS_URL = 'https://docs.rs/busbar-sf-types';

// Repo-root documents published as pages: sync-docs.mjs writes each under site/.generated/ with
// frontmatter, and astro.config.mjs maps links to the source file onto the page.
export const ROOT_DOCS = [
  {
    source: 'CHANGES-0.0.2.md',
    slug: 'reference/release-notes',
    title: 'Release notes: 0.0.2',
    description:
      'Every change of busbar-sf-types 0.0.2 from 0.0.1: what to change in a program, what was added, and the lists of types that moved.',
  },
  {
    source: 'CONTRIBUTING.md',
    slug: 'contributing',
    title: 'Contributing',
    description:
      'Where contributions to busbar-sf-types are needed, and how to set up, regenerate and test the repository.',
  },
];
