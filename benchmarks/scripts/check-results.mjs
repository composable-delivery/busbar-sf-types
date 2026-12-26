// Refuses a release whose benchmark numbers are missing or are not of its code. The results file
// of the version must exist, not be provisional, have been measured by a workflow run of this
// repository, and record the measured-inputs hash of the checkout.
//
//   node benchmarks/scripts/check-results.mjs                    # the workspace version
//   node benchmarks/scripts/check-results.mjs --version 0.0.2
//   node benchmarks/scripts/check-results.mjs --results <path>   # another file
//
// Exits 1 and lists every reason when the file is refused.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { measuredInputs, parseFlags, readJson, repoRoot, workspaceVersion } from './results.mjs';

/** Why `data` is not the record of `version` at the inputs `hash`; empty when it is. */
export function problems(data, { version, hash, repository }) {
  const found = [];
  const env = data.environment ?? {};
  if (data.version !== version) found.push(`it is of version ${data.version}, not ${version}`);
  if (data.provisional !== false) found.push('it is provisional');
  if (env.dirty !== false) found.push('it was measured with changes that no commit holds');
  const run = typeof env.run_url === 'string' ? env.run_url : '';
  if (!run.startsWith(`${repository}/actions/runs/`) || !/\/actions\/runs\/\d+$/.test(run)) {
    found.push(`no workflow run of ${repository} measured it (run_url is ${JSON.stringify(env.run_url ?? null)})`);
  }
  if (env.measured_inputs !== hash) {
    found.push(
      env.measured_inputs
        ? `it measured other code: its inputs hash is ${env.measured_inputs}, the checkout's is ${hash}`
        : `it records no inputs hash, so it cannot be matched with the checkout (${hash})`,
    );
  }
  // The parts of a run are measured on several runners of one label (`runner_label`), each
  // with its own CPU. A file without the label is of one machine.
  const sameRun = (entry) =>
    entry.commit === env.commit &&
    (env.runner_label
      ? typeof entry.runner === 'string' && entry.runner.startsWith(`${env.runner_label}; `)
      : entry.runner === env.runner);
  const results = data.results ?? [];
  if (results.length === 0) {
    found.push('it has no numbers');
  } else if (!results.every(sameRun)) {
    found.push('some of its numbers are of another commit or machine than the run it names');
  }
  return found;
}

function main() {
  const flags = parseFlags(process.argv.slice(2));
  const version = flags.version ?? workspaceVersion();
  const file = flags.results ?? path.join(repoRoot, 'benchmarks', 'results', `${version}.json`);
  const name = path.relative(repoRoot, path.resolve(file));
  const manifest = fs.readFileSync(path.join(repoRoot, 'Cargo.toml'), 'utf8');
  const repository = manifest.match(/^repository = "([^"]+)"/m)[1].replace(/\/$/, '');
  const found = fs.existsSync(file)
    ? problems(readJson(file), { version, hash: measuredInputs(), repository })
    : ['it does not exist'];
  if (found.length === 0) {
    console.log(`[check-results] ${name} is current.`);
    return;
  }
  // `::error::` makes GitHub show the line with the run.
  const prefix = process.env.GITHUB_ACTIONS ? '::error::' : '';
  console.error(`${prefix}${name} is refused: ${found.join('; ')}.`);
  console.error('Start the Benchmarks workflow by hand on the branch to be released (benchmarks/README.md).');
  process.exitCode = 1;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
