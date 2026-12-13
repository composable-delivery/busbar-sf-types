// Runs before `astro dev` and `astro build`: checks the docs against the rules a build cannot
// see, and writes the repo-root documents that are published as pages into site/.generated/.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { assertNoTables } from '@composable-delivery/generic-ux-kit/node';
import { ROOT_DOCS } from '../docs.config.mjs';
import { checkDocsUrl } from './check-docs-url.mjs';

const scriptsDir = path.dirname(fileURLToPath(import.meta.url));
const siteDir = path.resolve(scriptsDir, '..');
const repoRoot = path.resolve(siteDir, '..');
const generatedDir = path.join(siteDir, '.generated');

checkDocsUrl(repoRoot);

// The Overview is an introduction for new readers: tables belong on the reference pages.
assertNoTables(path.join(repoRoot, 'docs', 'index.md'), 'Put tables on a reference page and link to it.');

fs.rmSync(generatedDir, { recursive: true, force: true });

for (const doc of ROOT_DOCS) {
  const raw = fs.readFileSync(path.join(repoRoot, doc.source), 'utf8');
  // Starlight renders the title from the frontmatter, so the document's own first heading goes.
  const body = raw.replace(/^# [^\n]+\n+/, '');
  const frontmatter = [
    '---',
    `title: ${JSON.stringify(doc.title)}`,
    `description: ${JSON.stringify(doc.description)}`,
    '---',
    '',
    '',
  ].join('\n');
  const target = path.join(generatedDir, `${doc.slug}.md`);
  fs.mkdirSync(path.dirname(target), { recursive: true });
  fs.writeFileSync(target, `${frontmatter}${body}`);
  console.log(`[sync-docs] Synced ${doc.source} -> site/.generated/${doc.slug}.md`);
}
