// Writes one results file from what the benchmarks left behind: the report of `corpus_memory`
// (BENCH_JSON_OUT), Criterion's directory, the logs of `json` and `canonical`, which print
// the sizes of their inputs, and the files `compile-cost.mjs` wrote.
//
//   node benchmarks/scripts/collect.mjs --memory-json memory.json \
//     --criterion-dir target/criterion --json-log json.log --canonical-log canonical.log
//
// The parts of a run may come from several machines. With `--provenance-dir <dir>`, the entries
// of a bench carry the provenance in `<dir>/<part>.provenance.json` (results.mjs), where the
// part of `corpus_memory` is `heap` and that of another bench has its name; a bench without
// such a file was measured here. `--compile-json <a,b>` adds the entries of files that
// `compile-cost.mjs --out` wrote. The parts must be of one commit, the checkout's.
//
// `--require <benches>` and `--compile-sets <sets>` name what the file must hold: a bench
// without numbers, or a set without both build times, fails the command.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import {
  SCHEMA,
  entryMaker,
  parseFlags,
  provenance,
  readJson,
  repoRoot,
  sharedProvenance,
  workspaceVersion,
  writeResults,
} from './results.mjs';

const flags = parseFlags(process.argv.slice(2), ['provisional']);
if (!flags['memory-json']) throw new Error('Provide --memory-json <path>.');

/** The part of a run that measures each bench. */
const PART_OF = { corpus_memory: 'heap' };
const provenances = new Map();
let here = null;
/** The provenance of the part that measured `bench`. */
function provenanceOf(bench) {
  const part = PART_OF[bench] ?? bench;
  if (!provenances.has(part)) {
    const file = flags['provenance-dir'] && path.join(flags['provenance-dir'], `${part}.provenance.json`);
    provenances.set(part, file && fs.existsSync(file) ? readJson(file) : (here ??= provenance()));
  }
  return provenances.get(part);
}
const makers = new Map();
/** An entry of the results, with the provenance of the part that measured its bench. */
function entry(fields) {
  const bench = fields.id.split('/')[0];
  if (!makers.has(bench)) makers.set(bench, entryMaker(provenanceOf(bench)));
  return makers.get(bench)(fields);
}
const memory = readJson(flags['memory-json']);
const api = memory.api_version;
const version = flags.version ?? workspaceVersion();
const results = [];
// P3 is the whole corpus of the API version; a run with some categories only measures less.
const tier = flags.features ? 'P3-subset' : 'P3';

/** The feature of the registry (`features/<id>.md`) each operation belongs to. */
const FEATURE_OF = {
  corpus_memory: { document_tree: 'document-model', parse: 'typed-xml-documents', write: 'typed-xml-documents' },
  corpus: { read_events: 'typed-xml-documents', parse: 'typed-xml-documents', write: 'typed-xml-documents' },
  canonical: {
    parse: 'typed-xml-documents',
    document_parse: 'document-model',
    document_parse_and_digest: 'canonical-digests',
  },
};

// corpus_memory
const HEAP_METRICS = [
  ['peak_per_byte', 'B/B'],
  ['kept_per_byte', 'B/B'],
  ['allocs_per_doc', 'allocations'],
];
function heapEntries(id, common, row, metrics) {
  for (const [metric, unit] of metrics) {
    results.push(entry({ id, ...common, metric, value: row[metric], unit }));
  }
  if (row.largest_peak_bytes !== undefined) {
    const about = { document: row.largest_doc_path, document_bytes: row.largest_doc_bytes };
    results.push(
      entry({ id, ...common, ...about, metric: 'largest_peak', value: row.largest_peak_bytes, unit: 'bytes' }),
    );
  }
}
for (const row of memory.overall) {
  const common = { feature_id: FEATURE_OF.corpus_memory[row.operation], tier, subject: row.operation };
  heapEntries(`corpus_memory/${row.operation}`, common, row, HEAP_METRICS);
}
for (const group of memory.by_feature) {
  const common = { feature_id: 'typed-xml-documents', cargo_feature: group.feature, tier };
  const id = `corpus_memory/by_feature/${group.feature}`;
  results.push(entry({ id, ...common, subject: 'input', metric: 'documents', value: group.documents, unit: 'documents' }));
  results.push(entry({ id, ...common, subject: 'input', metric: 'bytes', value: group.bytes, unit: 'bytes' }));
  heapEntries(`${id}/parse`, { ...common, subject: 'parse' }, group.parse, HEAP_METRICS);
  results.push(
    entry({ id: `${id}/write`, ...common, subject: 'write', metric: 'peak_per_byte', value: group.write.peak_per_byte, unit: 'B/B' }),
  );
}

// Criterion: corpus, by_feature, json and canonical, told apart by the name of the group.
function* estimates(directory) {
  for (const item of fs.readdirSync(directory, { withFileTypes: true })) {
    if (!item.isDirectory()) continue;
    const full = path.join(directory, item.name);
    if (item.name !== 'new') {
      yield* estimates(full);
    } else if (fs.existsSync(path.join(full, 'benchmark.json'))) {
      const bench = readJson(path.join(full, 'benchmark.json'));
      const estimate = readJson(path.join(full, 'estimates.json'));
      const ns = estimate.slope?.point_estimate ?? estimate.mean.point_estimate;
      const sample = path.join(full, 'sample.json');
      const samples = fs.existsSync(sample) ? readJson(sample).times.length : undefined;
      yield { group: bench.group_id, name: bench.function_id, ns, samples, bytes: bench.throughput?.Bytes ?? null };
    }
  }
}

