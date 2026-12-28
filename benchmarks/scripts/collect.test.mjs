// node --test benchmarks/scripts/collect.test.mjs
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { problems } from './check-results.mjs';
import { measuredInputs, readJson, repoRoot } from './results.mjs';

const directory = path.dirname(fileURLToPath(import.meta.url));
const commit = execFileSync('git', ['rev-parse', 'HEAD'], { cwd: repoRoot, encoding: 'utf8' }).trim();

/** The provenance of a part measured on a runner with the CPU `cpu`. */
function provenance(cpu, more = {}) {
  return {
    commit,
    measured_inputs: measuredInputs(),
    dirty: false,
    toolchain: 'rustc 1.0.0',
    rustc_verbose: 'rustc 1.0.0',
    runner: `hosted; ${cpu}`,
    runner_label: 'hosted',
    cpu,
    fixtures_commit: null,
    ...more,
  };
}

/** What the parts of a run leave: the heap report, one Criterion function, and two compile cost files. */
function parts() {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'collect-parts-'));
  const write = (name, value) => {
    fs.mkdirSync(path.dirname(path.join(work, name)), { recursive: true });
    fs.writeFileSync(path.join(work, name), JSON.stringify(value));
  };
  const row = { peak_per_byte: 1, kept_per_byte: 1, allocs_per_doc: 1 };
  write('memory.json', {
    api_version: '68.0',
    documents: 1,
    bytes: 10,
    overall: [{ operation: 'parse', ...row }],
    by_feature: [],
  });
  write('heap.provenance.json', provenance('cpu a', { fixtures_commit: 'f' }));
  write('corpus.provenance.json', provenance('cpu b'));
  write('criterion/68.0/parse/new/benchmark.json', { group_id: '68.0', function_id: 'parse', throughput: { Bytes: 10 } });
  write('criterion/68.0/parse/new/estimates.json', { mean: { point_estimate: 5 } });
  write('criterion/68.0/parse/new/sample.json', { iters: [1, 1, 1], times: [5, 5, 5] });
  const compiled = (cpu, sets) => ({
    environment: provenance(cpu),
    results: sets.flatMap((set) =>
      ['check', 'release'].map((mode) => ({
        id: `compile/${set}/${mode}`,
        bench: 'compile',
        tier: set,
        subject: mode,
        metric: 'wall_time',
        value: 1,
        unit: 's',
        commit,
        runner: `hosted; ${cpu}`,
      })),
    ),
  });
  write('rest.compile.json', compiled('cpu c', ['permissions', 'default']));
  write('full.compile.json', compiled('cpu a', ['full']));
  return work;
}

function collect(work, ...more) {
  const out = path.join(work, 'results.json');
  const run = spawnSync(
    process.execPath,
    [
      path.join(directory, 'collect.mjs'),
      ...['--memory-json', path.join(work, 'memory.json')],
      ...['--criterion-dir', path.join(work, 'criterion')],
      ...['--provenance-dir', work],
      ...['--compile-json', `${path.join(work, 'rest.compile.json')},${path.join(work, 'full.compile.json')}`],
      ...['--run-url', 'https://github.com/owner/name/actions/runs/1'],
      ...['--out', out],
      ...more,
    ],
    { encoding: 'utf8' },
  );
  return { run, out };
}

test('the parts of a run measured on several runners make one results file', () => {
  const work = parts();
  const { run, out } = collect(work, '--require', 'corpus_memory,corpus', '--compile-sets', 'default,full,permissions');
  assert.equal(run.status, 0, run.stderr);
  const data = readJson(out);
  assert.equal(data.environment.runner_label, 'hosted');
  assert.equal(data.environment.runner, 'hosted; cpu a, cpu b, cpu c');
  assert.equal(data.environment.fixtures_commit, 'f');
  // Each entry names the runner of the part that measured it.
  const runnerOf = (id) => data.results.find((result) => result.id === id).runner;
  assert.equal(runnerOf('corpus_memory/parse'), 'hosted; cpu a');
  assert.equal(runnerOf('corpus/parse'), 'hosted; cpu b');
  assert.equal(runnerOf('compile/default/check'), 'hosted; cpu c');
  assert.equal(data.results.find((result) => result.id === 'corpus/parse' && result.metric === 'time').samples, 3);
  // The compile cost is in the order of the sets, whichever file held a set.
  const sets = data.results.filter((result) => result.bench === 'compile').map((result) => `${result.tier} ${result.subject}`);
  assert.deepEqual(sets, ['default check', 'default release', 'full check', 'full release', 'permissions check', 'permissions release']);
  // The release accepts it, but for being measured in a checkout with changes.
  const found = problems(data, {
    version: data.version,
    hash: measuredInputs(),
    repository: 'https://github.com/owner/name',
  });
  assert.deepEqual(
    found.filter((problem) => !/provisional|no commit holds/.test(problem)),
    [],
  );
  fs.rmSync(work, { recursive: true });
});

test('a bench or a compile cost set that no part measured fails the collection', () => {
  const work = parts();
  const bench = collect(work, '--require', 'corpus_memory,corpus,json');
  assert.equal(bench.run.status, 1);
  assert.match(bench.run.stderr, /no numbers of: json/);
  const set = collect(work, '--compile-sets', 'default,all-types');
  assert.equal(set.run.status, 1);
  assert.match(set.run.stderr, /compile\/all-types\/check, compile\/all-types\/release/);
  fs.rmSync(work, { recursive: true });
});

test('parts measured at another commit are refused', () => {
  const work = parts();
  fs.writeFileSync(path.join(work, 'corpus.provenance.json'), JSON.stringify(provenance('cpu b', { commit: 'other' })));
  const { run } = collect(work);
  assert.equal(run.status, 1);
  assert.match(run.stderr, /do not share one commit/);
  fs.rmSync(work, { recursive: true });
});
