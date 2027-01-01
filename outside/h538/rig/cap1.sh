#!/usr/bin/env bash
# A host's capture through the plain gateway, by the contract's lines: bind, offer, work. Prints the work's prompt.
# usage: cap1.sh <principal> <host_session> <part id> <text>
set -uo pipefail
S=/data/tsw/tmp/h538.mOo43H
R="$S/rec"
host="$S/inst/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host"
who=$1; session=$2; part=$3; text=$4
coproc GW { "$S/e" "$host" gateway 2> "$R/h-capture-gateway.err"; }
say() { printf '%s\n' "$1" >&"${GW[1]}"; IFS= read -r -t 30 line <&"${GW[0]}"; printf '%s\n' "$line"; }
bind=$(jq -cn --arg p "$who" --arg s "$session" --arg d "$S/proj" '{bind:{request_id:"b1",versions:[1,2],workspace:"ws-1",principal:$p,host_session:$s,sources:["memory"],operations:["find","read","capture","infer"],directory:$d,existing_project:true}}')
answer=$(say "$bind"); echo "bind: $(jq -c 'del(.handle)' <<<"$answer")"
handle=$(jq -r '.handle' <<<"$answer")
offer=$(jq -cn --arg h "$handle" --arg i "$part" --arg t "$text" '{capture:{request_id:"o1",handle:$h,deadline_ms:5000,offer:{parts:[{id:$i,by:"user",text:$t}]}}}')
echo "offer: $(say "$offer")"
for n in 1 2 3 4 5 6; do
  work=$(say "$(jq -cn --arg h "$handle" --arg r "w$n" '{capture:{request_id:$r,handle:$h,deadline_ms:5000,work:{}}}')")
  if [ "$(jq -r '.outcome' <<<"$work")" = "work" ]; then break; fi
  echo "work $n: $work"; sleep 1
done
printf '%s\n' "$work" > "$R/h-capture-work-$part.json"
echo "work: $(jq -c '{outcome, work_id, lease_ms, max_output_tokens, system_bytes:(.system|length), prompt_bytes:(.prompt|length)}' <<<"$work")"
if [ -n "${OUTPUT_FILE:-}" ] && [ "$(jq -r '.outcome' <<<"$work")" = "work" ]; then
  wid=$(jq -r '.work_id' <<<"$work")
  echo "result: $(say "$(jq -cn --arg h "$handle" --arg w "$wid" --rawfile o "$OUTPUT_FILE" '{capture:{request_id:"r1",handle:$h,deadline_ms:5000,result:{work_id:$w,output:$o}}}')")"
  sleep 2
  echo "work after: $(say "$(jq -cn --arg h "$handle" '{capture:{request_id:"w9",handle:$h,deadline_ms:5000,work:{}}}')")"
fi
exec {GW[1]}>&-
wait "$GW_PID" 2>/dev/null
