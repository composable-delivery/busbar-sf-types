// Records what a feature set costs to compile: the wall time and peak memory of a clean
// `cargo check` and `cargo build --release` of the library, dependencies included, and the size
// of the release `.rlib`. Adds the entries to a results file, which is written after each feature
// set, so a run that stops keeps what it measured. A set that does not build, or that the free
// disk is too small to start (BENCH_MIN_FREE_GB), is listed at the end and makes the exit code 1.
//
//   node benchmarks/scripts/compile-cost.mjs                       # the whole matrix
//   node benchmarks/scripts/compile-cost.mjs --sets default,full --out results.json
//   node benchmarks/scripts/compile-cost.mjs --except full,all-types   # every other set
//   node benchmarks/scripts/compile-cost.mjs --list                # the names of the sets
//
// Every build has its own empty target directory below target/compile-cost, removed afterwards.
// The release build uses Cargo's default release profile, which is what a dependent project has,
// not this workspace's (LTO, one codegen unit).
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {
  SCHEMA,
  entryMaker,
  parseFlags,
  provenance,
  readJson,
  repoRoot,
  workspaceVersion,
  writeResults,
} from './results.mjs';

/** Each set: the features it adds to the default, and the feature of the registry it prices. */
const SETS = {
  default: [null, 'type-generation-and-coverage'],
  'all-types': ['all-types', 'type-generation-and-coverage'],
  full: ['full', 'type-generation-and-coverage'],
  permissions: ['permissions', 'type-generation-and-coverage'],
  'api-versions': ['api-versions', 'api-versions'],
  builders: ['builders', 'builders'],
  canonical: ['canonical', 'canonical-digests'],
  'declaration-sources': ['declaration-sources', 'declaration-sources'],
  'documentation-links': ['documentation-links', 'documentation-links'],
  'dyn-component': ['dyn-component', 'document-checks-and-dyn-component'],
  origin: ['origin', 'sobjects-record-id-values'],
  registry: ['registry', 'registry'],
  schemars: ['schemars', 'json-and-schemars'],
  'scratch-org-requirements': ['scratch-org-requirements', 'scratch-org-requirements'],
  'text-pattern': ['text-pattern', 'sobjects-record-id-values'],
};

const flags = parseFlags(process.argv.slice(2), ['list']);
if (flags.list) {
  console.log(Object.keys(SETS).join(','));
  process.exit(0);
}
if (flags.sets && flags.except) throw new Error('Give --sets or --except, not both.');
const except = flags.except ? flags.except.split(',') : [];
const names = flags.sets ? flags.sets.split(',') : Object.keys(SETS).filter((name) => !except.includes(name));
const unknown = [...names, ...except].filter((name) => !SETS[name]);
if (unknown.length > 0) throw new Error(`Unknown feature sets: ${unknown.join(', ')}`);
const version = flags.version ?? workspaceVersion();
const out = flags.out ?? path.join(repoRoot, 'benchmarks', 'results', `${version}.json`);
const minFree = Number(process.env.BENCH_MIN_FREE_GB ?? 10);

const target = path.join(repoRoot, 'target', 'compile-cost');
const env = {
  ...process.env,
  CARGO_TARGET_DIR: target,
  CARGO_INCREMENTAL: '0',
  CARGO_PROFILE_RELEASE_LTO: 'false',
  CARGO_PROFILE_RELEASE_CODEGEN_UNITS: '16',
  CARGO_PROFILE_RELEASE_OPT_LEVEL: '3',
};
const jobs = Number(process.env.CARGO_BUILD_JOBS ?? os.availableParallelism());
const profile = `clean, jobs=${jobs}, release: opt-level=3, lto=false, codegen-units=16`;

// Downloads are not part of the cost.
if (spawnSync('cargo', ['fetch', '--locked'], { cwd: repoRoot, stdio: 'inherit' }).status !== 0) {
  throw new Error('cargo fetch failed');
}

