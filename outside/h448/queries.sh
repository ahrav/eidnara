#!/usr/bin/env bash
# The outside seat h448: twelve shapes of the first Find's query, one a file of the base case, as one directory on the
# scripted provider and on a real build of the checkout (the probe in crates/daemon/tests/portable_build.rs).
# usage: queries.sh <author-run> <base case file> <work directory> <records directory> <target dir>
set -u
A=$1; B=$2; D=$3; REC=$4; TARGET=$5
rm -rf "$D"; mkdir -p "$D" "$REC"
i=0
while IFS='|' read -r q label; do
  i=$((i+1))
  sed -e "8s/\"query\": \"valve\"/\"query\": \"$q\"/" -e "2s/the second correction\"/the second correction [$label]\"/" "$B" > "$D/q$(printf %02d $i).json"
done <<'ROWS'
valv|a part of a word, its head (valv)
alve|a part of a word, its tail (alve)
cellar valve|two words in the summary's order
valve cellar|two words in the other order
the valve|a word of the summary and one it holds twice over (the)
valve.|the word with a full stop
cellar-valve|two words with a hyphen
tank|a word of the rationale alone
valve pump|a word of the summary and one of no text
Valve|the word with a capital
va lve|the word cut by a space
valves|the word in the plural
ROWS
"$A" "$D" release "$REC/scripted.json" > "$REC/scripted.txt" 2>&1; echo "exit=$?" >> "$REC/scripted.txt"
( cd "$(dirname "$0")/../.." && H448_DIR="$D" H448_OUT="$REC/real-build.json" CARGO_TARGET_DIR="$TARGET" \
  cargo test --locked -p daemon --test portable_build -- --ignored --exact h448_a_directory_of_its_author_on_a_real_build ) > "$REC/real-build.txt" 2>&1
row() { jq -r '.cases[] | (.name | capture("\\[(?<m>[^\\]]*)\\]$").m) + "\t" + .result + (if .step != null then " at step " + (.step | tostring) + ": " + .reason else "" end)' "$1"; }
paste <(row "$REC/scripted.json") <(row "$REC/real-build.json" | cut -f2) | awk -F'\t' 'BEGIN {print "the first query\tscripted provider\treal build"} {print}' > "$REC/table.tsv"
cat "$REC/table.tsv"
