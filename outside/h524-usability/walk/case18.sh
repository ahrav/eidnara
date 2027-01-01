#!/usr/bin/env bash
# case 18: what a reader's one question costs while D dead references stand beside 3 live ones (the taking back of the D was lost or is owed)
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case18"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
D=$1; RUN=$2; LIMIT=${3:-10}; WS="ws-c18-d$D-l$LIMIT-run$RUN"; QUIET=1
gw_start A; gw_bind A "$WS" fay s-f '["memory","host_references"]' '["find","read","write","end"]'; H=$H_A
jq -cn --arg h "$H" --argjson n "$D" 'range(1;$n+1) | {write:{request_id:("f-\(.)"),handle:$h,source:"host_references",write_id:("wf-\(.)"),deadline_ms:5000,refer:{key:("closed/\(.)"),revision:1,order:1,fields:["lynchmere report \(.)"]}}}' > "$W/dead.jsonl"
gw_step A "$W/dead.jsonl" "$W/dead.out"
for i in 1 2 3; do refer A "open/live-$i" 1 1 "$(jq -cn --arg i "$i" '["lynchmere report live " + $i]')"; done
# the reader's question; the host's fetch passes a key that begins open/ and fails one that begins closed/, and the host retires what failed
rounds=0; shown=0; retired=0; t0=$(date +%s%N)
while :; do
    find A "lynchmere report" '["host_references"]' "$LIMIT"; rounds=$((rounds + 1))
    live=$(printf '%s' "$ANS" | jq -r '[.results[] | select(.key | startswith("open/"))] | length')
    dead=$(printf '%s' "$ANS" | jq -r '[.results[] | select(.key | startswith("closed/"))] | length')
    [ "$rounds" = 1 ] && first="$live live, $dead dead"
    [ "$dead" = 0 ] && { shown=$live; break; }
    while IFS= read -r k; do retire A "$k" 1; retired=$((retired + 1)); done < <(printf '%s' "$ANS" | jq -r '.results[] | select(.key | startswith("closed/")) | .key')
    [ "$rounds" -gt 400 ] && break
done
t1=$(date +%s%N)
gw_stop A
printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$D" "$LIMIT" "$RUN" "$first" "$rounds" "$retired" "$shown" "$(awk -v a="$t0" -v b="$t1" 'BEGIN{printf "%.2f", (b-a)/1e9}')" | tee -a "$S/case18.tsv"
