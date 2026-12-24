// node --test benchmarks/scripts/gate.test.mjs
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { baselineOf, compare } from './gate.mjs';

const script = path.join(path.dirname(fileURLToPath(import.meta.url)), 'gate.mjs');
const from = { commit: 'c', toolchain: 't', runner: 'r' };

function memory(scale = {}) {
  const row = (operation) => ({
    operation,
    peak_per_byte: 2 * (scale[`${operation}.peak`] ?? 1),
    allocs_per_doc: 100 * (scale[`${operation}.allocs`] ?? 1),
  });
  return {
    api_version: '68.0',
    documents: 10,
    bytes: 1000,
    overall: ['document_tree', 'parse', 'write'].map(row),
    by_feature: [{ feature: 'apex', parse: row('parse'), write: row('write') }],
  };
}

const baseline = baselineOf(memory(), from);

test('passes on the baseline itself, within tolerance and on an improvement', () => {
  assert.equal(compare(baseline, memory()).ok, true);
  assert.equal(compare(baseline, memory({ 'parse.peak': 1.029 })).ok, true);
  assert.equal(compare(baseline, memory({ 'write.allocs': 0.5 })).ok, true);
});

test('fails when peak per byte or allocations per document rise over 3%', () => {
  for (const key of ['parse.peak', 'parse.allocs', 'write.peak', 'write.allocs']) {
    const verdict = compare(baseline, memory({ [key]: 1.031 }));
    assert.equal(verdict.ok, false, key);
    assert.equal(verdict.rows.filter((row) => row.failed).length, 1, key);
  }
});

test('fails when the run cannot be compared', () => {
  assert.equal(compare(baseline, { ...memory(), documents: 11 }).ok, false);
  assert.equal(compare(baseline, { ...memory(), overall: [] }).ok, false);
  const noNumber = memory();
  delete noNumber.overall[1].peak_per_byte;
  assert.equal(compare(baseline, noNumber).ok, false);
});

test('the command exits 0 on a pass and 1 on a failure', () => {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'gate-'));
  const file = (name, value) => {
    const written = path.join(directory, name);
    fs.writeFileSync(written, JSON.stringify(value));
    return written;
  };
  const committed = file('baseline.json', baseline);
  const env = { ...process.env, GITHUB_STEP_SUMMARY: '' };
  const status = (run) =>
    spawnSync(process.execPath, [script, '--baseline', committed, '--memory-json', run], { env }).status;
  assert.equal(status(file('same.json', memory())), 0);
  assert.equal(status(file('worse.json', memory({ 'parse.allocs': 1.5 }))), 1);
  fs.rmSync(directory, { recursive: true });
});
