#!/bin/bash
# asksnap.sh <snapshot> <label> <dir> <unmapped id> <run>: the fifty questions, asked of a copy of the snapshot so that
# no question touches the root under test. A daemon of the same build is started on the copy, asked, and stopped.
# The answers stand in <snapshot>/answers-<label>.<run>/, each road's times beside its answers:
#   gateway-v1-sam.jsonl, gateway-v2-pat.jsonl   fifty Finds each with their Reads, mapped binding, three passes
#   gateway-v2-unmapped.jsonl                    the same fifty under the unmapped workspace id
#   gateway-v2-bound.jsonl                       the same fifty, mapped, with --scan-bound H287_BOUND (default 64)
#   pi-notes.jsonl, pi-kernel-read.jsonl, pi-status.jsonl   the plugin's wire, asked as Pi asks
#   pi-search.json, pi-block.txt, pi-m0.txt      fifty searches of the Pi plugin in a session of its own, the system
#                                                prompt and the first message of its last request
#   oc-search.json                               fifty searches of the OpenCode plugin (only with H287_OC=1)
#   gateway-tools.jsonl                          the fifty through the gateway's tool mode (only with H287_TOOLS=1)
#   status.json                                  the daemon's and the search projection's status
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
name="$1"; label="$2"; dir="$3"; unmapped="$4"; run="$5"; snap="$SCR/snap/$name"; out="$snap/answers-$label.$run"
q="q-$name-$label-$run"; queries="$SCR/fx/queries50.json"
export H287_PIDAY="$TOOLS/piday-extract.ts"
rm -rf "$SCR/$q" "$out"; mkdir -p "$out"
cp -a "$snap/root" "$SCR/$q"
# H287_START_ARGS: the payload of another build of the same wire, started on the copy (a prototype under test)
host "$q" start ${H287_START_ARGS:-} < /dev/null > "$out/start.json" 2>"$out/start.err" || echo "asksnap: no start: $(cat "$out/start.json" "$out/start.err" | cut -c1-300)" >&2
bind() { jq -cn --arg w "$1" --arg p "$2" --argjson v "$3" --arg d "$4" '{versions:$v,workspace:$w,principal:$p,host_session:"census",sources:["memory"],operations:["find","read"]} + (if $d != "" then {directory:$d,existing_project:true} else {} end)'; }
ask() { local file="$1" bindjson="$2"; shift 2; HOME="${H287_HOME:-$SCR/home}" XDG_CONFIG_HOME="${H287_HOME:-$SCR/home}/.config" XDG_DATA_HOME="$SCR/$q" bun "$TOOLS/ask.ts" "$EHOST" "$bindjson" "$queries" "$out/$file.times.tsv" "$@" > "$out/$file.jsonl" 2>>"$out/ask.err"; }
wire() { local from to; from="$(date +%s%N)"; ( cd "$H287_REPO" && HOME="${H287_HOME:-$SCR/home}" bun "$TOOLS/wire.ts" "$SCR/$q/eidnara/run/connection.json" "$dir" pi "$1" "$2" ) 2>>"$out/wire.err"; to="$(date +%s%N)"; printf '%s\t%s\t%s\n' "$1" "$(printf '%s' "$2" | cut -c1-40)" "$(( (to - from) / 1000000 ))" >> "$out/wire.times.tsv"; }
if [ -f "$SCR/$q/search-admission/runtime-manifest.json" ]; then
  for i in $(seq 1 90); do
    st="$( (cd "$dir" && host "$q" search status) 2>/dev/null | jq -r '[.admission.state, .record.state, (.progress.lag_commits|tostring)] | join(" ")' 2>/dev/null)"
    [ "$st" = "admitted current 0" ] && break; sleep 1
  done
  echo "search: $st after ${i}s" > "$out/search-wait.txt"
