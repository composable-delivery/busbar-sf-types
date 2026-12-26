// What the benchmark scripts share: the shape of a results file and where its provenance comes
// from. No dependencies beyond Node.
//
// A results file is `{ schema, version, provisional, environment, results }`. In `environment`,
// `measured_inputs` is the hash of what was measured (measured-inputs.sh) and `run_url` the
// workflow run that measured it, or null. Each entry of
// `results` is one number: `{ id, bench, feature_id, tier, subject, metric, value, unit, commit,
// toolchain, runner }`, with `cargo_feature` where the number belongs to one Cargo feature.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');

export const SCHEMA = 1;

/** The `--name value` and `--name` flags of a command line. */
export function parseFlags(argv, booleans = []) {
  const flags = {};
  for (let i = 0; i < argv.length; i += 1) {
    if (!argv[i].startsWith('--')) throw new Error(`Unknown argument: ${argv[i]}`);
    const name = argv[i].slice(2);
    if (booleans.includes(name)) {
      flags[name] = true;
    } else {
      if (argv[i + 1] === undefined) throw new Error(`--${name} needs a value`);
      flags[name] = argv[i + 1];
      i += 1;
    }
  }
  return flags;
}

function run(command, args, cwd = repoRoot) {
  return execFileSync(command, args, { cwd, encoding: 'utf8' }).trim();
}

/** The workspace version, which names the results file. */
export function workspaceVersion() {
  const manifest = fs.readFileSync(path.join(repoRoot, 'Cargo.toml'), 'utf8');
  const found = manifest.match(/\[workspace\.package\][^[]*?\nversion = "([^"]+)"/);
  if (!found) throw new Error('Cargo.toml has no [workspace.package] version');
  return found[1];
}

const MEASURED_INPUTS = path.join(repoRoot, 'benchmarks', 'scripts', 'measured-inputs.sh');

/** The hash of what HEAD measures. */
export function measuredInputs() {
  return run('bash', [MEASURED_INPUTS]);
}

/** The machine, toolchain and commit a measurement is made on. */
export function provenance() {
  const cpu = os.cpus()[0]?.model?.trim() ?? 'unknown CPU';
  const label = process.env.BENCH_RUNNER || `local ${os.type()} ${os.arch()}`;
  const rustc = run('rustc', ['-vV']);
  let fixtures = null;
  try {
    fixtures = run('git', ['rev-parse', 'HEAD'], path.join(repoRoot, 'crates/sf-types/tests/fixtures'));
  } catch {
    // The submodule is not checked out: a script that needs no fixtures still runs.
  }
  return {
    commit: run('git', ['rev-parse', 'HEAD']),
    measured_inputs: measuredInputs(),
    // Changes to what is measured, or to what measures it, that no commit holds.
    dirty:
      run('git', ['status', '--porcelain', '--', 'crates', ...run('bash', [MEASURED_INPUTS, '--paths']).split('\n')]) !== '',
    toolchain: rustc.split('\n')[0],
    rustc_verbose: rustc,
    runner: `${label}; ${cpu}`,
    cpu,
    fixtures_commit: fixtures,
  };
}

/** A function that makes entries of `results` carrying the provenance `from`. */
export function entryMaker(from) {
  return ({ id, metric, value, unit, ...rest }) => ({
    id,
    bench: id.split('/')[0],
    ...rest,
    metric,
    value,
    unit,
    commit: from.commit,
    toolchain: from.toolchain,
    runner: from.runner,
  });
}

export function readJson(file) {
  return JSON.parse(fs.readFileSync(file, 'utf8'));
}

/** Writes a results file with one entry per line, so a change to one number is one line. */
export function writeResults(file, { results, ...head }) {
  const opening = JSON.stringify(head, null, 2).replace(/\n}$/, '');
  const body = results.map((entry) => `    ${JSON.stringify(entry)}`).join(',\n');
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, `${opening},\n  "results": [\n${body}\n  ]\n}\n`);
}
