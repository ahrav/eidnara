#!/usr/bin/env bash
# The outside seat h448: words of a setup statement that the contract leaves open, one a file of the base case: nine
# writers of the put, an empty category, lineage, rationale and summary, a directory of two components and an empty
# principal. Each file is loaded alone; those that the loader takes run as one directory on the scripted provider and on
# a real build of the checkout (the probe in crates/daemon/tests/portable_build.rs).
# usage: setup-words.sh <author-run> <base case file> <work directory> <records directory> <target dir>
set -u
A=$1; B=$2; WORK=$3; REC=$4; TARGET=$5
D="$WORK/all"; T="$WORK/taken"; rm -rf "$WORK"; mkdir -p "$D" "$T" "$REC"
named() { sed -e "$1" -e "2s/the second correction\"/the second correction [$2]\"/" "$B" > "$D/$3.json"; }
i=0
for w in user assistant model tool agent system harness User usr; do
  i=$((i+1)); named "6s/\"writer\": \"user\"/\"writer\": \"$w\"/" "writer $w" "writer-$i-$w"
done
named '6s/"category": "DECISION"/"category": ""/' 'category empty' x-category-empty
named '6s/"lineage": "valve"/"lineage": ""/' 'lineage empty' x-lineage-empty
named '6s/"rationale": "the tank is full by then"/"rationale": ""/' 'rationale empty' x-rationale-empty
named '6s/"summary": "The cellar valve opens at six"/"summary": ""/' 'summary empty' x-summary-empty
named '5s/"directory": "work"/"directory": "..\/work"/' 'directory with dots' x-directory-dots
named 's/"principal": "alice"/"principal": ""/' 'principal empty' x-principal-empty
for d in 1 5 20 100; do named "s/\"deadline_ms\": 1000/\"deadline_ms\": $d/g" "every deadline $d ms" "y-deadline-$d"; done
named 's/"principal": "alice"/"principal": "alice smith"/' 'principal with a space' z-principal-space
named 's/"principal": "alice"/"principal": "alice\/..\/bob"/' 'principal with slashes and dots' z-principal-slashes
named 's/"host_session": "session"/"host_session": "session one"/' 'host session with a space' z-session-space
named '5s/"directory": "work"/"directory": "my work"/' 'directory with a space' z-directory-space
named '5s/"directory": "work"/"directory": "wörk"/' 'directory with an umlaut' z-directory-umlaut
named 's/"gateway": "first"/"gateway": "first gateway"/' 'gateway name with a space' z-gateway-space
named '6s/"summary": "The cellar valve opens at six"/"summary": "The cellar valve\\nopens at six ⏰"/' 'summary with a line break and a sign' z-summary-break
named 's/"query": "valve"/"query": "VALVE"/' 'the first query in capitals' z-query-capitals
named 's/"limit": 5/"limit": 100/g' 'every limit 100' z-limit-100
: > "$REC/loader.txt"
for f in "$D"/*.json; do
  b=$(basename "$f" .json); mkdir -p "$WORK/one/$b"; cp "$f" "$WORK/one/$b/"
  out=$("$A" "$WORK/one/$b" release 2>&1 | head -1 | sed "s|$WORK/one/$b/||")
  printf '%s\t%s\n' "$b" "$out" >> "$REC/loader.txt"
  case $out in LOADED*) cp "$f" "$T/";; esac
done
"$A" "$T" release "$REC/scripted.json" > "$REC/scripted.txt" 2>&1; echo "exit=$?" >> "$REC/scripted.txt"
( cd "$(dirname "$0")/../.." && H448_DIR="$T" H448_OUT="$REC/real-build.json" CARGO_TARGET_DIR="$TARGET" \
  cargo test --locked -p daemon --test portable_build -- --ignored --exact h448_a_directory_of_its_author_on_a_real_build ) > "$REC/real-build.txt" 2>&1
row() { jq -r '.cases[] | (.name | capture("\\[(?<m>[^\\]]*)\\]$").m) + "\t" + .result + (if .step != null then " at step " + (.step | tostring) + ": " + .reason else "" end)' "$1"; }
paste <(row "$REC/scripted.json") <(row "$REC/real-build.json" | cut -f2) | awk -F'\t' 'BEGIN {print "the word\tscripted provider\treal build"} {print}' > "$REC/table.tsv"
cat "$REC/table.tsv"
