#!/bin/sh
# Seat h280: one cell's record, short. Usage: RUNS=<dir> outside-h280/summ.sh <cell>
set -u
out=$RUNS/$1
act=$(cat "$out/act-time.txt" 2>/dev/null)
echo "=== $1   act at $act"
grep -v "NOT REACHED\|^down" "$out/timeline.txt" | cut -c1-170
echo "--- supplier (seq door purpose outcome | start and end in s from the act | ms | caller left at ms | resend of | stated in/out)"
jq -r --arg act "$act" '
  def rel(t): if t == null then "-" else (((t | sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601) + ((t | capture("\\.(?<f>[0-9]+)Z$").f | tonumber) / 1000)) - ((($act) | sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601) + ((($act) | capture("\\.(?<f>[0-9]+)Z$").f | tonumber) / 1000)) | . * 10 | round / 10 | tostring) end;
  select(.seq > 0 and .outcome != "arrived" and .outcome != "silent_net_down_begin")
  | [.seq, .door, .purpose, .outcome, rel(.start), rel(.end), .ms, (.callerGoneMs // "-"), (.resendOfSeq // "-"), (.statedInput // "-"), (.statedOutput // "-")] | @tsv' "$out/meter.jsonl" |
    awk -F'\t' -v OFS='\t' '{ if ($5 + 0 > -8 || $6 + 0 > -8) print }'
echo "--- never ended at the supplier (arrived, no end written)"
jq -r -s 'group_by(.seq)[] | select(length == 1 and (.[0].outcome == "arrived" or .[0].outcome == "silent_net_down_begin")) | .[0] | [.seq, .door, .purpose, .outcome, .start] | @tsv' "$out/meter.jsonl"
for s in before after-3s settled reopened later later2; do
    f=$out/screen-$s.txt
    [ -f "$f" ] || continue
    echo "--- screen $s"
    grep -v "ballast words\|^[─ ]*$\|▀▀▀\|^  ┃ *$" "$f" | tail -9 | cut -c1-170
done
for l in settled later later2; do
    f=$out/ledger-$l.json
    [ -f "$f" ] || continue
    echo "--- daemon $l"
    jq -r '.sessions | to_entries[] | "  \(.key[0:13]) segments=\(.value.history_segment_count) capture=\(.value.captureStatus | tostring | .[0:120])\n  \(.value.statusLines[1:-1] | join(" / ") | .[0:400])"' "$f"
done
for p in after-3s settled; do
    echo "--- processes $p: $(wc -l < "$out/processes-$p.txt" 2>/dev/null)"
    cut -c1-150 "$out/processes-$p.txt" 2>/dev/null | sed 's|/data/tsw/tmp/||g' | head -8
done
[ -f "$out/left-processes.txt" ] && { echo "--- left at the cell's end"; cut -c1-150 "$out/left-processes.txt"; }
