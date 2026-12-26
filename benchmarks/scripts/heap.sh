#!/usr/bin/env bash
# The one definition of how the heap numbers are built and measured: the pull-request gate, the
# release run and a new baseline all use it, so they compare like with like.
#
#   benchmarks/scripts/heap.sh <report.json> [features]
#
# `corpus_memory` counts allocations and takes no samples, so it needs no fast code: little
# optimization, no link-time optimization and sixteen codegen units take far less memory and
# time, and count the same allocations.
set -euo pipefail

if [ $# -lt 1 ]; then
  echo "usage: $0 <report.json> [features]" >&2
  exit 2
fi
# Cargo runs a benchmark in the directory of its package, so the path must be absolute.
report="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
features="${2:-}"
cd "$(dirname "$0")/../.."

flags=(--features "all-types,dyn-component")
if [ -n "$features" ]; then
  flags=(--no-default-features --features "$features,dyn-component")
fi

CARGO_PROFILE_BENCH_OPT_LEVEL=1 CARGO_PROFILE_BENCH_LTO=false CARGO_PROFILE_BENCH_CODEGEN_UNITS=16 \
  BENCH_JSON_OUT="$report" \
  cargo bench -p busbar-sf-types --bench corpus_memory --locked "${flags[@]}"
