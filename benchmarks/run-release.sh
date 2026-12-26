#!/usr/bin/env bash
# Runs the release benchmarks and writes benchmarks/results/<version>.json and
# docs/reference/benchmarks.md. From anywhere in the checkout:
#
#   benchmarks/run-release.sh
#
# Run it on a machine doing nothing else. It needs the fixtures submodule, Node 22 and the
# toolchain of rust-toolchain.toml. The numbers of a release are those of the Benchmarks
# workflow (README.md): the release refuses a file that a workflow run did not measure.
# The results file records the hash of what was measured (scripts/measured-inputs.sh).
#
# Environment, all optional:
#   BENCH_RUNNER          name of the machine in the results ("local <os> <arch>")
#   BENCH_PROVISIONAL=1   label the results and the page as not the release's
#   BENCH_SKIP_COMPILE=1  leave out the compile cost matrix
#   BENCH_CRITERION_ARGS  Criterion flags in place of every bench's own, for a quick trial
#   BENCH_FEATURES        measure only these category features (heap and per-feature
#                         throughput); writes no results file and no page
#   BENCH_RUN_URL         link to the run that measured
#   BENCH_FREE_BUILD_OUTPUT=1
#                         remove this crate's and the benches' build output before the compile
#                         cost matrix, for a machine short of disk
#
# The results of a version that is tagged belong to the tagged commit: from any other commit the
# run writes results/<version>+<commit>.json, and labels the page with that name.
#
# A feature set of the compile cost that fails makes the exit code non-zero after the page is
# rendered. Under GitHub Actions the step output `page=true` says that it was, and `results`
# names the results file.
set -euo pipefail
cd "$(dirname "$0")/.."

work="$PWD/${CARGO_TARGET_DIR:-target}/bench-run"
case "${CARGO_TARGET_DIR:-}" in /*) work="$CARGO_TARGET_DIR/bench-run" ;; esac
criterion="$(dirname "$work")/criterion"
mkdir -p "$work"
# Criterion keeps every group it has ever measured: an old one would enter the results.
rm -rf "$criterion"

# bench <name> <features> <default Criterion flags...>
bench() {
  local name="$1" features="$2"
  shift 2
  local args=("$@")
  if [ -n "${BENCH_CRITERION_ARGS:-}" ]; then
    read -r -a args <<<"$BENCH_CRITERION_ARGS"
  fi
  # shellcheck disable=SC2086 # $features is one or two cargo flags
  cargo bench -p busbar-sf-types --bench "$name" --locked $features -- "${args[@]}" |
    tee "$work/$name.log"
}

subset="${BENCH_FEATURES:-}"
benchmarks/scripts/heap.sh "$work/memory.json" "$subset" | tee "$work/memory.log"

if [ -n "$subset" ]; then
  bench by_feature "--no-default-features --features $subset,dyn-component" \
    --warm-up-time 1 --measurement-time 3
  exit 0
fi

# One optimized build of the library serves the four throughput benches. Every bench takes ten
# samples, Criterion's fewest; the times below are per function. One pass over the whole corpus
# takes about a second, so its ten samples take longer than the time asked for.
features="--features all-types,dyn-component,canonical"
bench corpus "$features" --warm-up-time 1 --measurement-time 5
bench by_feature "$features" --warm-up-time 1 --measurement-time 3
bench json "$features" --warm-up-time 1 --measurement-time 5
bench canonical "$features" --warm-up-time 1 --measurement-time 5

version="$(node -e "import('./benchmarks/scripts/results.mjs').then((r) => console.log(r.workspaceVersion()))")"
extra=()
tagged="$(git rev-parse --quiet --verify "refs/tags/v$version^{commit}" || true)"
if [ -n "$tagged" ] && [ "$tagged" != "$(git rev-parse HEAD)" ]; then
  version="$version+$(git rev-parse --short=8 HEAD)"
  extra+=(--version "$version")
fi
results="benchmarks/results/$version.json"
if [ -n "${BENCH_PROVISIONAL:-}" ]; then extra+=(--provisional); fi
if [ -n "${BENCH_RUN_URL:-}" ]; then extra+=(--run-url "$BENCH_RUN_URL"); fi
node benchmarks/scripts/collect.mjs \
  --memory-json "$work/memory.json" \
  --criterion-dir "$criterion" \
  --json-log "$work/json.log" \
  --canonical-log "$work/canonical.log" \
  --out "$results" ${extra[@]+"${extra[@]}"}

# A feature set that does not build must not lose the measurements already made: the page is
# rendered, and the run fails at the end.
status=0
if [ -z "${BENCH_SKIP_COMPILE:-}" ]; then
  if [ -n "${BENCH_FREE_BUILD_OUTPUT:-}" ]; then
    # The dependencies stay, for the next run's cache.
    for crate in libbusbar_sf_types busbar_sf_types corpus corpus_memory by_feature json canonical; do
      rm -rf "$(dirname "$work")/release/deps/$crate"-*
    done
  fi
  node benchmarks/scripts/compile-cost.mjs --out "$results" || status=$?
fi

node site/scripts/render-benchmarks.mjs --results "$results" --out docs/reference/benchmarks.md
if [ -n "${GITHUB_OUTPUT:-}" ]; then
  printf 'page=true\nresults=%s\n' "$results" >>"$GITHUB_OUTPUT"
fi
exit "$status"
