// Checks that each block of docs/**/*.md taken from an example is that code.
//
//   node scripts/check-doc-examples.mjs
//
// A comment names the example and a region of it, and the block follows it:
//
//   <!-- example: crates/sf-types/examples/registry.rs#classify -->
//   ```rust
//
// In the example the region is the lines between `// region: classify` and `// endregion`.
// The block must be those lines with their common indentation removed. check-doc-snippets.mjs
// does not compile such a block: scripts/run-examples.mjs compiles and runs the example.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const EXAMPLES = 'crates/sf-types/examples/';
const MARKER = /^<!-- example: (\S+)#(\S+) -->$/;

/** The lines with the indentation every line that is not blank shares removed. */
function dedent(lines) {
  const indents = lines.filter((l) => l.trim() !== '').map((l) => l.length - l.trimStart().length);
  const common = indents.length === 0 ? 0 : Math.min(...indents);
  return lines.map((l) => l.slice(common).trimEnd());
}

/** The regions of an example, by name. A region may hold another; its marker lines are left out. */
function regionsOf(file) {
  const regions = new Map();
  const open = [];
  fs.readFileSync(path.join(root, file), 'utf8').split('\n').forEach((line, i) => {
    const start = /^\s*\/\/ region: (\S+)$/.exec(line);
    if (start) {
      if (regions.has(start[1])) throw new Error(`${file}:${i + 1}: a second region ${start[1]}`);
      regions.set(start[1], []);
      open.push(start[1]);
    } else if (/^\s*\/\/ endregion\b/.test(line)) {
      if (open.pop() === undefined) throw new Error(`${file}:${i + 1}: endregion without region`);
    } else {
      for (const name of open) regions.get(name).push(line);
    }
  });
  if (open.length > 0) throw new Error(`${file}: region ${open.join(', ')} is not closed`);
  return regions;
}

/** The first lines that differ, with a few lines around them. */
function difference(page, example) {
  let at = 0;
  while (at < page.length && at < example.length && page[at] === example[at]) at += 1;
  const show = (mark, lines) => lines.slice(Math.max(0, at - 2), at + 4).map((l) => `  ${mark} ${l}`);
  return [
    `  first difference at line ${at + 1} of the block`,
    '  --- example',
    ...show('-', example),
    '  +++ page',
    ...show('+', page),
  ].join('\n');
}

const pages = fs
  .readdirSync(path.join(root, 'docs'), { recursive: true })
  .map(String)
  .filter((file) => file.endsWith('.md'))
  .sort()
  .map((file) => path.join('docs', file));

const cache = new Map();
const problems = [];
let checked = 0;
for (const page of pages) {
  const lines = fs.readFileSync(path.join(root, page), 'utf8').split('\n');
  for (let i = 0; i < lines.length; i += 1) {
    if (!lines[i].trim().startsWith('<!-- example')) continue;
    const at = `${page}:${i + 1}`;
    const marker = MARKER.exec(lines[i].trim());
    if (!marker) {
      problems.push(`${at}: not of the form <!-- example: path#region -->`);
      continue;
    }
    const [, file, name] = marker;
    if (!file.startsWith(EXAMPLES) || !fs.existsSync(path.join(root, file))) {
      problems.push(`${at}: ${file} is not an example of the crate`);
      continue;
    }
    if (!/^ *```rust\b/.test(lines[i + 1] ?? '')) {
      problems.push(`${at}: the next line does not open a rust block`);
      continue;
    }
    const indent = lines[i + 1].indexOf('`');
    const body = [];
    for (i += 2; i < lines.length && lines[i].trim() !== '```'; i += 1) {
      body.push(lines[i].slice(indent).trimEnd());
    }
    if (i === lines.length) {
      problems.push(`${at}: unclosed code block`);
      continue;
    }
    if (!cache.has(file)) cache.set(file, regionsOf(file));
    const region = cache.get(file).get(name);
    if (region === undefined) {
      problems.push(`${at}: ${file} has no region ${name}`);
      continue;
    }
    const expected = dedent(region);
    checked += 1;
    if (expected.join('\n') !== body.join('\n')) {
      problems.push(`${at}: the block is not region ${name} of ${file}\n${difference(body, expected)}`);
    }
  }
}

if (problems.length > 0) {
  console.error(problems.join('\n'));
  console.error(`[check-doc-examples] ${problems.length} problem(s)`);
  process.exit(1);
}
if (checked === 0) throw new Error('no block under docs/ is taken from an example');
console.log(`[check-doc-examples] ${checked} blocks of docs/ are the regions of their examples.`);