/** The peak resident memory of the largest process, as `/usr/bin/time` reports it. */
function timed(args) {
  const report = path.join(os.tmpdir(), `compile-cost-time-${process.pid}`);
  const gnu = process.platform === 'linux';
  const hasTime = fs.existsSync('/usr/bin/time');
  const command = hasTime ? ['/usr/bin/time', gnu ? '-v' : '-l', '-o', report, 'cargo', ...args] : ['cargo', ...args];
  const start = process.hrtime.bigint();
  const done = spawnSync(command[0], command.slice(1), { cwd: repoRoot, env, stdio: 'inherit' });
  const seconds = Number(process.hrtime.bigint() - start) / 1e9;
  let rss = null;
  if (hasTime && fs.existsSync(report)) {
    const text = fs.readFileSync(report, 'utf8');
    const found = gnu
      ? text.match(/Maximum resident set size \(kbytes\): (\d+)/)
      : text.match(/(\d+)\s+maximum resident set size/);
    // GNU time counts KiB, BSD time bytes.
    if (found) rss = Number(found[1]) * (gnu ? 1024 : 1);
    fs.rmSync(report);
  }
  return { ok: done.status === 0, seconds, rss };
}

// The library as Cargo places it for the profile: where `deps/` is differs between Cargo versions.
function rlibBytes() {
  return fs.statSync(path.join(target, 'release', 'libbusbar_sf_types.rlib')).size;
}

const from = provenance();
const entry = entryMaker(from);
const file = fs.existsSync(out)
  ? readJson(out)
  : {
      schema: SCHEMA,
      version,
      provisional: true,
      environment: {
        date: new Date().toISOString().slice(0, 10),
        commit: from.commit,
        dirty: from.dirty,
        measured_inputs: from.measured_inputs,
        toolchain: from.toolchain,
        rustc_verbose: from.rustc_verbose,
        runner: from.runner,
        runner_label: from.runner_label,
        cpu: from.cpu,
      },
      results: [],
    };

/** Puts `added` into the results file. A set measured again replaces its earlier entries. */
function save(added) {
  const replaced = new Set(added.map((result) => result.id));
  file.results = [...file.results.filter((result) => !replaced.has(result.id)), ...added];
  writeResults(out, file);
}

let count = 0;
const failed = [];
let lowDisk = null;
for (const name of names) {
  const [feature, feature_id] = SETS[name];
  const added = [];
  for (const mode of ['check', 'release']) {
    fs.rmSync(target, { recursive: true, force: true });
    const disk = fs.statfsSync(repoRoot);
    const free = (disk.bavail * disk.bsize) / 2 ** 30;
    if (free < minFree) {
      lowDisk = `${free.toFixed(1)} GiB free, under BENCH_MIN_FREE_GB=${minFree}`;
      failed.push(`${name} ${mode}`);
      break;
    }
    const cargo = mode === 'check' ? ['check'] : ['build', '--release'];
    const args = [...cargo, '-p', 'busbar-sf-types', '--lib', '--locked', ...(feature ? ['--features', feature] : [])];
    console.log(`[compile-cost] ${name}: cargo ${args.join(' ')}`);
    const { ok, seconds, rss } = timed(args);
    if (!ok) {
      failed.push(`${name} ${mode}`);
      continue;
    }
    const common = { id: `compile/${name}/${mode}`, feature_id, tier: name, subject: mode, profile };
    added.push(entry({ ...common, metric: 'wall_time', value: seconds, unit: 's' }));
    if (rss !== null) added.push(entry({ ...common, metric: 'peak_rss', value: rss, unit: 'bytes' }));
    if (mode === 'release') added.push(entry({ ...common, metric: 'rlib_size', value: rlibBytes(), unit: 'bytes' }));
  }
  save(added);
  count += added.length;
  if (lowDisk) break;
}
fs.rmSync(target, { recursive: true, force: true });

console.log(`[compile-cost] Added ${count} entries to ${path.relative(process.cwd(), out)}.`);
if (lowDisk) {
  const left = names.slice(names.indexOf(failed.at(-1).split(' ')[0]) + 1);
  console.error(`[compile-cost] Stopped: ${lowDisk}.${left.length > 0 ? ` Not measured: ${left.join(', ')}.` : ''}`);
}
if (failed.length > 0) {
  console.error(`[compile-cost] Without numbers: ${failed.join(', ')}`);
  process.exitCode = 1;
}
