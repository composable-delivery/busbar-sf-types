// Renders docs/reference/benchmarks.md from a results file written by the scripts of
// benchmarks/ (see benchmarks/README.md). Zero external dependencies.
//
//   node site/scripts/render-benchmarks.mjs --results benchmarks/results/0.0.2.json
import fs from 'node:fs';
import path from 'node:path';
import { parseFlags, readJson, repoRoot } from '../../benchmarks/scripts/results.mjs';

const flags = parseFlags(process.argv.slice(2));
if (!flags.results) throw new Error('Provide --results <path>.');
const out = flags.out ?? path.join(repoRoot, 'docs', 'reference', 'benchmarks.md');
const data = readJson(flags.results);
const resultsName = path.basename(flags.results);
const env = data.environment;
const repository = (
  flags.repo ?? fs.readFileSync(path.join(repoRoot, 'Cargo.toml'), 'utf8').match(/^repository = "([^"]+)"/m)[1]
).replace(/\/$/, '');

/** The entries by `id`, each a map of metric to entry. */
const byId = new Map();
for (const result of data.results) {
  if (!byId.has(result.id)) byId.set(result.id, {});
  byId.get(result.id)[result.metric] = result;
}
const get = (id, metric) => byId.get(id)?.[metric]?.value;

const NONE = '—';
const int = (n) => (n === undefined ? NONE : Math.round(n).toLocaleString('en-US'));
const fixed = (n, digits = 2) => (n === undefined ? NONE : n.toFixed(digits));
const bytes = (n) => {
  if (n === undefined) return NONE;
  if (n >= 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(2)} MiB`;
  return n >= 1024 ? `${(n / 1024).toFixed(1)} KiB` : `${n} B`;
};
const duration = (ns) => {
  if (ns === undefined) return NONE;
  if (ns >= 1e9) return `${(ns / 1e9).toFixed(3)} s`;
  if (ns >= 1e6) return `${(ns / 1e6).toFixed(2)} ms`;
  return ns >= 1e3 ? `${(ns / 1e3).toFixed(1)} µs` : `${ns.toFixed(0)} ns`;
};
const rate = (n) => (n === undefined ? NONE : `${n.toFixed(1)} MiB/s`);
const ratio = (value, base) => (value && base ? `${(value / base).toFixed(2)}×` : NONE);
const table = (heads, rows) => [
  `| ${heads.join(' | ')} |`,
  `|${heads.map((head, i) => (i === 0 ? '---' : '---:')).join('|')}|`,
  ...rows.map((cells) => `| ${cells.join(' | ')} |`),
];
const PENDING = '*No numbers yet: the release run fills this section.*';
const tableOr = (heads, rows) => (rows.length > 0 ? table(heads, rows) : [PENDING]);
/** The third part of the ids that start with `prefix`, in the order of the results. */
const namesAfter = (prefix) => [
  ...new Set(
    data.results.filter((r) => r.id.startsWith(prefix)).map((r) => r.id.slice(prefix.length).split('/')[0]),
  ),
];

const commit = (sha) => `[\`${sha.slice(0, 8)}\`](${repository}/commit/${sha})`;
const meta = [
  `API version \`${env.api_version}\``,
  `${int(env.documents)} documents (${bytes(env.bytes)})`,
  `commit ${commit(env.commit)}`,
  ...(env.measured_inputs ? [`measured inputs \`${env.measured_inputs.slice(0, 8)}\``] : []),
  `\`${env.toolchain}\``,
  `runner \`${env.runner}\``,
  `fixtures \`${env.fixtures_commit?.slice(0, 8) ?? 'unknown'}\``,
  `${env.date}`,
  ...(env.run_url ? [`[workflow run](${env.run_url})`] : []),
];

// The machines, when the benches did not all run on one: `<label>; <CPU>` of each entry.
const benchesOn = new Map();
for (const result of data.results) {
  if (!benchesOn.has(result.runner)) benchesOn.set(result.runner, new Set());
  benchesOn.get(result.runner).add(result.bench);
}
const cpuOf = (runner) => runner.split('; ').slice(1).join('; ') || runner;
const machines =
  benchesOn.size > 1
    ? [
        '>',
        `> The parts of the run were measured on runners of their own. Their CPUs: ${[...benchesOn]
          .map(([runner, benches]) => `${[...benches].map((bench) => `\`${bench}\``).join(', ')} on \`${cpuOf(runner)}\``)
          .join('; ')}.`,
      ]
    : [];

// How many samples Criterion took, where the results say.
const sampleCounts = data.results.map((result) => result.samples).filter((samples) => samples !== undefined);
const sampled =
  sampleCounts.length > 0
    ? ` Each function took between ${Math.min(...sampleCounts)} and ${Math.max(...sampleCounts)} samples: the most when one iteration is short, the fewest when it is one pass over the whole corpus.`
    : '';

// Heap
const operations = ['document_tree', 'parse', 'write'].filter((op) => byId.has(`corpus_memory/${op}`));
const heapRows = operations.map((op) => {
  const id = `corpus_memory/${op}`;
  const largest = byId.get(id).largest_peak;
  return [
    `\`${op}\``,
    fixed(get(id, 'peak_per_byte')),
    fixed(get(id, 'kept_per_byte')),
    fixed(get(id, 'allocs_per_doc'), 1),
    largest
      ? `${bytes(largest.value)} for ${bytes(largest.document_bytes)} of \`${largest.document.replace(`retrieved/${env.api_version}/`, '').replace(/\|/g, '\\|')}\``
      : NONE,
  ];
});
const features = namesAfter('corpus_memory/by_feature/');
const featureHeapRows = features.map((feature) => {
  const id = `corpus_memory/by_feature/${feature}`;
  return [
    `\`${feature}\``,
    int(get(id, 'documents')),
    bytes(get(id, 'bytes')),
    fixed(get(`${id}/parse`, 'peak_per_byte')),
    fixed(get(`${id}/parse`, 'kept_per_byte')),
    fixed(get(`${id}/parse`, 'allocs_per_doc'), 1),
    fixed(get(`${id}/write`, 'peak_per_byte')),
  ];
});

