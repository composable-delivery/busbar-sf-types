// Fails when a page of docs/ is in no entry of the site's sidebar, so that a reader of the
// site could not find it.
//
//   node scripts/check-orphan-docs.mjs
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const config = fs.readFileSync(path.join(root, 'site', 'astro.config.mjs'), 'utf8');
// Comments are dropped so that a commented-out entry does not count.
const code = config.replace(/^\s*\/\/.*$/gm, '');
const slugs = new Set([...code.matchAll(/\bslug:\s*'([^']+)'/g)].map((match) => match[1]));
// The first page is listed by its link; the not-found page is listed nowhere.
if (/\blink:\s*'\/'/.test(code)) slugs.add('index');
const unlisted = new Set(['404']);

const orphans = fs
  .readdirSync(path.join(root, 'docs'), { recursive: true })
  .map(String)
  .filter((file) => file.endsWith('.md'))
  .map((file) => file.split(path.sep).join('/').replace(/\.md$/, ''))
  .filter((slug) => !slugs.has(slug) && !unlisted.has(slug))
  .sort();

if (orphans.length > 0) {
  console.error(
    `[check-orphan-docs] not in the sidebar of site/astro.config.mjs:\n  - docs/${orphans.join('.md\n  - docs/')}.md`,
  );
  process.exit(1);
}
console.log('[check-orphan-docs] every page of docs/ is in the sidebar.');
