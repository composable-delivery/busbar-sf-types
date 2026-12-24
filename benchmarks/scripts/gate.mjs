// Compares the heap numbers of one `corpus_memory` run with the committed baseline, and fails
// when an operation needs more than the tolerance allows. Heap numbers only: they are the same
// on every run of one build, and wall time on a shared runner is not.
//
//   node benchmarks/scripts/gate.mjs --memory-json memory.json
//   node benchmarks/scripts/gate.mjs --memory-json memory.json --update   # write the baseline
//
// Exit status: 0 within tolerance, 1 over it or the inputs are not comparable.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseFlags, provenance, readJson, repoRoot } from './results.mjs';

export const TOLERANCE = 0.03;
export const METRICS = ['peak_per_byte', 'allocs_per_doc'];

/** The part of a `corpus_memory` report the baseline keeps. */
export function baselineOf(memory, from) {
  const keep = (row) => ({
    peak_per_byte: row.peak_per_byte,
    ...(row.allocs_per_doc === undefined ? {} : { allocs_per_doc: row.allocs_per_doc }),
  });
  return {
    api_version: memory.api_version,
    documents: memory.documents,
    bytes: memory.bytes,
    commit: from.commit,
    toolchain: from.toolchain,
    runner: from.runner,
    overall: Object.fromEntries(memory.overall.map((row) => [row.operation, keep(row)])),
    by_feature: Object.fromEntries(
      memory.by_feature.map((group) => [group.feature, { parse: keep(group.parse), write: keep(group.write) }]),
    ),
  };
}

const change = (now, then) => (then === 0 ? (now === 0 ? 0 : Infinity) : now / then - 1);

/**
 * The verdict on `memory` against `baseline`: `rows` for every gated number, `problems` that make
 * the run incomparable, `notes` on single features (reported, never gated), and `ok`.
 */
export function compare(baseline, memory, tolerance = TOLERANCE) {
  const problems = [];
  for (const key of ['api_version', 'documents', 'bytes']) {
    if (baseline[key] !== memory[key]) {
      problems.push(`the corpus differs: ${key} is ${memory[key]}, the baseline has ${baseline[key]}`);
    }
  }
  const measured = new Map(memory.overall.map((row) => [row.operation, row]));
  const rows = [];
  for (const [operation, expected] of Object.entries(baseline.overall)) {
    const actual = measured.get(operation);
    if (!actual) {
      problems.push(`the run has no "${operation}" row`);
      continue;
    }
    for (const metric of METRICS) {
      const delta = change(actual[metric], expected[metric]);
      rows.push({
        operation,
        metric,
        baseline: expected[metric],
        actual: actual[metric],
        delta,
        // A number that is not there must not pass.
        failed: !(delta <= tolerance),
        improved: delta < -tolerance,
      });
    }
  }
  if (rows.length === 0) problems.push('the baseline gates nothing');
  const notes = [];
  for (const group of memory.by_feature ?? []) {
    const expected = baseline.by_feature?.[group.feature];
    if (!expected) continue;
    for (const [operation, metric] of [['parse', 'peak_per_byte'], ['parse', 'allocs_per_doc'], ['write', 'peak_per_byte']]) {
      const delta = change(group[operation][metric], expected[operation][metric]);
      if (Math.abs(delta) > tolerance) notes.push({ feature: group.feature, operation, metric, delta });
    }
  }
  return { rows, problems, notes, ok: problems.length === 0 && rows.every((row) => !row.failed) };
}

const percent = (delta) => `${delta >= 0 ? '+' : ''}${(delta * 100).toFixed(2)}%`;

export function report({ rows, problems, notes, ok }, tolerance = TOLERANCE) {
  const lines = [
    `### Heap gate: ${ok ? 'passed' : 'FAILED'}`,
    '',
    `Tolerance: +${(tolerance * 100).toFixed(0)}% on peak heap per input byte and on allocations per document.`,
    '',
    '| Operation | Metric | Baseline | This run | Change | |',
    '|---|---|---:|---:|---:|---|',
    ...rows.map(
      (row) =>
        `| \`${row.operation}\` | ${row.metric} | ${row.baseline.toFixed(3)} | ${row.actual.toFixed(3)} | ${percent(row.delta)} | ${row.failed ? 'over' : row.improved ? 'better' : ''} |`,
    ),
  ];
  for (const problem of problems) lines.push('', `Not comparable: ${problem}.`);
  if (notes.length > 0) {
    lines.push('', `Single features that moved by more than the tolerance (reported, not gated): ${notes.length}`, '');
    for (const note of notes.slice(0, 20)) {
      lines.push(`- \`${note.feature}\` ${note.operation} ${note.metric} ${percent(note.delta)}`);
    }
  }
  if (!ok) {
    lines.push(
      '',
      'If the growth is intended, write a new baseline in this pull request and say why:',
      '`benchmarks/scripts/heap.sh memory.json && node benchmarks/scripts/gate.mjs --memory-json memory.json --update`',
    );
  }
  return `${lines.join('\n')}\n`;
}

function main() {
  const flags = parseFlags(process.argv.slice(2), ['update']);
  if (!flags['memory-json']) throw new Error('Provide --memory-json <path>.');
  const file = flags.baseline ?? path.join(repoRoot, 'benchmarks', 'baseline', 'heap.json');
  const memory = readJson(flags['memory-json']);
  if (flags.update) {
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, `${JSON.stringify(baselineOf(memory, provenance()), null, 1)}\n`);
    console.log(`[gate] Wrote ${path.relative(process.cwd(), file)}.`);
    return;
  }
  const tolerance = flags.tolerance === undefined ? TOLERANCE : Number(flags.tolerance);
  const baseline = readJson(file);
  const verdict = compare(baseline, memory, tolerance);
  const text = report(verdict, tolerance);
  console.log(text);
  if (process.env.GITHUB_STEP_SUMMARY) fs.appendFileSync(process.env.GITHUB_STEP_SUMMARY, text);
  if (!verdict.ok) process.exitCode = 1;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