// Throughput
const throughputRows = (prefix, names, base) =>
  names
    .filter((name) => byId.has(`${prefix}/${name}`))
    .map((name) => [
      `\`${name}\``,
      duration(get(`${prefix}/${name}`, 'time')),
      rate(get(`${prefix}/${name}`, 'throughput')),
      ratio(get(`${prefix}/${name}`, 'time'), get(`${prefix}/${base}`, 'time')),
    ]);
// In the order of the heap table: descending input bytes.
const timedFeatures = features.filter((feature) => byId.has(`by_feature/${feature}/parse`));
const featureRows = timedFeatures.map((feature) => {
  const id = (name) => `by_feature/${feature}/${name}`;
  const size = `corpus_memory/by_feature/${feature}`;
  return [
    `\`${feature}\``,
    bytes(get(size, 'bytes')),
    rate(get(id('read_events'), 'throughput')),
    rate(get(id('parse'), 'throughput')),
    ratio(get(id('parse'), 'time'), get(id('read_events'), 'time')),
    rate(get(id('write'), 'throughput')),
  ];
});
const jsonRows = namesAfter('json/').map((type) => {
  const id = (name) => `json/${type}/${name}`;
  return [
    `\`${type}\``,
    rate(get(id('from_xml'), 'throughput')),
    rate(get(id('to_xml'), 'throughput')),
    rate(get(id('from_json'), 'throughput')),
    rate(get(id('to_json'), 'throughput')),
    ratio(get(id('size'), 'json_bytes'), get(id('size'), 'xml_bytes')),
  ];
});

// Compile cost
const compileRows = namesAfter('compile/').map((set) => {
  const check = `compile/${set}/check`;
  const release = `compile/${set}/release`;
  const seconds = (id) => (get(id, 'wall_time') === undefined ? NONE : `${get(id, 'wall_time').toFixed(1)} s`);
  return [
    `\`${set}\``,
    seconds(check),
    bytes(get(check, 'peak_rss')),
    seconds(release),
    bytes(get(release, 'peak_rss')),
    bytes(get(release, 'rlib_size')),
  ];
});
const compiled = data.results.filter((result) => result.bench === 'compile');
const compileFrom = [...new Set(compiled.map((r) => `commit ${commit(r.commit)} on \`${r.runner}\` (${r.profile})`))];

