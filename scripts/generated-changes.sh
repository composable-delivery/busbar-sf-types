#!/usr/bin/env bash
# Carries the output of the type generator from the job that runs it to a job that may write.
# The job that generates runs code of npm packages and crates, so it has a read-only token; the
# job with the write token takes a patch of the generated paths and runs none of that code.
#
#   scripts/generated-changes.sh save <patch>    # stages the generated changes, writes them;
#                                                # fails when anything else changed
#   scripts/generated-changes.sh apply <patch>   # stages the patch; fails when it holds
#                                                # anything but plain files of generated paths
set -euo pipefail

# Everything scripts/generate.sh and the documentation_pages binary write.
paths=(
  crates/sf-types/src
  crates/sf-types/Cargo.toml
  .typegen-reports
  sf-typegen/schema/documentation-pages.json
  missing_categories.json
  missing_overlays.json
  assets/type-graph.json
  assets/type-graph.dot
)

is_generated() {
  case "$1" in
    crates/sf-types/src/*.rs | crates/sf-types/src/*.md | crates/sf-types/Cargo.toml) ;;
    .typegen-reports/*.json | .typegen-reports/*.txt) ;;
    sf-typegen/schema/documentation-pages.json) ;;
    missing_categories.json | missing_overlays.json) ;;
    assets/type-graph.json | assets/type-graph.dot) ;;
    *) return 1 ;;
  esac
}

save() {
  local path
  for path in "${paths[@]}"; do
    if [ -e "$path" ] || git ls-files --error-unmatch "$path" >/dev/null 2>&1; then
      git add -A -- "$path"
    fi
  done
  if ! git diff --quiet || [ -n "$(git ls-files --others --exclude-standard)" ]; then
    echo "::error::The generator changed files outside the paths of $0:" >&2
    git status --porcelain=v1 | grep -v '^[ADM] ' >&2 || true
    return 1
  fi
  git diff --cached --binary --no-renames >"$1"
}

apply() {
  if [ ! -s "$1" ]; then
    echo "::error::$1 is empty or missing" >&2
    return 1
  fi
  git apply --index --binary --whitespace=nowarn "$1"
  local refused=0 meta path mode
  while IFS=$'\t' read -r meta path; do
    # ":<old mode> <new mode> <old id> <new id> <status>"
    read -r _ mode _ <<<"$meta"
    if ! is_generated "$path" || { [ "$mode" != 100644 ] && [ "$mode" != 000000 ]; }; then
      echo "::error::The patch may not change $path (mode $mode)" >&2
      refused=1
    fi
  done < <(git diff --cached --raw --no-renames)
  if [ "$refused" -ne 0 ]; then
    git reset --quiet --hard
    return 1
  fi
}

main() {
  if [ $# -ne 2 ] || { [ "$1" != save ] && [ "$1" != apply ]; }; then
    echo "usage: $0 save|apply <patch>" >&2
    return 2
  fi
  local patch
  patch="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
  cd "$(git rev-parse --show-toplevel)"
  if ! git diff --cached --quiet; then
    echo "::error::Changes are already staged" >&2
    return 1
  fi
  "$1" "$patch"
}

main "$@"
