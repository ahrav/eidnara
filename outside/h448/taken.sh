#!/usr/bin/env bash
# The outside seat h448, part 2's second half: every mistake that the loader took, as one directory with one file a
# mistake, run on the scripted provider and on a real build of the checkout through the probe in
# crates/daemon/tests/portable_build.rs. usage: taken.sh <author-run> <work of mistakes.sh> <records of mistakes.sh> <target dir>
set -u
A=$1; WORK=$2; REC=$3; TARGET=$4
NAME=shared-case-2-corrected-twice.json
DIR="$WORK/taken"; rm -rf "$DIR"; mkdir -p "$DIR"
awk -F'\t' 'NR > 1 && $3 ~ /^taken/ {print $1}' "$REC/table.tsv" | while read -r id; do
  # the case's name ends with the mistake's id, so that the loader takes the set
  sed "2s/the second correction\"/the second correction [$id]\"/" "$WORK/$id/$NAME" > "$DIR/$id.json"
done
ls "$DIR" > "$REC/taken.files.txt"
"$A" "$DIR" release "$REC/taken.scripted.json" > "$REC/taken.scripted.txt" 2>&1; echo "exit=$?" >> "$REC/taken.scripted.txt"
rm -f "$REC/taken.real-build.json"
( cd "$(dirname "$0")/../.." && H448_DIR="$DIR" H448_OUT="$REC/taken.real-build.json" CARGO_TARGET_DIR="$TARGET" \
  cargo test --locked -p daemon --test portable_build -- --ignored --exact h448_a_directory_of_its_author_on_a_real_build ) > "$REC/taken.real-build.txt" 2>&1
echo "exit=$?" >> "$REC/taken.real-build.txt"
{
  printf 'id\tscripted provider\treal build\n'
  for f in $(cat "$REC/taken.files.txt"); do
    id=${f%.json}
    s=$(jq -c --arg id "[$id]" '.cases[] | select(.name | endswith($id)) | del(.name)' "$REC/taken.scripted.json")
    r=$(jq -c --arg id "[$id]" '.cases[] | select(.name | endswith($id)) | del(.name)' "$REC/taken.real-build.json" 2>/dev/null)
    printf '%s\t%s\t%s\n' "$id" "$s" "$r"
  done
} > "$REC/taken.tsv"
{ for w in scripted real-build; do jq -c --arg w "$w" '{run: $w, passed, cases: (.cases | length), not_served: (.not_served | length), contract_version, bound_versions, build, host_revision}' "$REC/taken.$w.json"; done; } > "$REC/taken.names.txt" 2>&1
