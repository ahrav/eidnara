#!/usr/bin/env bash
# Outside seat h523: the answer lines of the scripted provider of one commit on release 1's 37 files, recorded by a
# program in a client's place that hands every line on, twice. The record a run: the sorted answer lines with the
# values that a provider draws at random (handles, keys) and the request ids replaced, and their digest.
# usage: probe-answers.sh <label> <commit>
set -u
S=$(cat ~/research/outside/scratch-path)
R=~/research/outside/probe-answers
label=$1
commit=$2
src=$S/src-dev/$label
out=$R/$label
rm -rf "$src"
mkdir -p "$src" "$out"
cd /data/tsw/checkout || exit 2
git archive "$commit" Cargo.toml Cargo.lock rust-toolchain.toml crates packages | tar -x -C "$src" || exit 2
conf=$src/crates/portable-conformance
mkdir -p "$conf/examples"
awk -v l="const BUILT_FOR: &str = \"$label\";" '{ if ($0 ~ /\/\/LABEL/) print l; else print }' ~/research/outside/h523_through.rs.tmpl > "$conf/examples/h523_through.rs"
find "$conf" "$src/crates/portable-contract" -type f -exec touch {} +
(cd "$src" && CARGO_TARGET_DIR="$S/target-dev" cargo clean --locked -q -p portable-conformance -p portable-contract) > "$out/clean.log" 2>&1
(cd "$src" && CARGO_TARGET_DIR="$S/target-dev" cargo build --locked -q -p portable-conformance --example h523_through) > "$out/build.log" 2>&1
status=$?
bin=$S/target-dev/debug/examples/h523_through
if [ "$status" -eq 0 ] && [ "$("$bin" which)" != "$label" ]; then status=stale; fi
printf 'commit\t%s\ncommitted\t%s\nbuild_status\t%s\n' "$commit" "$(git log -1 --format=%cI "$commit")" "$status" > "$out/meta.tsv"
if [ "$status" = 0 ]; then
  for run in 1 2; do
    log=$S/rec/$label-$run
    pipes=$S/pipes/$label-rec-$run
    rm -rf "$log" "$pipes" && mkdir -p "$log" "$S/pipes" && mkdir -m 700 "$pipes"
    printf '#!/bin/sh\n# Records the lines of one gateway and ends as the gateway ended.\nlog=%s\nn=$$\ntee -a "$log/$n.req" | { "$@"; echo $? > "$log/$n.st"; } | tee -a "$log/$n.ans"\nexit "$(cat "$log/$n.st")"\n' "$log" > "$log/recorder"
    chmod 700 "$log/recorder"
    TMPDIR="$S" timeout 600 "$bin" "$log/recorder" "$pipes" "$S/dirs/release1-fixtures" h523-recorder > "$out/report.$run.json" 2> "$out/stderr.$run"
    printf 'run %s\texit=%s\t%s\n' "$run" "$?" "$(jq -c '{passed, pass:([.cases[]|select(.result=="pass")]|length), fail:([.cases[]|select(.result=="fail")]|length)}' "$out/report.$run.json" 2>/dev/null)" >> "$out/runs.tsv"
    cat "$log"/*.ans 2>/dev/null | sed -E 's/"handle":"[^"]*"/"handle":"H"/g; s/"request_id":"[^"]*"/"request_id":"R"/g; s/"key":"[^"]*"/"key":"K"/g' | LC_ALL=C sort > "$out/answers.$run.sorted"
    cat "$log"/*.req 2>/dev/null | sed -E 's/"handle":"[^"]*"/"handle":"H"/g; s/"request_id":"[^"]*"/"request_id":"R"/g; s/"key":"[^"]*"/"key":"K"/g' | LC_ALL=C sort > "$out/requests.$run.sorted"
    printf 'run %s\tanswers=%s\tanswer_digest=%s\trequests=%s\trequest_digest=%s\n' "$run" "$(wc -l < "$out/answers.$run.sorted")" "$(sha256sum < "$out/answers.$run.sorted" | cut -c1-12)" "$(wc -l < "$out/requests.$run.sorted")" "$(sha256sum < "$out/requests.$run.sorted" | cut -c1-12)" >> "$out/runs.tsv"
    [ -s "$out/stderr.$run" ] || rm -f "$out/stderr.$run"
    rm -rf "$log" "$pipes"
  done
fi
rm -rf "$src"
echo "$label build=$status"
