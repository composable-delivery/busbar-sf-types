// Runs every example of busbar-sf-types with exactly its required features, so that the
// command in an example's header is known to work.
//
//   node scripts/run-examples.mjs
//
// The examples read `crates/sf-types/tests/fixtures`, a git submodule. An example without an
// `[[example]]` entry that names its features is an error.
import { execFileSync, spawnSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const PACKAGE = 'busbar-sf-types';

// The arguments of the examples that take any.
const ARGUMENTS = {
  canonical_tree: ['crates/sf-types/tests/fixtures/retrieved/68.0'],
};

const metadata = JSON.parse(
  execFileSync('cargo', ['metadata', '--locked', '--no-deps', '--format-version', '1'], {
    cwd: root,
    encoding: 'utf8',
    maxBuffer: 64 * 1024 * 1024,
  }),
);
const examples = metadata.packages
  .find((p) => p.name === PACKAGE)
  .targets.filter((t) => t.kind.includes('example'));
if (examples.length === 0) throw new Error(`${PACKAGE} has no example`);

const failed = [];
for (const example of examples) {
  const features = example['required-features'] ?? [];
  if (features.length === 0) {
    console.error(`[run-examples] ${example.name}: no required-features in Cargo.toml`);
    failed.push(example.name);
    continue;
  }
  console.log(`[run-examples] ${example.name} (${features.join(',')})`);
  const extra = ARGUMENTS[example.name];
  const { status } = spawnSync(
    'cargo',
    [
      'run', '--quiet', '--locked', '-p', PACKAGE, '--example', example.name,
      '--features', features.join(','),
      ...(extra ? ['--', ...extra] : []),
    ],
    { cwd: root, stdio: 'inherit' },
  );
  if (status !== 0) failed.push(example.name);
}

if (failed.length > 0) {
  console.error(`[run-examples] failed: ${failed.join(', ')}`);
  process.exit(1);
}
console.log(`[run-examples] ${examples.length} examples ran.`);
