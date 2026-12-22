// Generates docs/reference/benchmarks.md from structured heap memory output (or memory.log)
// and Criterion JSON files under target/criterion/. Zero external dependencies.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const scriptsDir = path.dirname(fileURLToPath(import.meta.url));
const siteDir = path.resolve(scriptsDir, '..');
const repoRoot = path.resolve(siteDir, '..');

function parseArgs(argv) {
  const args = {
    memoryJson: null,
    memoryLog: null,
    criterionDir: null,
    out: path.join(repoRoot, 'docs', 'reference', 'benchmarks.md'),
    commit: null,
    runUrl: null,
    runner: 'ubuntu-latest',
    date: new Date().toISOString().slice(0, 10),
  };
  for (let i = 0; i < argv.length; i += 1) {
    const flag = argv[i];
    const value = argv[i + 1];
    switch (flag) {
      case '--memory-json':
        args.memoryJson = value;
        i += 1;
        break;
      case '--memory-log':
        args.memoryLog = value;
        i += 1;
        break;
      case '--criterion-dir':
        args.criterionDir = value;
        i += 1;
        break;
      case '--out':
        args.out = value;
        i += 1;
        break;
      case '--commit':
        args.commit = value;
        i += 1;
        break;
      case '--run-url':
        args.runUrl = value;
        i += 1;
        break;
      case '--runner':
        args.runner = value;
        i += 1;
        break;
      case '--date':
        args.date = value;
        i += 1;
        break;
      default:
        throw new Error(`Unknown argument: ${flag}`);
    }
  }
  if (!args.memoryJson && !args.memoryLog) {
    throw new Error('Provide either --memory-json <path> or --memory-log <path>.');
  }
  if (!args.criterionDir) {
    throw new Error('Provide --criterion-dir <path>.');
  }
  return args;
}

/** Strips ANSI escape codes if reading a captured terminal log. */
function stripAnsi(text) {
  // eslint-disable-next-line no-control-regex
  return text.replace(/\x1b\[[0-9;]*m/g, '');
}

/** Parses plain-text memory.log output into the same shape as BENCH_JSON_OUT. */
function parseMemoryLog(raw) {
  const lines = stripAnsi(raw).split(/\r?\n/);
  const headerRe = /^(\d+\.\d+):\s+(\d+)\s+documents,\s+(\d+)\s+bytes$/;
  const overallRe =
    /^(document_tree|parse_lenient|parse_strict|write)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)\s+(\d+)\s+bytes for\s+(\d+)\s+bytes of\s+(.+)$/;
  const featureRe =
    /^(\S+)\s+(\d+)\s+(\d+)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)\s+(\d+)\s+bytes for\s+(\d+)\s+bytes of\s+(.+)$/;

  let apiVersion = null;
  let documents = 0;
  let bytes = 0;
  let section = 'overall';
  const overall = [];
  const byFeature = [];

  for (const line of lines) {
    const trimmed = line.trim();
    if (!trimmed) continue;
    const header = trimmed.match(headerRe);
    if (header) {
      apiVersion = header[1];
      documents = Number(header[2]);
      bytes = Number(header[3]);
      section = 'overall';
      continue;
    }
    if (trimmed.includes('by feature')) {
      section = 'feature';
      continue;
    }
    if (section === 'overall') {
      const m = trimmed.match(overallRe);
      if (m) {
        overall.push({
          operation: m[1],
          peak_per_byte: Number(m[2]),
          kept_per_byte: Number(m[3]),
          allocs_per_doc: Number(m[4]),
          largest_peak_bytes: Number(m[5]),
          largest_doc_bytes: Number(m[6]),
          largest_doc_path: m[7].trim(),
        });
      }
    } else if (section === 'feature') {
      const m = trimmed.match(featureRe);
      if (m) {
        const docs = Number(m[2]);
        const featBytes = Number(m[3]);
        byFeature.push({
          feature: m[1],
          documents: docs,
          bytes: featBytes,
          lenient: {
            operation: 'parse_lenient',
            peak_per_byte: Number(m[4]),
            kept_per_byte: Number(m[5]),
            allocs_per_doc: Number(m[6]),
            largest_peak_bytes: Number(m[9]),
            largest_doc_bytes: Number(m[10]),
            largest_doc_path: m[11].trim(),
          },
          strict: {
            operation: 'parse_strict',
            allocs_per_doc: Number(m[7]),
          },
          write: {
            operation: 'write',
            peak_per_byte: Number(m[8]),
          },
        });
      }
    }
  }

  if (!apiVersion || overall.length === 0) {
    throw new Error('Could not parse heap memory report from memory log.');
  }

  return {
    api_version: apiVersion,
    documents,
    bytes,
    overall,
    by_feature: byFeature,
  };
}

