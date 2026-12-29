#!/bin/bash
# asksnap.sh <name> <label> <dir> <unmapped id>: the questions, asked of a copy of the snapshot so that no question
# touches the root under test. A daemon of the same build is started on the copy, asked, and stopped.
#   gateway-v1-sam.jsonl, gateway-v2-pat.jsonl   fifteen Finds each with their Reads, mapped binding (30 questions)
#   gateway-v2-unmapped.jsonl                     the same fifteen under the unmapped workspace id
#   pi-notes.jsonl, pi-kernel-read.jsonl, pi-status.jsonl   the plugin's wire, asked as Pi asks: notes and status of each
#                                                 session, and the first page of the workspace's rows
#   pi-search.json, pi-block.txt, pi-m0.txt       fifteen searches of the Pi plugin in a session of its own, the system
#                                                 prompt and the first message of its last request
#   status.json                                   the daemon's and the search projection's status
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
name="$1"; label="$2"; dir="$3"; unmapped="$4"; snap="$SCR/snap/$name"; out="$snap/answers-$label"
rm -rf "$SCR/q" "$out"; mkdir -p "$out"
cp -a "$snap/root" "$SCR/q"
host q start < /dev/null > "$out/start.json" 2>"$out/start.err" || echo "asksnap: no start: $(cat "$out/start.json" "$out/start.err" | cut -c1-300)" >&2
bind() { jq -cn --arg w "$1" --arg p "$2" --argjson v "$3" --arg d "$4" '{versions:$v,workspace:$w,principal:$p,host_session:"census",sources:["memory"],operations:["find","read"]} + (if $d != "" then {directory:$d,existing_project:true} else {} end)'; }
ask() { HOME="${H265_HOME:-$SCR/home}" XDG_CONFIG_HOME="${H265_HOME:-$SCR/home}/.config" XDG_DATA_HOME="$SCR/q" bun "$TOOLS/ask.ts" "$EHOST" "$1" "$SCR/fx/queries.json"; }
wire() { ( cd "$H265_REPO" && HOME="${H265_HOME:-$SCR/home}" bun "$TOOLS/wire.ts" "$SCR/q/eidnara/run/connection.json" "$dir" pi "$1" "$2" ) 2>>"$out/wire.err"; }
# under a root that has search admitted, wait until the embedding lane is up and the projection is current
if [ -f "$SCR/q/search-admission/runtime-manifest.json" ]; then
  for i in $(seq 1 90); do
    st="$( (cd "$dir" && host q search status) 2>/dev/null | jq -r '[.admission.state, .record.state, (.progress.lag_commits|tostring)] | join(" ")' 2>/dev/null)"
    [ "$st" = "admitted current 0" ] && break; sleep 1
  done
  echo "search: $st after ${i}s" > "$out/search-wait.txt"
fi
# a Find right behind a start can answer unavailable until the store is read: one warm-up, not recorded
ask "$(bind "$label" warm '[1]' "$dir")" > /dev/null 2>&1; sleep 2
ask "$(bind "$label" sam '[1]' "$dir")" > "$out/gateway-v1-sam.jsonl"
ask "$(bind "$label" pat '[1,2]' "$dir")" > "$out/gateway-v2-pat.jsonl"
ask "$(bind "$unmapped" pat '[1,2]' "")" > "$out/gateway-v2-unmapped.jsonl"
for s in "$label-day-1" "$label-day-2" standup; do
  wire "$s" '{"name":"eidnara_note","arguments":{"action":"read"}}' >> "$out/pi-notes.jsonl"
  wire "$s" '{"method":"session.status"}' >> "$out/pi-status.jsonl"
done
wire "$label-day-1" "$(jq -cn --arg d "$dir" '{method:"kernel.read",project_root:$d,surface:"explicit_search"}')" | jq -c 'del(..|.known_as_of?) | .rows[]?' > "$out/pi-kernel-read.jsonl"
jq -c '{receive_count: .pass_trace.receive_count, reject_count: .pass_trace.reject_count, history_segment_count, ok}' "$out/pi-status.jsonl" > "$out/pi-status-counts.jsonl" 2>/dev/null
( cd "$dir" && host q status; host q search status ) > "$out/status.json" 2>&1
# the Pi plugin itself, last: its own session writes rows into the copy
jq '[.[] | {tool:"eidnara_search",args:{query:.}}] + [{say:"What do you know about this project?"}]' "$SCR/fx/queries.json" > "$out/pi-steps.json"
( cd "$H265_REPO" && HOME="${H265_HOME:-$SCR/home}" XDG_DATA_HOME="$out/pi-data" timeout 300 bun "${H265_PIDAY:-$TOOLS/piday.ts}" "$SCR/q/eidnara/run/connection.json" "$dir" "$out/pi" census-ask "$out/pi-steps.json" > "$out/pi.log" 2>&1 )
jq '[.[] | select(.tool) | {query:.args.query, result}]' "$out/pi/census-ask.out.json" > "$out/pi-search.json" 2>/dev/null
jq -r '.systemPrompt // ""' "$out/pi/census-ask.last-request.json" > "$out/pi-block.txt" 2>/dev/null
jq -r '.messages[0].content[0].text // ""' "$out/pi/census-ask.last-request.json" > "$out/pi-m0.txt" 2>/dev/null
host q stop > "$out/stop.json" 2>&1
rm -rf "$SCR/q" "$out/pi-data" "$out/pi/sessions" "$out/pi/config"
echo "$name/$label: $(cat "$out"/gateway-*.jsonl | wc -l) gateway lines, $(wc -l < "$out/pi-kernel-read.jsonl") rows listed"