fi
# a Find right behind a start can answer unavailable until the store is read: one warm-up, not recorded, and a wait
# of H287_WAIT seconds (2 by default; a large store takes longer to open)
H287_PASSES=1 ask warm "$(bind "$label" warm '[1]' "$dir")"; rm -f "$out"/warm.*; sleep "${H287_WAIT:-2}"
ask gateway-v1-sam "$(bind "$label" sam '[1]' "$dir")"
ask gateway-v2-pat "$(bind "$label" pat '[1,2]' "$dir")"
ask gateway-v2-unmapped "$(bind "$unmapped" pat '[1,2]' "")"
ask gateway-v2-bound "$(bind "$label" pat '[1,2]' "$dir")" --scan-bound "${H287_BOUND:-64}"
# the gateway's tool mode, the fifty as memory_find and memory_read calls of a version 2 mapped binding (H287_TOOLS=1)
if [ "${H287_TOOLS:-0}" = 1 ]; then
  HOME="${H287_HOME:-$SCR/home}" XDG_CONFIG_HOME="${H287_HOME:-$SCR/home}/.config" XDG_DATA_HOME="$SCR/$q" bun "$TOOLS/asktools.ts" "$EHOST" "$(bind "$label" pat '[1,2]' "$dir" | jq -c '. + {request_id:"launch"}')" "$queries" "$out/gateway-tools.times.tsv" > "$out/gateway-tools.jsonl" 2>>"$out/ask.err"
fi
for s in "$label-day-1" "$label-day-2" standup late gone; do
  wire "$s" '{"name":"eidnara_note","arguments":{"action":"read"}}' >> "$out/pi-notes.jsonl"
  wire "$s" '{"method":"session.status"}' >> "$out/pi-status.jsonl"
done
wire "$label-day-1" "$(jq -cn --arg d "$dir" '{method:"kernel.read",project_root:$d,surface:"explicit_search"}')" | jq -c 'del(..|.known_as_of?) | .rows[]?' > "$out/pi-kernel-read.jsonl"
jq -c '{receive_count: .pass_trace.receive_count, reject_count: .pass_trace.reject_count, history_segment_count, ok}' "$out/pi-status.jsonl" > "$out/pi-status-counts.jsonl" 2>/dev/null
( cd "$dir" && host "$q" status; host "$q" search status ) > "$out/status.json" 2>&1
# the plugins themselves, last: their own sessions write rows into the copy
jq '[.[] | {tool:"eidnara_search",args:{query:.}}] + [{say:"What do you know about this project?"}]' "$queries" > "$out/pi-steps.json"
( cd "$H287_REPO" && HOME="${H287_HOME:-$SCR/home}" XDG_DATA_HOME="$out/pi-data" timeout 600 bun "$H287_PIDAY" "$SCR/$q/eidnara/run/connection.json" "$dir" "$out/pi" census-ask "$out/pi-steps.json" > "$out/pi.log" 2>&1 )
jq '[.[] | select(.tool) | {query:.args.query, result}]' "$out/pi/census-ask.out.json" > "$out/pi-search.json" 2>/dev/null
jq -r '.systemPrompt // ""' "$out/pi/census-ask.last-request.json" > "$out/pi-block.txt" 2>/dev/null
jq -r '.messages[0].content[0].text // ""' "$out/pi/census-ask.last-request.json" > "$out/pi-m0.txt" 2>/dev/null
cp "$out/pi/census-ask.times.tsv" "$out/pi-search.times.tsv" 2>/dev/null
if [ "${H287_OC:-0}" = 1 ]; then
  jq '[.[] | {tool:"eidnara_search",args:{query:.}}]' "$queries" > "$out/oc-steps.json"
  ( cd "$H287_REPO" && HOME="${H287_HOME:-$SCR/home}" timeout 900 bun "$TOOLS/ocday.ts" "$SCR/$q/eidnara/run/connection.json" "$dir" "$out/oc" census-ask-oc "$out/oc-steps.json" > "$out/oc.log" 2>&1 )
  jq '[.[] | select(.tool) | {query:.args.query, result}]' "$out/oc/census-ask-oc.out.json" > "$out/oc-search.json" 2>/dev/null
  cp "$out/oc/census-ask-oc.times.tsv" "$out/oc-search.times.tsv" 2>/dev/null
fi
# where a search projection stands: how far its embedding jobs are at the end of the asking
for sdb in "$SCR/$q"/search-families/*/search/search.sqlite; do [ -f "$sdb" ] && sqlite3 "file:$sdb?mode=ro" "select state, count(*) from embedding_jobs group by state; select 'vectors', count(*) from occurrence_vectors" > "$out/embedding-jobs.txt" 2>&1; done
host "$q" stop > "$out/stop.json" 2>&1
rm -rf "$SCR/$q" "$out/pi-data" "$out/pi/sessions" "$out/pi/config" "$out/oc/data" "$out/oc/cache" "$out/oc/config"
echo "$name/$label.$run: $(cat "$out"/gateway-*.jsonl | wc -l) gateway lines, $(wc -l < "$out/pi-kernel-read.jsonl") rows listed, $(jq length "$out/pi-search.json" 2>/dev/null) pi searches"
