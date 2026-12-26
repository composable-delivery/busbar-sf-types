# Benchmarks

## Run the release benchmarks

```bash
benchmarks/run-release.sh
```

It runs the five benches and the compile cost matrix, writes `benchmarks/results/<version>.json`
and renders [the benchmark page](../docs/reference/benchmarks.md) from that file. It needs the
fixtures checked out (`git submodule update --init`) and a machine doing nothing else. The
environment variables it takes are listed at its top. Numbers measured this way are for looking
at: a release accepts only those of the workflow.

`results/<version>.json` of a tagged version is the record of the tagged commit, for the next
version to compare with. When tag `v<version>` exists and `HEAD` is another commit, the run writes
`results/<version>+<commit>.json` instead. The script sees local tags only: fetch them first
(`git fetch --tags`).

The results file is written after each compile cost feature set. A set that does not build, or
that the free disk is too small to start, leaves the other numbers and the page in place and fails
the run at the end.

## The numbers of a release

The **Benchmarks** workflow measures them on a hosted runner and commits them
([RELEASING.md](../RELEASING.md#2-measure-then-merge)):

1. Open the release pull request.
2. Start Benchmarks by hand on its branch (Actions, Benchmarks, Run workflow), `features` empty.
3. The workflow commits the results file and the page to the branch and starts CI on that commit.
4. Merge with a merge commit, rehearse the release, release.

Started on `main`, which is protected, it pushes `auto-bench/docs` and opens or updates its pull
request instead. A run that fails, for example because a compile cost set did, commits nothing:
its artifacts and summary hold what it measured. The weekly run publishes its numbers as a trend
(run summary and artifact) and commits nothing.

A results file names what it measured by a hash of the git tree entries of the paths that decide
the numbers ([`scripts/measured-inputs.sh`](scripts/measured-inputs.sh)), not by a commit, so the
commit of the results keeps it. The release refuses a file that is missing or provisional, that no
workflow run measured, or whose hash is not that of the released checkout
(`node benchmarks/scripts/check-results.mjs`).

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
| `results/<version>.json` | every number of one run, one entry per line: bench `id`, `feature_id` of the feature registry, input `tier`, `metric`, `value`, `unit`, `commit`, `toolchain`, `runner`; `environment` holds `measured_inputs` and `run_url` |
| `baseline/heap.json` | what the gate compares with |
| `scripts/heap.sh` | how the heap numbers are built and measured |
| `scripts/collect.mjs` | Criterion's and `corpus_memory`'s output to a results file |
| `scripts/compile-cost.mjs` | compile time, peak compiler memory and `.rlib` size per feature set |
| `scripts/measured-inputs.sh` | the hash of what a run measures |
| `scripts/check-results.mjs` | whether a version's results file may be released |
| `scripts/gate.mjs` | the gate |
| `scripts/*.test.mjs` | the tests of the scripts (`node --test benchmarks/scripts/*.test.mjs`) |

The input tier `P3` is every document of the newest API version's retrieve that parses.
The page is rendered by `site/scripts/render-benchmarks.mjs`; do not edit it by hand.
