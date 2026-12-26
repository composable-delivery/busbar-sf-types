#!/usr/bin/env bash
# Prints one hash that names what a benchmark run measures: the git tree entries, in a commit,
# of the paths that decide the numbers. A results file records it, and the release accepts a
# file only for a checkout with the same hash (check-results.mjs). A commit that changes only
# the results, the baseline or the documentation keeps it.
#
#   benchmarks/scripts/measured-inputs.sh [commit]    # the hash of the commit, HEAD by default
#   benchmarks/scripts/measured-inputs.sh --paths     # the paths, one per line
set -euo pipefail
cd "$(dirname "$0")/../.."

# A path that does not exist adds nothing, and changes the hash when it appears.
paths=(
  # The crate that is measured, its benches, and what the benches include from its tests.
  crates/sf-types/src
  crates/sf-types/benches
  crates/sf-types/build.rs
  crates/sf-types/Cargo.toml
  crates/sf-types/tests/corpus_files
  crates/sf-types/tests/fixture_files
  # The submodule: the commit of the documents that are measured.
  crates/sf-types/tests/fixtures
  # How it is built.
  Cargo.toml
  Cargo.lock
  rust-toolchain.toml
  .cargo
  # What measures it and collects the numbers.
  benchmarks/run-release.sh
  benchmarks/scripts/heap.sh
  benchmarks/scripts/collect.mjs
  benchmarks/scripts/compile-cost.mjs
  benchmarks/scripts/results.mjs
  benchmarks/scripts/measured-inputs.sh
  # The runner and the environment of the run.
  .github/workflows/bench.yml
)

if [ "${1:-}" = "--paths" ]; then
  printf '%s\n' "${paths[@]}"
  exit 0
fi

entries="$(git ls-tree --full-tree "${1:-HEAD}" -- "${paths[@]}")"
if [ -z "$entries" ]; then
  echo "$0: none of the measured paths is in ${1:-HEAD}" >&2
  exit 1
fi
printf '%s\n' "$entries" | git hash-object --stdin
