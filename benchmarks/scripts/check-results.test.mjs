// node --test benchmarks/scripts/check-results.test.mjs
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { problems } from './check-results.mjs';
import { measuredInputs, readJson } from './results.mjs';

const directory = path.dirname(fileURLToPath(import.meta.url));
const repository = 'https://github.com/owner/name';
const expected = { version: '1.2.3', hash: 'abc', repository };

function record({ environment = {}, ...head } = {}) {
  return {
    version: '1.2.3',
    provisional: false,
    environment: {
      commit: 'c',
      runner: 'r',
      dirty: false,
      measured_inputs: 'abc',
      run_url: `${repository}/actions/runs/42`,
      ...environment,
    },
    results: [{ commit: 'c', runner: 'r' }],
    ...head,
  };
}

test('a run of the workflow on the same inputs is accepted', () => {
  assert.deepEqual(problems(record(), expected), []);
});

test('the parts of a run may come from several runners of one label', () => {
  const environment = { runner: 'hosted; cpu a, cpu b', runner_label: 'hosted' };
  const parts = [
    { commit: 'c', runner: 'hosted; cpu a' },
    { commit: 'c', runner: 'hosted; cpu b' },
  ];
  assert.deepEqual(problems(record({ environment, results: parts }), expected), []);
  const mixed = [...parts, { commit: 'c', runner: 'laptop; cpu a' }];
  assert.match(problems(record({ environment, results: mixed }), expected)[0], /another commit or machine/);
  const later = [...parts, { commit: 'd', runner: 'hosted; cpu a' }];
  assert.match(problems(record({ environment, results: later }), expected)[0], /another commit or machine/);
});

test('each thing that makes numbers unfit for a release is refused', () => {
  const cases = [
    [record({ version: '1.2.2' }), /version 1\.2\.2/],
    [record({ provisional: true }), /provisional/],
    [record({ environment: { dirty: true } }), /no commit holds/],
    [record({ environment: { run_url: null } }), /run_url is null/],
    [record({ environment: { run_url: 'https://github.com/other/name/actions/runs/42' } }), /run_url/],
    [record({ environment: { measured_inputs: 'def' } }), /other code/],
    [record({ environment: { measured_inputs: undefined } }), /no inputs hash/],
    [record({ results: [] }), /no numbers/],
    [record({ results: [{ commit: 'c', runner: 'laptop' }] }), /another commit or machine/],
  ];
  for (const [data, reason] of cases) {
    const found = problems(data, expected);
    assert.equal(found.length, 1, found.join('; '));
    assert.match(found[0], reason);
  }
});

test('the command fails for a results file that does not exist', () => {
  const run = spawnSync(process.execPath, [path.join(directory, 'check-results.mjs'), '--version', '0.0.0-none'], {
    encoding: 'utf8',
  });
  assert.equal(run.status, 1);
  assert.match(run.stderr, /does not exist/);
});

test('collect.mjs records the inputs hash of the checkout', () => {
  const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'collect-'));
  const memory = path.join(scratch, 'memory.json');
  fs.writeFileSync(memory, JSON.stringify({ api_version: '68.0', documents: 0, bytes: 0, overall: [], by_feature: [] }));
  const out = path.join(scratch, 'results.json');
  execFileSync(process.execPath, [path.join(directory, 'collect.mjs'), '--memory-json', memory, '--out', out]);
  assert.equal(readJson(out).environment.measured_inputs, measuredInputs());
  fs.rmSync(scratch, { recursive: true });
});

test('the inputs hash follows the measured code and not the results or the documentation', () => {
  const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'inputs-'));
  const script = path.join(scratch, 'benchmarks', 'scripts', 'measured-inputs.sh');
  const git = (...args) =>
    execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@example.com', '-c', 'commit.gpgsign=false', ...args], {
      cwd: scratch,
      encoding: 'utf8',
    });
  const commit = (file, text) => {
    fs.mkdirSync(path.dirname(path.join(scratch, file)), { recursive: true });
    fs.writeFileSync(path.join(scratch, file), text);
    git('add', '-A');
    git('commit', '-q', '-m', file);
    return execFileSync('bash', [script], { encoding: 'utf8' }).trim();
  };
  git('init', '-q');
  fs.mkdirSync(path.dirname(script), { recursive: true });
  fs.copyFileSync(path.join(directory, 'measured-inputs.sh'), script);
  const first = commit('crates/sf-types/src/lib.rs', 'one');
  assert.match(first, /^[0-9a-f]{40}$/);
  assert.equal(commit('benchmarks/results/1.2.3.json', '{}'), first);
  assert.equal(commit('docs/reference/benchmarks.md', 'page'), first);
  assert.equal(commit('benchmarks/baseline/heap.json', '{}'), first);
  const changed = commit('crates/sf-types/src/lib.rs', 'two');
  assert.notEqual(changed, first);
  const locked = commit('Cargo.lock', 'locked');
  assert.notEqual(locked, changed);
  assert.notEqual(commit('.github/workflows/bench.yml', 'env'), locked);
  fs.rmSync(scratch, { recursive: true });
});