const lines = [
  '---',
  'title: Benchmarks',
  'description: Heap memory, throughput and compile cost of busbar-sf-types, measured over retrieved Salesforce metadata.',
  '---',
  '',
  '# Benchmarks',
  '',
  `What reading, writing and building busbar-sf-types ${data.version} costs, measured over the metadata documents retrieved from one Salesforce org. This page is rendered from [\`benchmarks/results/${resultsName}\`](${repository}/blob/main/benchmarks/results/${resultsName}) by \`site/scripts/render-benchmarks.mjs\`.`,
  '',
  ...(data.provisional
    ? [
        '> [!WARNING]',
        '> **Provisional numbers**, to be replaced by a run of the Benchmarks workflow on the code being released.',
        '',
      ]
    : []),
  '> [!NOTE]',
  `> Measured on ${meta.join(' · ')}.`,
  '>',
  '> Heap numbers are counted by the allocator and are the same on every run of one build. Times come from shared runners: compare them within one bench of one run, for example against `read_events`, and not across benches or runs.',
  ...machines,
  '',
  '## Heap memory',
  '',
  `\`corpus_memory\`: what each operation allocates, document by document. Built as \`${env.memory_profile}\`. These are the numbers a pull request is gated on.`,
  '',
  '`document_tree` reads the lossless `Document`; `parse` is `parse_component` (the check of the document against its type, then the typed read); `write` writes the typed component. *Peak / byte* is the most heap in use during the operation per byte of XML, *kept / byte* what the result still holds, *allocs / doc* the mean number of allocations.',
  '',
  ...tableOr(['Operation', 'Peak / byte', 'Kept / byte', 'Allocs / doc', 'Largest single-document peak'], heapRows),
  '',
  '## Throughput',
  '',
  `\`corpus\`: every document once per iteration. \`read_events\` is the XML reader alone, the floor for any read. Built as \`${env.throughput_profile}\`, as are the benches below.${sampled}`,
  '',
  ...tableOr(['Operation', 'Time', 'Throughput', 'vs. `read_events`'], throughputRows('corpus', ['read_events', 'parse', 'write'], 'read_events')),
  '',
  '## Canonical digests',
  '',
  '`canonical`: what change detection costs over the documents that have a canonical form. `parse` is the typed read for comparison, `document_parse` the lossless tree alone, and `document_parse_and_digest` the tree and its BLAKE3 digest.',
  '',
  ...tableOr(['Operation', 'Time', 'Throughput', 'vs. `parse`'], throughputRows('canonical', ['parse', 'document_parse', 'document_parse_and_digest'], 'parse')),
  '',
  '## JSON beside XML',
  '',
  '`json`: reading and writing the same components as XML and as JSON, for the three types with the most bytes. All four rates are over the XML bytes, so they compare as documents per second do.',
  '',
  ...tableOr(['Type', 'Read XML', 'Write XML', 'Read JSON', 'Write JSON', 'JSON size / XML size'], jsonRows),
  '',
  '## By Cargo feature',
  '',
  '### Throughput',
  '',
  '`by_feature`: the throughput benchmark for the features whose documents hold the most bytes. The others are too small to time reliably.',
  '',
  ...tableOr(['Feature', 'Input', '`read_events`', 'Parse', 'Parse time / reader time', 'Write'], featureRows),
  '',
  '### Heap memory',
  '',
  '`corpus_memory` again, for every feature, in descending order of input bytes.',
  '',
  ...tableOr(['Feature', 'Docs', 'Input', 'Parse peak / byte', 'Parse kept / byte', 'Parse allocs / doc', 'Write peak / byte'], featureHeapRows),
  '',
  '## Compile cost',
  '',
  'A clean build of the library and its dependencies for each feature set: `default`, the two groups, the `permissions` category, and each capability feature added to the default. *Peak memory* is that of the largest compiler process.',
  '',
  ...tableOr(['Feature set', '`check`', '`check` peak memory', 'Release build', 'Release peak memory', '`.rlib`'], compileRows),
  ...(compileFrom.length > 0 ? ['', `Measured at ${compileFrom.join('; ')}.`] : []),
  '',
  '## Reproducing',
  '',
  `One command runs everything on this page and rewrites it; [\`benchmarks/README.md\`](${repository}/blob/main/benchmarks/README.md) says how.`,
  '',
  '```bash',
  'benchmarks/run-release.sh',
  '```',
  '',
  'Each bench on its own:',
  '',
  '```bash',
  'benchmarks/scripts/heap.sh memory.json   # corpus_memory, as the pull-request gate builds it',
  'cargo bench -p busbar-sf-types --bench corpus --features all-types,dyn-component',
  'cargo bench -p busbar-sf-types --bench by_feature --features all-types,dyn-component',
  'cargo bench -p busbar-sf-types --bench json --features all-types,dyn-component',
  'cargo bench -p busbar-sf-types --bench canonical --features all-types,dyn-component,canonical',
  '',
  '# One category, for a fast build',
  'cargo bench -p busbar-sf-types --bench by_feature --no-default-features --features permissions,dyn-component',
  '```',
  '',
  'See [Cargo features](./features.md) for the category features.',
  '',
];

fs.mkdirSync(path.dirname(out), { recursive: true });
fs.writeFileSync(out, lines.join('\n'));
console.log(`[render-benchmarks] Wrote ${path.relative(process.cwd(), out)} from ${data.results.length} results.`);
