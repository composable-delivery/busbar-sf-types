// Checks the built site: every page the sidebar names exists, and every internal link and
// fragment of every HTML file in the output directory resolves to a file and an element id.
// Run after `npm run build`, with the same ASTRO_BASE (and ASTRO_OUT_DIR) as the build.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { resolveSiteEnv } from '@composable-delivery/generic-ux-kit/node';
import { DOCS_BASE, DOCS_ORIGIN } from '../docs.config.mjs';

const siteDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const { base, outDir } = resolveSiteEnv({ defaultSite: DOCS_ORIGIN, defaultBase: DOCS_BASE, vercelBase: DOCS_BASE });
const dist = path.resolve(siteDir, outDir);
const prefix = `/${base}/`.replace(/\/+/g, '/');

if (!fs.existsSync(path.join(dist, 'index.html'))) {
  throw new Error(`${dist} holds no index.html. Run "npm run build" first.`);
}

const htmlFiles = fs
  .readdirSync(dist, { recursive: true })
  .map(String)
  .filter((file) => file.endsWith('.html'));

const ATTRIBUTE = /\s(?:href|src)="([^"]*)"/g;
const ID = /\sid="([^"]*)"/g;
const decode = (text) => text.replace(/&amp;/g, '&').replace(/&#x26;/gi, '&').replace(/&#38;/g, '&');

/** The ids of each built HTML file, read once. */
const idsByFile = new Map();
function idsOf(file) {
  if (!idsByFile.has(file)) {
    const html = fs.readFileSync(file, 'utf8');
    idsByFile.set(file, new Set([...html.matchAll(ID)].map((match) => decode(match[1]))));
  }
  return idsByFile.get(file);
}

/** The file of the output directory that a site path names, or null. */
function fileFor(pathname) {
  // The base path without its trailing slash names the first page too.
  if (`${pathname}/` === prefix) return path.join(dist, 'index.html');
  if (!pathname.startsWith(prefix)) return null;
  const relative = decodeURIComponent(pathname.slice(prefix.length));
  const target = path.join(dist, relative);
  if (relative === '' || relative.endsWith('/')) return path.join(target, 'index.html');
  if (fs.existsSync(target) && fs.statSync(target).isDirectory()) return path.join(target, 'index.html');
  return target;
}

const problems = [];
let checked = 0;

for (const file of htmlFiles) {
  const html = fs.readFileSync(path.join(dist, file), 'utf8');
  // The URL of the page, so that relative links resolve as a browser resolves them.
  const pagePath = prefix + file.split(path.sep).join('/').replace(/(^|\/)index\.html$/, '$1');
  const pageUrl = new URL(pagePath, 'http://site.invalid');

  for (const [, raw] of html.matchAll(ATTRIBUTE)) {
    const link = decode(raw);
    if (link === '' || /^[a-z][a-z0-9+.-]*:/i.test(link) || link.startsWith('//')) continue;
    const url = new URL(link, pageUrl);
    checked += 1;

    const target = fileFor(url.pathname);
    if (target === null) {
      problems.push(`${file}: ${link} is outside the base path ${prefix}`);
      continue;
    }
    if (!fs.existsSync(target)) {
      problems.push(`${file}: ${link} names no file of the built site`);
      continue;
    }
    const fragment = decodeURIComponent(url.hash.slice(1));
    if (fragment && target.endsWith('.html') && !idsOf(target).has(fragment)) {
      problems.push(`${file}: ${link} names no element with the id "${fragment}"`);
    }
  }
}

if (problems.length > 0) {
  throw new Error(`${problems.length} broken internal links in ${dist}:\n  - ${problems.join('\n  - ')}`);
}
console.log(`[check-links] ${htmlFiles.length} HTML files, ${checked} internal links and fragments under ${prefix}: all resolve.`);
