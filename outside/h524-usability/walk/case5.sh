#!/usr/bin/env bash
# case 5: a whole principal's access ended with N references handed in: lines, answers and seconds
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case5"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
N=$1; RUN=$2; WS="ws-c5-n$N-run$RUN"; QUIET=1
gw_start A; gw_bind A "$WS" erin s-e '["memory","host_references"]' '["find","read","write","end"]'
H=$H_A
jq -cn --arg h "$H" --argjson n "$N" 'range(1;$n+1) | {write:{request_id:("f-\(.)"),handle:$h,source:"host_references",write_id:("wf-\(.)"),deadline_ms:5000,refer:{key:("rec/\(.)"),revision:1,order:1,fields:["dorvanquay record \(.)","team north"]}}}' > "$W/refer-$N.jsonl"
jq -cn --arg h "$H" --argjson n "$N" 'range(1;$n+1) | {write:{request_id:("t-\(.)"),handle:$h,source:"host_references",write_id:("wt-\(.)"),deadline_ms:5000,retire:{key:("rec/\(.)"),revision:1}}}' > "$W/retire-$N.jsonl"
gw_batch A "$W/refer-$N.jsonl" "$W/refer-$N-run$RUN.out"; REFER_S=$BATCH_S
REFER_OK=$(grep -c '"outcome":"written"' "$W/refer-$N-run$RUN.out")
find A dorvanquay '["host_references"]' 32; BEFORE=$NREF; BEFORE_REPORT=$(printf '%s' "$ANS" | jq -c '.sources[0] | del(.source)')
gw_batch A "$W/retire-$N.jsonl" "$W/retire-$N-run$RUN.out"; RETIRE_S=$BATCH_S
RETIRE_OK=$(grep -c '"outcome":"written"' "$W/retire-$N-run$RUN.out")
find A dorvanquay '["host_references"]' 32; AFTER=$NREF
gw_stop A
printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$N" "$RUN" "$REFER_OK" "$REFER_S" "$BEFORE" "$BEFORE_REPORT" "$RETIRE_OK" "$RETIRE_S" "$AFTER" | tee -a "$S/case5.tsv"
