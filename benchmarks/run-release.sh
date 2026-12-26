#!/usr/bin/env bash
# Runs the release benchmarks and writes benchmarks/results/<version>.json and
# docs/reference/benchmarks.md. From anywhere in the checkout:
#
#   benchmarks/run-release.sh                  # every part, one after another, then the results
#   benchmarks/run-release.sh measure <part>   # one part
#   benchmarks/run-release.sh collect          # the results and the page, from the parts measured
#
# The parts are `heap`, the four throughput benches `corpus`, `by_feature`, `json` and
# `canonical`, and the compile cost: `compile` for every feature set, `compile:<sets>` for the
# named ones, `compile-except:<sets>` for every other one. A part leaves what it measured in
# target/bench-run and target/criterion, with the machine it ran on, so the parts can be
# measured on several machines and collected on another: the Benchmarks workflow gives each
# part its own runner.
#
# Run it on a machine doing nothing else. It needs the fixtures submodule, Node 22 and the
# toolchain of rust-toolchain.toml. The numbers of a release are those of the Benchmarks
# workflow (README.md): the release refuses a file that a workflow run did not measure.
# The results file records the hash of what was measured (scripts/measured-inputs.sh).
#
# Environment, all optional:
#   BENCH_RUNNER          name of the machine in the results ("local <os> <arch>")
#   BENCH_PROVISIONAL=1   label the results and the page as not the release's
#   BENCH_SKIP_COMPILE=1  leave out the compile cost
#   BENCH_CRITERION_ARGS  Criterion flags in place of every bench's own, for a quick trial
#   BENCH_FEATURES        measure only these category features (heap and per-feature
#                         throughput); writes no results file and no page
#   BENCH_RUN_URL         link to the run that measured
#
# The results of a version that is tagged belong to the tagged commit: from any other commit the
# run writes results/<version>+<commit>.json, and labels the page with that name.
#
# Run whole, a feature set of the compile cost that fails makes the exit code non-zero after the
# page is rendered. Under GitHub Actions the step output `page=true` says that it was, and
# `results` names the results file.
set -euo pipefail
cd "$(dirname "$0")/.."

work="$PWD/${CARGO_TARGET_DIR:-target}/bench-run"
case "${CARGO_TARGET_DIR:-}" in /*) work="$CARGO_TARGET_DIR/bench-run" ;; esac
criterion="$(dirname "$work")/criterion"

# Every throughput bench is built with the same features, so one build of the library serves
# the four when they run on one machine. Each links with the release profile's link-time
# optimization, which optimizes the whole crate again.
throughput_features="--features all-types,dyn-component,canonical"
# The time Criterion measures one function for. The number of samples is the bench's own: more
# for a short function than for one pass over the whole corpus (benches/sampling).
window=(--warm-up-time 1 --measurement-time 5)

# bench <name> <features>
bench() {
  local name="$1" features="$2"
  local args=("${window[@]}")
  if [ -n "${BENCH_CRITERION_ARGS:-}" ]; then
    read -r -a args <<<"$BENCH_CRITERION_ARGS"
  fi
  # shellcheck disable=SC2086 # $features is one or two cargo flags
  cargo bench -p busbar-sf-types --bench "$name" --locked $features -- "${args[@]}" |
    tee "$work/$name.log"
}

# Records the machine, toolchain and commit of the part that has just been measured.
stamp() {
  node benchmarks/scripts/results.mjs --provenance "$work/$1.provenance.json"
}

measure() {
  local part="$1"
  mkdir -p "$work"
  case "$part" in
    heap)
      benchmarks/scripts/heap.sh "$work/memory.json" | tee "$work/memory.log"
      stamp heap
      ;;
    corpus | by_feature | json | canonical)
      bench "$part" "$throughput_features"
      stamp "$part"
      ;;
    compile | compile:* | compile-except:*)
      local sets=()
      case "$part" in
        compile:*) sets=(--sets "${part#*:}") ;;
        compile-except:*) sets=(--except "${part#*:}") ;;
      esac
      # The file is named after the part, without what the name of a file cannot hold.
      node benchmarks/scripts/compile-cost.mjs ${sets[@]+"${sets[@]}"} \
        --out "$work/$(printf '%s' "$part" | tr ':,' '--').compile.json"
      ;;
    *)
      echo "unknown part: $part" >&2
      return 2
      ;;
  esac
}

# collect [partial]: writes the results file and the page from what the parts left. Unless
# `partial` is given or BENCH_SKIP_COMPILE is set, every set of the compile cost must be there.
collect() {
  local version results tagged extra=() files
  version="$(node -e "import('./benchmarks/scripts/results.mjs').then((r) => console.log(r.workspaceVersion()))")"
  tagged="$(git rev-parse --quiet --verify "refs/tags/v$version^{commit}" || true)"
  if [ -n "$tagged" ] && [ "$tagged" != "$(git rev-parse HEAD)" ]; then
    version="$version+$(git rev-parse --short=8 HEAD)"
    extra+=(--version "$version")
  fi
  results="benchmarks/results/$version.json"
  if [ -n "${BENCH_PROVISIONAL:-}" ]; then extra+=(--provisional); fi
  if [ -n "${BENCH_RUN_URL:-}" ]; then extra+=(--run-url "$BENCH_RUN_URL"); fi
  shopt -s nullglob
  files=("$work"/*.compile.json)
  shopt -u nullglob
  if [ "${#files[@]}" -gt 0 ]; then
    extra+=(--compile-json "$(
      IFS=,
      printf '%s' "${files[*]}"
    )")
  fi
  if [ "${1:-}" != partial ] && [ -z "${BENCH_SKIP_COMPILE:-}" ]; then
    extra+=(--compile-sets "$(node benchmarks/scripts/compile-cost.mjs --list)")
  fi
  node benchmarks/scripts/collect.mjs \
    --memory-json "$work/memory.json" \
    --criterion-dir "$criterion" \
    --json-log "$work/json.log" \
    --canonical-log "$work/canonical.log" \
    --provenance-dir "$work" \
    --require corpus_memory,corpus,by_feature,json,canonical \
    --out "$results" ${extra[@]+"${extra[@]}"}
  node site/scripts/render-benchmarks.mjs --results "$results" --out docs/reference/benchmarks.md
  if [ -n "${GITHUB_OUTPUT:-}" ]; then
    printf 'page=true\nresults=%s\n' "$results" >>"$GITHUB_OUTPUT"
  fi
}

case "${1:-}" in
  measure)
    if [ $# -ne 2 ]; then
      echo "usage: $0 measure <part>" >&2
      exit 2
    fi
    measure "$2"
    exit 0
    ;;
  collect)
    collect
    exit 0
    ;;
  "") ;;
  *)
    echo "usage: $0 [measure <part> | collect]" >&2
    exit 2
    ;;
esac

# Everything, on this machine. Criterion keeps every group it has ever measured, and an earlier
# run its parts: an old one would enter the results.
rm -rf "$criterion" "$work"
mkdir -p "$work"

subset="${BENCH_FEATURES:-}"
if [ -n "$subset" ]; then
  benchmarks/scripts/heap.sh "$work/memory.json" "$subset" | tee "$work/memory.log"
  bench by_feature "--no-default-features --features $subset,dyn-component"
  exit 0
fi

for part in heap corpus by_feature json canonical; do
  measure "$part"
done

# A feature set that does not build must not lose the measurements already made: the page is
# rendered, and the run fails at the end.
status=0
if [ -z "${BENCH_SKIP_COMPILE:-}" ]; then
  measure compile || status=$?
fi
if [ "$status" -eq 0 ]; then collect; else collect partial; fi
exit "$status"