/** Recursively collects Criterion new/benchmark.json + new/estimates.json pairs. */
function collectCriterion(criterionDir) {
  const results = new Map();
  const walk = (dir) => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      const fullPath = path.join(dir, entry.name);
      if (entry.isDirectory()) {
        if (entry.name === 'new') {
          const benchPath = path.join(fullPath, 'benchmark.json');
          const estPath = path.join(fullPath, 'estimates.json');
          if (fs.existsSync(benchPath) && fs.existsSync(estPath)) {
            const bench = JSON.parse(fs.readFileSync(benchPath, 'utf8'));
            const est = JSON.parse(fs.readFileSync(estPath, 'utf8'));
            const ns = est.slope?.point_estimate ?? est.mean.point_estimate;
            const bytes = bench.throughput?.Bytes ?? null;
            const mibPerSec =
              bytes !== null && ns > 0 ? bytes / (ns / 1e9) / (1024 * 1024) : null;
            if (!results.has(bench.group_id)) {
              results.set(bench.group_id, new Map());
            }
            results.get(bench.group_id).set(bench.function_id, {
              ns,
              bytes,
              mibPerSec,
            });
          }
          continue;
        }
        if (entry.name === 'base' || entry.name === 'change' || entry.name === 'report') {
          continue;
        }
        walk(fullPath);
      }
    }
  };
  walk(criterionDir);
  return results;
}

function fmtInt(n) {
  return n.toLocaleString('en-US');
}

function fmtBytes(bytes) {
  if (bytes >= 1024 * 1024) {
    return `${(bytes / (1024 * 1024)).toFixed(2)} MiB`;
  }
  if (bytes >= 1024) {
    return `${(bytes / 1024).toFixed(1)} KiB`;
  }
  return `${bytes} B`;
}

function fmtDuration(ns) {
  if (ns >= 1e9) return `${(ns / 1e9).toFixed(3)} s`;
  if (ns >= 1e6) return `${(ns / 1e6).toFixed(2)} ms`;
  if (ns >= 1e3) return `${(ns / 1e3).toFixed(1)} µs`;
  return `${ns.toFixed(0)} ns`;
}

function fmtRate(mibPerSec) {
  if (mibPerSec === null || !Number.isFinite(mibPerSec)) return '—';
  return `${mibPerSec.toFixed(1)} MiB/s`;
}

function fmtRatio(value, base) {
  if (!value || !base || !Number.isFinite(value / base)) return '—';
  return `${(value / base).toFixed(2)}×`;
}

function escapeCell(text) {
  return String(text).replace(/\|/g, '\\|');
}

function shortPath(fullPath, apiVersion) {
  const prefix = `retrieved/${apiVersion}/`;
  return fullPath.startsWith(prefix) ? fullPath.slice(prefix.length) : fullPath;
}

