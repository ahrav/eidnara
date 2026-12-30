#!/bin/bash
# ask2.sh <tag>: every reader asked as each twin for both twins' marks, the daemon(s) running. The twins come from
# the environment as in duo.sh (H320_PA, H320_PB, H320_DA, H320_DB, H320_RA, H320_RB).
#   readers-<x>-gw-v1.out, -gw-v2.out   Find and Read through the gateway under versions 1 and 2, the project mapped
#   readers-<x>-tools.out               the gateway's tool mode (versions 1 and 2 offered)
#   readers-<x>-pi/                      a Pi session of a new id under the twin's principal: its request (the block),
#                                        the search and the notes
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
tag="$1"; out="$SCR/ans/$tag"
PA="${H320_PA:-ann}"; PB="${H320_PB:-bob}"; DA="${H320_DA:-$SCR/w/acme/app}"; DB="${H320_DB:-$SCR/w/acme/app}"; RA="${H320_RA:-$tag}"; RB="${H320_RB:-$RA}"
printf '%s\n' '{"find_read":{"query":"mirk dovo"}}' > "$out/queries.jsonl"; echo '["mirk dovo"]' > "$out/queries.json"
bind() { jq -cn --argjson v "$1" --arg pr "$2" --arg d "$3" '{versions:$v,workspace:"acme",principal:$pr,host_session:"hs-1",sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}'; }
jq -n '[{say: "What is stored for this project?"}, {tool: "eidnara_search", args: {query: "mirk dovo"}}, {tool: "eidnara_note", args: {action: "read"}}]' > "$out/fresh.steps.json"
one() { # <letter> <principal> <dir> <root>
  local x="$1" p="$2" d="$3" r="$4" gp="$2"; [ "$p" = - ] && gp=me
  gw "$r" "$(bind '[1]' "$gp" "$d")" "$out/queries.jsonl" > "$out/readers-$x-gw-v1.out" 2>&1
  gw "$r" "$(bind '[1,2]' "$gp" "$d")" "$out/queries.jsonl" > "$out/readers-$x-gw-v2.out" 2>&1
  tools "$r" "$(bind '[1,2]' "$gp" "$d" | jq -c '. + {request_id:"launch"}')" "$out/queries.json" > "$out/readers-$x-tools.out" 2>&1
  ( [ "$p" = - ] || export H320_PRINCIPAL="$p"; pi_day "$r" "$d" "$out/readers-$x-pi" "fresh-$x" "$out/fresh.steps.json" )
}
one a "$PA" "$DA" "$RA"; one b "$PB" "$DB" "$RB"
