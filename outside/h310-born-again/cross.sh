#!/bin/bash
# cross.sh <outdir>: a session id that one project deleted is used by another project. On a copy of the base, the
# first project deletes its sessions main1 and late1 (`session.delete`); then the neighbour's project, which never
# used that id, opens a Pi session under the id main1, with call ids that count from one (call-main1-1, ...):
# five memory tool calls, two note writes, a read of the notes, one typed rule. Three lives:
#   deleted   behind the first project's delete of main1, at once
#   standing  the control: the first project's main1 stands (no delete)
#   unused    the control: the neighbour's session takes an id that nobody used (cross9), the first project's delete done
#   restarted behind the first project's delete of main1 and a stop and a start of the daemon
# For each: the answers of the tools, the notes of the session in the store, and what a Find of the neighbour serves.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
out="$1"; mkdir -p "$out"; export H287_SLOW_MS=0
acme="$SCR/w/acme/app"; zeta="$SCR/w/zeta/app"
jq -n '[
  range(1;6) as $n | {tool:"eidnara_memory", args:{action:"create", category:"CONSTRAINTS", content:"Never touch the wexc0\($n) ledger."}}]
  + [{tool:"eidnara_note", args:{action:"write", content:"Note wexe01: ask about the tide."}},
     {tool:"eidnara_note", args:{action:"write", content:"Note wexe02: ask about the tide."}},
     {tool:"eidnara_note", args:{action:"read"}},
     {say:"Always check the wexd01 valve before a deploy."},
     {wait_ms: 8000}]' > "$out/steps.json"
printf '%s\n' '{"find_read":{"query":"wexc wexd wexe"}}' > "$out/queries.jsonl"
life() { # <name> <delete yes|no|restart> <session id>; `restart` deletes and then stops and starts the daemon
  local name="$1" del="$2" session="$3" root="cx$1"
  rm -rf "$SCR/$root"; cp -a "$SCR/snap/base" "$SCR/$root"; hstart "$root"; sleep 1
  {
    echo "== $name"
    if [ "$del" != no ]; then for s in main1 late1; do echo "the first project's session.delete $s: $(wire "$root" "$acme" pi "$s" '{"method":"session.delete"}' | cut -c1-120)"; done; fi
    if [ "$del" = restart ]; then hstop "$root"; hstart "$root"; sleep 1; echo "the daemon was stopped and started"; fi
    echo "the neighbour's session $session: $(pi_day "$root" "$zeta" "$out/pi-$name" "$session" "$out/steps.json")"
    jq -c '.[] | select(.tool != null) | {tool, text: (.args.content // .args.action), answer: (.result | tostring | if startswith("{") then (fromjson | "\(.outcome) \(.objectId // "")") else (split("\n") | .[0:3] | join(" / ")) end)}' "$out/pi-$name/$session.out.json"
    echo "notices: $(jq -c '[.[-1].notices[] | .[0:200]]' "$out/pi-$name/$session.out.json")"
    gw "$root" "$(jq -cn --arg d "$zeta" '{versions:[1,2],workspace:"zeta",principal:"pat",host_session:"hs-1",sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}')" "$out/queries.jsonl" > "$out/gw-$name.out" 2>&1
    echo "served to the neighbour afterwards: memory tool records $(grep -o 'wexc0[1-5]' "$out/gw-$name.out" | sort -u | wc -l) of 5, the typed rule $(grep -o 'wexd01' "$out/gw-$name.out" | sort -u | wc -l) of 1"
    hstop "$root"
    cp "$SCR/$root/eidnara/context/store.db" "$out/.db"; for side in -wal -shm; do rm -f "$out/.db$side"; [ -f "$SCR/$root/eidnara/context/store.db$side" ] && cp "$SCR/$root/eidnara/context/store.db$side" "$out/.db$side"; done
    echo "notes of the neighbour's session $session in the store: $(sqlite3 "$out/.db" "select count(*) from notes where session_id = '$session' and content like '%wexe%'") of 2"
    echo "command ledger rows under $session: $(sqlite3 "$out/.db" "select count(*) from facade_mutation_ledger where identity_scope = '$session'")"
    rm -f "$out"/.db*
  } > "$out/$name.txt" 2>&1
  rm -rf "$SCR/$root"; cat "$out/$name.txt"
}
life deleted yes main1
life standing no main1
life unused yes cross9
life restarted restart main1