function renderMarkdown(memory, criterion, meta) {
  const api = memory.api_version;
  const overallCrit = criterion.get(api) ?? new Map();
  const readerCrit = overallCrit.get('read_events') ?? null;

  const metaParts = [
    `API version \`${api}\``,
    `${fmtInt(memory.documents)} strictly-parsed documents (${fmtBytes(memory.bytes)} / ${fmtInt(memory.bytes)} bytes)`,
  ];
  if (meta.commit) {
    const shortSha = meta.commit.slice(0, 8);
    metaParts.push(
      `commit [\`${shortSha}\`](https://github.com/composable-delivery/busbar-sf-types/commit/${meta.commit})`,
    );
  }
  if (meta.runUrl) {
    metaParts.push(`[workflow run](${meta.runUrl})`);
  }
  metaParts.push(`${meta.date}`, `runner \`${meta.runner}\``);

  const lines = [
    '---',
    'title: Benchmarks',
    'description: Heap memory, allocation counts and parsing throughput of busbar-sf-types across the latest Salesforce API metadata corpus, overall and by Cargo feature.',
    '---',
    '',
    '# Benchmarks',
    '',
    'Heap memory, allocation counts, and throughput for reading, parsing, and writing the metadata fixtures of the latest default Salesforce API version. This page is generated automatically by the **Benchmarks** workflow (`site/scripts/render-benchmarks.mjs`).',
    '',
    '> [!NOTE]',
    `> Measured on ${metaParts.join(' · ')}.`,
    '>',
    '> Heap memory counts (`peak/B`, `kept/B`, `allocs/doc`) come from a counting global allocator and are **exact and deterministic** across runs. Throughput numbers come from a shared CI runner whose CPU speed varies between VMs — compare **vs. `read_events`** within the same run rather than raw MiB/s across runs.',
    '',
    '## Heap memory',
    '',
    '| Operation | Peak / input byte | Kept / input byte | Allocs / doc | Largest single-file peak |',
    '|---|---:|---:|---:|---|',
  ];

  for (const row of memory.overall) {
    const rel = shortPath(row.largest_doc_path, api);
    lines.push(
      `| \`${row.operation}\` | ${row.peak_per_byte.toFixed(2)} | ${row.kept_per_byte.toFixed(2)} | ${row.allocs_per_doc.toFixed(1)} | ${fmtBytes(row.largest_peak_bytes)} for ${fmtBytes(row.largest_doc_bytes)} of \`${escapeCell(rel)}\` |`,
    );
  }

  lines.push(
    '',
    '## Throughput',
    '',
    '| Operation | Time | Throughput | vs. `read_events` |',
    '|---|---:|---:|---:|',
  );

  for (const op of ['read_events', 'scan_and_parse_lenient', 'scan_and_parse_strict', 'write']) {
    const entry = overallCrit.get(op);
    if (!entry) continue;
    const ratio = op === 'read_events' ? '1.00×' : fmtRatio(entry.ns, readerCrit?.ns);
    lines.push(
      `| \`${op}\` | ${fmtDuration(entry.ns)} | ${fmtRate(entry.mibPerSec)} | ${ratio} |`,
    );
  }

  lines.push(
    '',
    '## By Cargo feature',
    '',
    'Features are ordered descending by total input XML bytes across the corpus.',
    '',
    '### Heap memory by feature',
    '',
    '| Feature | Docs | Input size | Lenient peak/B | Kept/B | Lenient allocs/doc | Strict allocs/doc | Write peak/B | Largest lenient peak |',
    '|---|---:|---:|---:|---:|---:|---:|---:|---|',
  );

  for (const feat of memory.by_feature) {
    const rel = shortPath(feat.lenient.largest_doc_path, api);
    lines.push(
      `| \`${feat.feature}\` | ${fmtInt(feat.documents)} | ${fmtBytes(feat.bytes)} | ${feat.lenient.peak_per_byte.toFixed(2)} | ${feat.lenient.kept_per_byte.toFixed(2)} | ${feat.lenient.allocs_per_doc.toFixed(1)} | ${feat.strict.allocs_per_doc.toFixed(1)} | ${feat.write.peak_per_byte.toFixed(2)} | ${fmtBytes(feat.lenient.largest_peak_bytes)} for ${fmtBytes(feat.lenient.largest_doc_bytes)} of \`${escapeCell(rel)}\` |`,
    );
  }

  lines.push(
    '',
    '### Throughput by feature',
    '',
    '| Feature | Docs | Input size | `read_events` | Lenient | Lenient / reader | Strict | Write |',
    '|---|---:|---:|---:|---:|---:|---:|---:|',
  );

  for (const feat of memory.by_feature) {
    const featCrit = criterion.get(`${api}/${feat.feature}`) ?? new Map();
    const r = featCrit.get('read_events');
    const l = featCrit.get('scan_and_parse_lenient');
    const s = featCrit.get('scan_and_parse_strict');
    const w = featCrit.get('write');
    lines.push(
      `| \`${feat.feature}\` | ${fmtInt(feat.documents)} | ${fmtBytes(feat.bytes)} | ${fmtRate(r?.mibPerSec ?? null)} | ${fmtRate(l?.mibPerSec ?? null)} | ${fmtRatio(l?.ns, r?.ns)} | ${fmtRate(s?.mibPerSec ?? null)} | ${fmtRate(w?.mibPerSec ?? null)} |`,
    );
  }

  lines.push(
    '',
    '## Reproducing locally',
    '',
    'See [Cargo features](./features.md) for the full list of category features.',
    '',
    '```bash',
    '# Full latest API corpus',
    'cargo bench -p busbar-sf-types --bench corpus_memory --features full,dyn-component',
    'cargo bench -p busbar-sf-types --bench corpus --features full,dyn-component',
    'cargo bench -p busbar-sf-types --bench by_feature --features full,dyn-component',
    '',
    '# Single feature (fast compile)',
    'cargo bench -p busbar-sf-types --bench corpus_memory --no-default-features --features permissions,dyn-component',
    'cargo bench -p busbar-sf-types --bench by_feature --no-default-features --features permissions,dyn-component',
    '```',
    '',
  );

  return lines.join('\n');
}

const args = parseArgs(process.argv.slice(2));
const memory = args.memoryJson
  ? JSON.parse(fs.readFileSync(args.memoryJson, 'utf8'))
  : parseMemoryLog(fs.readFileSync(args.memoryLog, 'utf8'));
const criterion = collectCriterion(args.criterionDir);
const markdown = renderMarkdown(memory, criterion, {
  commit: args.commit,
  runUrl: args.runUrl,
  runner: args.runner,
  date: args.date,
});

fs.mkdirSync(path.dirname(args.out), { recursive: true });
fs.writeFileSync(args.out, markdown);
console.log(
  `[render-benchmarks] Wrote ${args.out} (${memory.by_feature.length} features, API ${memory.api_version}).`,
);
