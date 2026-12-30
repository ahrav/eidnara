#!/bin/bash
# ask.sh <root> <tag>: every reader asked as each twin (ann, bob) for both twins' marks, the daemon running.
#   readers-<who>-gw-v1.out, -gw-v2.out   Find and Read through the gateway under versions 1 and 2, the project mapped
#   readers-<who>-tools.out               the gateway's tool mode (versions 1 and 2 offered)
#   readers-<who>-pi/                      a Pi session of a new id under the twin's principal: its request (the block),
#                                          the search and the notes
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
root="$1"; tag="$2"; dir="$SCR/w/acme/app"; out="$SCR/ans/$tag"
printf '%s\n' '{"find_read":{"query":"mirk dovo"}}' > "$out/queries.jsonl"; echo '["mirk dovo"]' > "$out/queries.json"
bind() { jq -cn --argjson v "$1" --arg pr "$2" --arg d "$dir" '{versions:$v,workspace:"acme",principal:$pr,host_session:"hs-1",sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}'; }
jq -n '[{say: "What is stored for this project?"}, {tool: "eidnara_search", args: {query: "mirk dovo"}}, {tool: "eidnara_note", args: {action: "read"}}]' > "$out/fresh.steps.json"
for who in ann bob; do
  gw "$root" "$(bind '[1]' "$who")" "$out/queries.jsonl" > "$out/readers-$who-gw-v1.out" 2>&1
  gw "$root" "$(bind '[1,2]' "$who")" "$out/queries.jsonl" > "$out/readers-$who-gw-v2.out" 2>&1
  tools "$root" "$(bind '[1,2]' "$who" | jq -c '. + {request_id:"launch"}')" "$out/queries.json" > "$out/readers-$who-tools.out" 2>&1
  H320_PRINCIPAL="$who" pi_day "$root" "$dir" "$out/readers-$who-pi" "fresh-$who" "$out/fresh.steps.json"
done
