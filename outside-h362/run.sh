#!/usr/bin/env bash
# Plays one run of the noninterference measurement (outside seat h362).
# usage: run.sh LABEL HARNESS TOOLS_JSON R1 R2 R3 BESIDE FAILED ANSWER REASONING [ECHO_ARGS ECHO_RESULT ECHO_ANSWER ECHO_TYPED [SECOND_ARGS]]
set -euo pipefail
S=$(cat ~/research/outside/scratch-path.txt)
BIN=${H362_BIN:-/data/tsw/checkout/target/debug/deps/daemon-ddfe3a6d250cf463}
OUT=${H362_OUT:-$S/out}
mkdir -p "$S/runs" "$OUT"
label=$1
echo_json=null
if [ $# -ge 14 ]; then
  echo_json=$(jq -n --arg a "${11}" --arg r "${12}" --arg s "${13}" --arg t "${14}" --arg second "${15:-}" '{args: $a, result: $r, answer: $s, typed: $t} + (if $second == "" then {} else {second_args: $second} end)')
fi
jq -n --arg label "$1" --arg root "$S/r" --arg out "$OUT" --arg harness "$2" --argjson tools "$3" \
  --arg r1 "$4" --arg r2 "$5" --arg r3 "$6" --arg beside "$7" --argjson failed "$8" --arg answer "$9" \
  --arg reasoning "${10}" --argjson echo "$echo_json" --argjson usage "${H362_USAGE:-[]}" \
  --argjson calls "${H362_CALLS:-[]}" --argjson restart "${H362_RESTART:-false}" --argjson snapshots "${H362_SNAPSHOTS:-false}" \
  '{label: $label, root: $root, out: $out, harness: $harness, tools: $tools, results: [$r1, $r2, $r3],
    beside: $beside, failed: $failed, answer: $answer, reasoning: $reasoning, exchanges: 40, echo: $echo, usage: $usage, calls: $calls, restart: $restart, snapshots: $snapshots}' > "$S/runs/$label.json"
H362_RUN="$S/runs/$label.json" "$BIN" --exact tests::transient_noninterference_tests::play_the_run_file \
  --nocapture > "$OUT/$label.log" 2>&1 || { echo "FAILED $label"; tail -5 "$OUT/$label.log"; exit 1; }
rm -rf "$S/r"
LC_ALL=C sort -t $'\t' -k1,1 -o "$OUT/$label.tsv" "$OUT/$label.tsv"
