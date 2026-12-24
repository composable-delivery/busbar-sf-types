#!/usr/bin/env bash
# Copies a small sample of the retrieved fixtures into fuzz/corpus/<target>/, which git
# ignores. The fixtures are the submodule crates/sf-types/tests/fixtures.
set -euo pipefail

fuzz_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source_dir="$fuzz_dir/../crates/sf-types/tests/fixtures/retrieved/68.0"
# Documents of each directory, the size above which one is cut short, and the line after which
# the cut is made.
per_directory=8
max_bytes=32768
cut_after=300

if [[ ! -d "$source_dir" ]]; then
    echo "no fixtures: run git submodule update --init" >&2
    exit 1
fi

for target in document_parse typed_read check_scan dyn_parse canonical; do
    mkdir -p "$fuzz_dir/corpus/$target"
done

# Writes the document $1 of the type $2. A large one, such as a profile, keeps its first
# elements, up to the end of a child of the root, and is closed again.
sample() {
    if (($(wc -c <"$1") <= max_bytes)); then
        cat "$1"
    else
        awk -v root="$2" -v after="$cut_after" \
            '{ print } NR > after && /^    <\// { print "</" root ">"; exit }' "$1"
    fi
}

# The directory, and the type its documents are.
while read -r directory type; do
    count=0
    for file in "$source_dir/$directory"/*; do
        [[ -f "$file" ]] || continue
        head -c 512 "$file" | grep -q "<$type" || continue
        name="$type-$count"
        for target in document_parse typed_read check_scan canonical; do
            sample "$file" "$type" >"$fuzz_dir/corpus/$target/$name"
        done
        {
            echo "$type"
            sample "$file" "$type"
        } >"$fuzz_dir/corpus/dyn_parse/$name"
        count=$((count + 1))
        ((count < per_directory)) || break
    done
    if ((count == 0)); then
        echo "warning: no $type seed in $directory" >&2
    fi
done <<'LIST'
classes ApexClass
objects CustomObject
flows Flow
permissionsets PermissionSet
profiles Profile
workflows Workflow
layouts Layout
customMetadata CustomMetadata
labels CustomLabels
LIST
