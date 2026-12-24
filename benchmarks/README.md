# Benchmarks

## Run the release benchmarks

```bash
benchmarks/run-release.sh
```

It runs the five benches and the compile cost matrix, writes `benchmarks/results/<version>.json`
and renders [the benchmark page](../docs/reference/benchmarks.md) from that file. Run it on the
release commit, on a machine doing nothing else, with the fixtures checked out
(`git submodule update --init`). The environment variables it takes are listed at its top.

On a hosted runner, start the **Benchmarks** workflow from `main` (Actions, Run workflow): it runs
the same script and opens a pull request with the results file and the page. A run also starts
when a release is published by a person; a release that `release.yml` creates with the workflow's
own token starts no other workflow, so start the run by hand. The weekly run publishes its
numbers as a trend (run summary and artifact) and changes nothing in the repository.

## The pull-request gate

Only heap numbers gate a pull request: `corpus_memory` counts allocations, so one build gives the
same numbers every run. Wall time on a shared runner does not, and is never gated.

The gate fails when, over the whole corpus, **peak heap per input byte or allocations per
document of `document_tree`, `parse` or `write` rise by more than 3%** over
[`baseline/heap.json`](baseline/heap.json), or when the run cannot be compared with it (another
API version, document count or byte count). Single features that move are listed, not gated.

```bash
benchmarks/scripts/heap.sh memory.json
node benchmarks/scripts/gate.mjs --memory-json memory.json            # compare
node benchmarks/scripts/gate.mjs --memory-json memory.json --update   # new baseline
```

Write a new baseline in the pull request that means to change these numbers, or that changes the
corpus or the toolchain, and say why.

## Files

| Path | What it is |
|---|---|
| `run-release.sh` | the release run |
| `results/<version>.json` | every number of one run, one entry per line: bench `id`, `feature_id` of the feature registry, input `tier`, `metric`, `value`, `unit`, `commit`, `toolchain`, `runner` |
| `baseline/heap.json` | what the gate compares with |
| `scripts/heap.sh` | how the heap numbers are built and measured |
| `scripts/collect.mjs` | Criterion's and `corpus_memory`'s output to a results file |
| `scripts/compile-cost.mjs` | compile time, peak compiler memory and `.rlib` size per feature set |
| `scripts/gate.mjs`, `scripts/gate.test.mjs` | the gate and its tests (`node --test benchmarks/scripts/gate.test.mjs`) |

The input tier `P3` is every document of the newest API version's retrieve that parses.
The page is rendered by `site/scripts/render-benchmarks.mjs`; do not edit it by hand.
