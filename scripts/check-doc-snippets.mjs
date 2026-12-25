// Compiles and runs every Rust block of docs/**/*.md as a doctest of busbar-sf-types, built
// with the features docs.rs uses.
//
//   node scripts/check-doc-snippets.mjs
//
// A block is compiled as rustdoc compiles one: without `fn main` it is the body of one. Its
// fence may carry rustdoc's attributes (`rust,no_run`, `rust,should_panic`, ...).
//
// A block that is a fragment, because it uses names that the text around it introduces, is
// completed by a comment before its fence. The site does not show the comment; the lines in it
// are compiled before the block:
//
//   <!-- snippet-setup
//   let xml = "<ApexClass/>";
//   -->
//   ```rust
//
// A block may use `serde_json`, which a program that reads JSON depends on itself.
//
// `<!-- snippet-setup fallible` also makes the block the body of a function that returns a
// `Result`, so that it may use `?`.
//
// A block that cannot be compiled at all is marked `<!-- snippet: ignore -->`.
//
// A block after `<!-- example: path#region -->` is a region of an example, often a fragment of
// it. It is not compiled here: check-doc-examples.mjs holds it to the example, which
// run-examples.mjs compiles and runs.
//
// Only a fence that starts its line and is tagged `rust` is checked. A fence tagged `rs` or
// `Rust`, or Rust fenced inside a blockquote or a list marker's line, is an error rather than
// a block that is silently left out.
import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const PACKAGE = 'busbar-sf-types';
const cargo = (args) =>
  execFileSync('cargo', args, {
    cwd: root,
    encoding: 'utf8',
    maxBuffer: 512 * 1024 * 1024,
    stdio: ['ignore', 'pipe', 'inherit'],
  });

/**
 * The page with every line blank except its Rust blocks, so that rustdoc compiles nothing
 * else of it and reports the line numbers of the page.
 */
function rustBlocksOf(text, file) {
  const lines = text.split('\n');
  const out = lines.map(() => '');
  let blocks = 0;
  let ignored = 0;
  let fromExamples = 0;
  let setup = null; // { lines, fallible } of a snippet-setup comment waiting for its fence
  let ignore = false;

  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i];
    if (line.trim() === '<!-- snippet: ignore -->') {
      ignore = true;
      continue;
    }
    const opening = /^<!-- snippet-setup( fallible)?$/.exec(line.trim());
    if (opening) {
      const at = i;
      const body = [];
      for (i += 1; i < lines.length && lines[i].trim() !== '-->'; i += 1) body.push(lines[i]);
      if (i === lines.length) throw new Error(`${file}:${at + 1}: unclosed snippet-setup comment`);
      setup = { lines: body, fallible: Boolean(opening[1]) };
      continue;
    }
    const fence = /^( *)(`{3,}|~{3,})\s*(.*)$/.exec(line);
    if (!fence) {
      if (/^\s*(?:(?:>|[-*+]|\d+[.)])\s*)*(?:`{3,}|~{3,})\s*\{?\.?(?:rust|rs)\b/i.test(line)) {
        throw new Error(`${file}:${i + 1}: a Rust fence here is not checked; start the line with \`\`\`rust`);
      }
      if (line.trim() !== '' && (setup || ignore)) {
        throw new Error(`${file}:${i + 1}: a snippet comment must be followed by a Rust block`);
      }
      continue;
    }

    const [, indent, marker, info] = fence;
    const open = i;
    const body = [];
    const closes = (l) => l.trim().startsWith(marker) && l.trim() === marker[0].repeat(l.trim().length);
    for (i += 1; i < lines.length && !closes(lines[i]); i += 1) {
      body.push(lines[i].startsWith(indent) ? lines[i].slice(indent.length) : lines[i].trimStart());
    }
    if (i === lines.length) throw new Error(`${file}:${open + 1}: unclosed code block`);

    if (!/^rust\b/.test(info)) {
      if (/^\{?\.?(?:rust|rs)\b/i.test(info)) {
        throw new Error(`${file}:${open + 1}: a Rust block is checked only when it is tagged \`rust\``);
      }
      if (setup || ignore) {
        throw new Error(`${file}:${open + 1}: a snippet comment must be followed by a Rust block`);
      }
      continue;
    }
    blocks += 1;
    const attributes = ignore ? `${info},ignore` : info;
    if (/^<!-- example: \S+#\S+ -->$/.test((lines[open - 1] ?? '').trim())) {
      blocks -= 1;
      fromExamples += 1;
      continue;
    }
    if (ignore || /\bignore\b/.test(info)) ignored += 1;

    // The setup lines are hidden lines of the block. The fence moves up into the lines the
    // comment held, so that the lines of the block stay where they are in the page.
    let hidden = setup ? setup.lines.map((l) => (l === '' ? '#' : `# ${l}`)) : [];
    const end = [marker];
    let replaced = body.length + 2;
    if (setup?.fallible) {
      hidden = ['# fn main() -> Result<(), Box<dyn std::error::Error>> {', ...hidden];
      // The closing line takes the blank line that follows the block.
      if ((lines[i + 1] ?? '').trim() !== '') {
        throw new Error(`${file}:${i + 1}: a fallible snippet must be followed by a blank line`);
      }
      end.unshift('# Ok(()) }');
      replaced += 1;
    }
    // The comment holds two lines more than its setup: room for the line that opens `main`.
    out.splice(open - hidden.length, hidden.length + replaced, marker + attributes, ...hidden, ...body, ...end);
    setup = null;
    ignore = false;
  }
  if (setup || ignore) throw new Error(`${file}: a snippet comment at the end of the page`);
  return { text: out.join('\n'), blocks, ignored, fromExamples };
}

