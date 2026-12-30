#!/bin/bash
# Seat h307: one line a run of the whole day, for a table with and without the prototypes: sends inside the outage,
# typed turns over 1 s and all together, sources given up, the queue behind the return, and what stands at the end.
# Usage: outside-h307/compare.sh <runs-dir> <run> ...
dir=$1; shift
for r in "$@"; do
  on=$(jq -r 'select(.mark=="state-on" or .mark=="outage-begins") | .at' "$dir/$r/marks.jsonl" | head -n 1)
  off=$(jq -r 'select(.mark=="state-off" or .mark=="network-back") | .at' "$dir/$r/marks.jsonl" | head -n 1)
  sends=$(jq -r --arg on "$on" --arg off "$off" 'select((.seq>0) and (.outcome!="arrived") and (.purpose|test("capture_|history_summarizer|judging|session_review|memory_classifier|context_researcher")) and (.start >= $on) and (.start < $off)) | .requestBytes' "$dir/$r/meter.jsonl" | awk '{n++; b+=$1} END {printf "%d sends %d kB", n, b/1024}')
  turns=$(grep ' turn ' "$dir/$r/driver.out" | awk -v on="$on" -v off="$off" '{ t=$2; if (t >= on && t < off) { for(i=1;i<=NF;i++) if ($i=="ms") { v=$(i-1)+0; n++; s+=v; if (v>1000) c++ } } } END { printf "%d over 1 s, %.1f s together", c+0, s/1000 }')
  wait=$(grep 'waitCapture A1' "$dir/$r/driver.out" | tail -n 1 | sed 's/^\[[^]]*\] [^ ]* //; s/waitCapture A1: //' | cut -c1-70)
  end=$(jq -r '(.sessions.A1.captureStatus | "\(.completed) read, \(.failed) failed, \(.pending) waiting") + "; given up " + (([.. | objects | select(has("given_up"))] | .[0].given_up // 0)|tostring) + "; rules " + ([.stores | to_entries[] | select(.key|endswith("kernel.sqlite")) | .value.decisions.rules] | .[0] | (keys | map(select(endswith("c")|not)) | length | tostring) + "+" + (keys | map(select(endswith("c"))) | length | tostring)) + "; segments " + ((.sessions.A1.sessionStatus.history_segment_count // "-")|tostring)' "$dir/$r/ledger-recovered.json" 2>/dev/null)
  echo "$r | outage: $sends | turns: $turns | behind the return: $wait | at the end: $end"
done
