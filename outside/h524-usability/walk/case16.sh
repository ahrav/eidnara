#!/usr/bin/env bash
# case 16: "each such retire ahead of an end", written as one run of lines: 1,000 retires and the end behind them
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case16"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
N=1000; RUN=${RUN:-1}; WS="ws-c16-run$RUN"; QUIET=1
gw_start A; gw_bind A "$WS" erin s-e '["memory","host_references"]' '["find","read","write","end"]'; H=$H_A
jq -cn --arg h "$H" --argjson n "$N" 'range(1;$n+1) | {write:{request_id:("f-\(.)"),handle:$h,source:"host_references",write_id:("wf-\(.)"),deadline_ms:5000,refer:{key:("rec/\(.)"),revision:1,order:1,fields:["kettlebourne record \(.)"]}}}' > "$W/refer.jsonl"
{ jq -cn --arg h "$H" --argjson n "$N" 'range(1;$n+1) | {write:{request_id:("t-\(.)"),handle:$h,source:"host_references",write_id:("wt-\(.)"),deadline_ms:5000,retire:{key:("rec/\(.)"),revision:1}}}'; jq -cn --arg h "$H" '{end:{request_id:"e-1",handle:$h,source:"host_references"}}'; } > "$W/retire-and-end.jsonl"
gw_step A "$W/refer.jsonl" "$W/refer.out"
gw_batch A "$W/retire-and-end.jsonl" "$W/retire-and-end.out"
gw_stop A
jq -r '.outcome // .refusal' "$W/retire-and-end.out" | sort | uniq -c | tr '\n' ';'; echo
gw_start B; gw_bind B "$WS" erin s-e2 '["memory","host_references"]' '["find","read","write","end"]'
finds=0; left=0
while :; do find B kettlebourne '["host_references"]' 32; finds=$((finds + 1)); [ "$NREF" = 0 ] && break; left=$((left + NREF))
    while IFS=$'\t' read -r k rev; do retire B "$k" "$rev"; done < <(printf '%s' "$ANS" | jq -r '.results[] | [.key, .revision] | @tsv'); [ "$finds" -gt 40 ] && break; done
gw_stop B
unset QUIET
row 16 "erin on a new gateway behind 1,000 retires and the end written as one run of lines: references that still stood" "$left" "0 wanted by O2.4; answers: $(jq -r '.outcome // .refusal' "$W/retire-and-end.out" | sort | uniq -c | tr -s ' ' | tr '\n' ';')"
