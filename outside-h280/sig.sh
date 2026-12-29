#!/bin/sh
# Seat h280: a cell's outcome as one line, to hold a second run against the first.
#   RUNS=<dir> outside-h280/sig.sh <cell>
out=$RUNS/$1
act=$(cat "$out/act-time.txt" 2>/dev/null)
[ -z "$act" ] && { echo "no-act"; exit 0; }
jq -r --arg act "$act" '
  def t(x): if x == null then null else ((x | sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601) + ((x | capture("\\.(?<f>[0-9]+)Z$").f | tonumber) / 1000)) end;
  select(.seq > 0 and .outcome != "arrived" and .outcome != "silent_net_down_begin")
  | select((t(.end) - t($act)) > -3)
  | "\(.purpose):\(.outcome)@\((t(.end) - t($act)) | round)\(if .resendOfSeq then ":resend" else "" end)"' "$out/meter.jsonl" | tr '\n' ' '
for l in settled later; do
    [ -f "$out/ledger-$l.json" ] && jq -r --arg l "$l" '[.sessions[] | "seg=\(.history_segment_count) cap=\(.captureStatus | if .h280_error then "ERR" else "c\(.completed)/f\(.failed)/p\(.pending)" end)"] | unique | "|\($l) " + join(",")' "$out/ledger-$l.json" 2>/dev/null | tr '\n' ' '
done
echo
