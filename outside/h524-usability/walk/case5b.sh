#!/usr/bin/env bash
# case 5b: the same taking back of N references, one line at a time (each retire written once the one before has its answer)
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case5b"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
N=$1; RUN=$2; WS="ws-c5b-n$N-run$RUN"; QUIET=1
gw_start A; gw_bind A "$WS" erin s-e '["memory","host_references"]' '["find","read","write","end"]'
H=$H_A
jq -cn --arg h "$H" --argjson n "$N" 'range(1;$n+1) | {write:{request_id:("f-\(.)"),handle:$h,source:"host_references",write_id:("wf-\(.)"),deadline_ms:5000,refer:{key:("rec/\(.)"),revision:1,order:1,fields:["dorvanquay record \(.)","team north"]}}}' > "$W/refer.jsonl"
jq -cn --arg h "$H" --argjson n "$N" 'range(1;$n+1) | {write:{request_id:("t-\(.)"),handle:$h,source:"host_references",write_id:("wt-\(.)"),deadline_ms:5000,retire:{key:("rec/\(.)"),revision:1}}}' > "$W/retire.jsonl"
gw_step A "$W/refer.jsonl" "$W/refer-$N-run$RUN.out"; REFER_S=$STEP_S; REFER_OK=$(grep -c '"outcome":"written"' "$W/refer-$N-run$RUN.out")
find A dorvanquay '["host_references"]' 32; BEFORE=$NREF
gw_step A "$W/retire.jsonl" "$W/retire-$N-run$RUN.out"; RETIRE_S=$STEP_S; RETIRE_OK=$(grep -c '"outcome":"written"' "$W/retire-$N-run$RUN.out")
find A dorvanquay '["host_references"]' 32; AFTER=$NREF
gw_stop A
printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$N" "$RUN" "$REFER_OK" "$REFER_S" "$BEFORE" "$RETIRE_OK" "$RETIRE_S" "$AFTER" | tee -a "$S/case5b.tsv"