function placeOf(group, name) {
  if (group === api) {
    return { id: `corpus/${name}`, feature_id: FEATURE_OF.corpus[name], tier, subject: name };
  }
  if (group === `canonical ${api}`) {
    return { id: `canonical/${name}`, feature_id: FEATURE_OF.canonical[name], tier, subject: name };
  }
  if (group.startsWith(`${api} json/`)) {
    const type = group.slice(`${api} json/`.length);
    return { id: `json/${type}/${name}`, feature_id: 'json-and-schemars', tier, subject: name, type };
  }
  if (group.startsWith(`${api}/`)) {
    const cargo_feature = group.slice(api.length + 1);
    return { id: `by_feature/${cargo_feature}/${name}`, feature_id: 'typed-xml-documents', cargo_feature, tier, subject: name };
  }
  throw new Error(`No bench is known for the Criterion group "${group}"`);
}

if (flags['criterion-dir'] && fs.existsSync(flags['criterion-dir'])) {
  const found = [...estimates(flags['criterion-dir'])];
  for (const { group, name, ns, samples, bytes } of found) {
    const place = placeOf(group, name);
    if (!place.feature_id) throw new Error(`No feature of the registry for ${place.id}`);
    // `samples` is how many samples Criterion took: more for a short function (the benches'
    // `sampling` module).
    results.push(entry({ ...place, ...(samples ? { samples } : {}), metric: 'time', value: ns, unit: 'ns' }));
    if (bytes !== null) {
      results.push(entry({ ...place, metric: 'throughput', value: bytes / (ns / 1e9) / 2 ** 20, unit: 'MiB/s' }));
    }
  }
}

// The sizes `json` and `canonical` print.
if (flags['json-log']) {
  const log = fs.readFileSync(flags['json-log'], 'utf8');
  const line = /json\/(\w+): (\d+) documents, (\d+) bytes of XML, (\d+) bytes of JSON/g;
  for (const [, type, documents, xml, json] of log.matchAll(line)) {
    const common = { id: `json/${type}/size`, feature_id: 'json-and-schemars', tier, subject: 'size', type };
    results.push(entry({ ...common, metric: 'documents', value: Number(documents), unit: 'documents' }));
    results.push(entry({ ...common, metric: 'xml_bytes', value: Number(xml), unit: 'bytes' }));
    results.push(entry({ ...common, metric: 'json_bytes', value: Number(json), unit: 'bytes' }));
  }
}
if (flags['canonical-log']) {
  const log = fs.readFileSync(flags['canonical-log'], 'utf8');
  const found = log.match(/(\d+) of (\d+) documents have a canonical form, (\d+) bytes/);
  if (found) {
    const common = { id: 'canonical/input', feature_id: 'canonical-digests', tier, subject: 'input' };
    results.push(entry({ ...common, metric: 'documents', value: Number(found[1]), unit: 'documents' }));
    results.push(entry({ ...common, metric: 'bytes', value: Number(found[3]), unit: 'bytes' }));
  }
}

// The compile cost, which `compile-cost.mjs` measured and stamped, in the order of its sets.
const list = (flag) => (flags[flag] ? flags[flag].split(',').filter(Boolean) : []);
const compileSets = list('compile-sets');
const compiled = [];
for (const file of list('compile-json')) {
  const part = readJson(file);
  provenances.set(file, part.environment);
  compiled.push(...part.results.filter((result) => result.bench === 'compile'));
}
const position = (result) => {
  const at = compileSets.indexOf(result.tier);
  return at === -1 ? compileSets.length : at;
};
results.push(...compiled.map((result, i) => [result, i]).sort(([a, i], [b, j]) => position(a) - position(b) || i - j).map(([result]) => result));

// What the file must hold.
const missing = list('require').filter((bench) => !results.some((result) => result.bench === bench));
for (const set of compileSets) {
  for (const mode of ['check', 'release']) {
    const id = `compile/${set}/${mode}`;
    if (!results.some((result) => result.id === id && result.metric === 'wall_time')) missing.push(id);
  }
}
if (missing.length > 0) throw new Error(`The run has no numbers of: ${missing.join(', ')}`);

// A run without a number still names where it was made.
if (provenances.size === 0) provenances.set('here', provenance());
const from = sharedProvenance([...provenances.values()]);
const checkout = execFileSync('git', ['rev-parse', 'HEAD'], { cwd: repoRoot, encoding: 'utf8' }).trim();
if (from.commit !== checkout) {
  throw new Error(`The parts were measured at commit ${from.commit}, and the checkout is ${checkout}`);
}

const out = flags.out ?? path.join(repoRoot, 'benchmarks', 'results', `${version}.json`);
const benches = [...new Set(results.map((result) => result.bench))].sort();
writeResults(out, {
  schema: SCHEMA,
  version,
  provisional: Boolean(flags.provisional) || from.dirty,
  environment: {
    date: new Date().toISOString().slice(0, 10),
    commit: from.commit,
    dirty: from.dirty,
    measured_inputs: from.measured_inputs,
    toolchain: from.toolchain,
    rustc_verbose: from.rustc_verbose,
    runner: from.runner,
    runner_label: from.runner_label,
    fixtures_commit: from.fixtures_commit,
    api_version: api,
    documents: memory.documents,
    bytes: memory.bytes,
    memory_profile: 'bench, opt-level=1, lto=false, codegen-units=16 (benchmarks/scripts/heap.sh)',
    throughput_profile: 'bench (opt-level=3, lto=true, codegen-units=1)',
    run_url: flags['run-url'] ?? null,
  },
  results,
});
console.log(`[collect] Wrote ${path.relative(process.cwd(), out)}: ${results.length} entries of ${benches.join(', ')}.`);