const metadata = JSON.parse(cargo(['metadata', '--locked', '--no-deps', '--format-version', '1']));
const features = metadata.packages.find((p) => p.name === PACKAGE).metadata.docs.rs.features;

// The library, and the directories that hold it and its dependencies.
const messages = cargo([
  'build', '--locked', '-p', PACKAGE, '--lib', '--features', features.join(','),
  '--message-format', 'json-render-diagnostics',
]);
const directories = new Set();
let library;
let serdeJson;
for (const line of messages.split('\n')) {
  if (!line.startsWith('{')) continue;
  const message = JSON.parse(line);
  if (message.reason !== 'compiler-artifact') continue;
  for (const file of message.filenames) {
    if (!/\.(rlib|rmeta|so|dylib|dll)$/.test(file)) continue;
    directories.add(path.dirname(file));
    if (message.target.name === 'busbar_sf_types' && file.endsWith('.rlib')) library = file;
    if (message.target.name === 'serde_json' && file.endsWith('.rlib')) serdeJson = file;
  }
}
if (!library) throw new Error('cargo built no rlib of busbar-sf-types');
if (!serdeJson) throw new Error('cargo built no rlib of serde_json');

const work = path.join(metadata.target_directory, 'doc-snippets');
fs.rmSync(work, { recursive: true, force: true });

const pages = fs
  .readdirSync(path.join(root, 'docs'), { recursive: true })
  .map(String)
  .filter((file) => file.endsWith('.md'))
  .sort()
  .map((file) => path.join('docs', file));

let total = 0;
let ignored = 0;
let fromExamples = 0;
const failed = [];
for (const page of pages) {
  const result = rustBlocksOf(fs.readFileSync(path.join(root, page), 'utf8'), page);
  fromExamples += result.fromExamples;
  if (result.blocks === 0) continue;
  total += result.blocks;
  ignored += result.ignored;
  const copy = path.join(work, page);
  fs.mkdirSync(path.dirname(copy), { recursive: true });
  fs.writeFileSync(copy, result.text);
  // The page's path relative to the working directory is the name rustdoc gives its tests.
  const { status } = spawnSync(
    'rustdoc',
    [
      '--test', '--edition', '2021', '--crate-name', 'snippets',
      '--extern', `busbar_sf_types=${library}`,
      '--extern', `serde_json=${serdeJson}`,
      ...[...directories].flatMap((dir) => ['-L', `dependency=${dir}`]),
      page,
    ],
    { cwd: work, stdio: 'inherit' },
  );
  if (status !== 0) failed.push(page);
}

if (total === 0) throw new Error('no Rust block found under docs/');
if (failed.length > 0) {
  console.error(`[check-doc-snippets] failed: ${failed.join(', ')}`);
  process.exit(1);
}
console.log(`[check-doc-snippets] ${total} Rust blocks of docs/ compile (${ignored} ignored, ${fromExamples} left to check-doc-examples).`);
