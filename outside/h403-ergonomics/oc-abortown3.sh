#!/bin/sh
# Seat h403: the harness's own cancel, sent three times to the session that the product makes for its extraction in
# OpenCode. A watcher asks the server for its sessions four times a second and sends `POST /session/<id>/abort` to
# each one titled `eidnara-memory-capture` while the file `aborting` stands. Three turns with the watcher on, then
# two with it off, and the product's own word on what waits.
#   S=<scratch> RUNS=<dir> [ROUNDS=3] [HOLD=10000] [KEEP=1] outside/h403-ergonomics/oc-abortown3.sh <base-port> [name-suffix]
# With NOWATCH=1 and LIMIT=<ms> no cancel is sent: the person's own limit on a request (OpenCode's
# `provider.<id>.options.timeout`) ends each held extraction, and the rest of the cell is the same. ROUNDWAIT is the
# wait in seconds behind each of the first turns (20). With WATCHDELETE=1 the watcher sends `DELETE /session/<id>`
# in place of the abort.
set -u
port=$1
C=oc-abortown3${2:-}
export C
here=outside/h403-ergonomics
out=$RUNS/$C
ROUNDS=${ROUNDS:-3}
$here/up.sh opencode "$C" "$port" || exit 1
D=unused
. $here/lib.sh
W=$(jq -r .workdir "$out/where.json")
ocport=$(jq -r .ocPort "$out/where.json")
O=http://127.0.0.1:$ocport
MODEL=us.anthropic.claude-haiku-4-5-20251001-v1:0
# With LIMIT set, the person's own limit on a request stands in OpenCode's configuration before the server starts.
# With CHUNK set, the person's limit on the wait between two pieces of a streamed answer stands there as well
# (`provider.<id>.options.chunkTimeout`), and with STALL=1 the supplier writes half of each extraction's answer and
# then holds it, where it otherwise holds the whole answer.
if [ -n "${CHUNK:-}" ]; then
    confdir=$(sed -n "s/^export OPENCODE_CONFIG_DIR='\(.*\)'$/\1/p" "$out/launch.sh")
    jq --argjson ms "$CHUNK" '.provider["amazon-bedrock"].options.chunkTimeout=$ms' "$confdir/opencode.json" > "$out/opencode.new" && cp "$out/opencode.new" "$confdir/opencode.json"
fi
if [ -n "${LIMIT:-}" ]; then
    confdir=$(sed -n "s/^export OPENCODE_CONFIG_DIR='\(.*\)'$/\1/p" "$out/launch.sh")
    jq --argjson ms "$LIMIT" '.provider["amazon-bedrock"].options.timeout=$ms' "$confdir/opencode.json" > "$out/opencode.new" && cp "$out/opencode.new" "$confdir/opencode.json"
fi
($CLEAN sh "$out/launch.sh" serve --port "$ocport" >> "$out/serve.out" 2>&1 &
echo $! > "$out/harness-serve.pid")
k=0
while [ $k -lt 120 ] && ! curl -s --max-time 2 "$O/session?directory=$W" > /dev/null 2>&1; do sleep 0.25; k=$((k + 1)); done
(curl -s -N --max-time 900 "$O/global/event" >> "$out/global-event.sse" 2>&1 &
echo $! > "$out/harness-sse.pid")
SID=$(curl -s --max-time 20 -X POST -H 'content-type: application/json' -d '{}' "$O/session?directory=$W" | jq -r .id)
turn() {
    jq -n --arg t "$1" --arg m "$MODEL" '{model:{providerID:"amazon-bedrock",modelID:$m},parts:[{type:"text",text:$t}]}' > "$out/msg.json"
    curl -s --max-time 180 -o "$out/last-answer.json" -w '%{http_code}' -X POST -H 'content-type: application/json' -d @"$out/msg.json" "$O/session/$SID/message?directory=$W" > "$out/last-code.txt"
}
capture_status() {
    stage /sessions > "$out/sessions-now.json"
    stage "/read?label=$1&$(jq -r 'map("sid=" + .) | join("&")' "$out/sessions-now.json")" > /dev/null
    jq -c '[.sessions[] | .captureStatus] | first' "$out/ledger-$1.json"
}
status() {
    code=$(curl -s --max-time 60 -o "$out/status-$1.txt" -w '%{http_code}' -X POST -H 'content-type: application/json' -d '{"command":"eidnara-status","arguments":""}' "$O/session/$SID/command?directory=$W")
    note "/eidnara-status ($1): HTTP $code; its lines on memory and on model calls: $(grep -E 'Memor|wait|given up|Model calls|Reading of|Answers among|Not counted' "$out/status-$1.txt" | tr '\n' '|' | cut -c1-1400)"
}
note "cell $C up; opencode serve; session $SID; every extraction is held ${HOLD:-10000} ms at the supplier; the watcher is ${NOWATCH:+off}${NOWATCH:-on}; the configured limit of a request: ${LIMIT:-none}"
if [ -n "${STALL:-}" ]; then ctl ".stallMidStream={capture_extraction:{ms:${HOLD:-10000},times:100000}}"; else ctl ".hold={capture_extraction:{ms:${HOLD:-10000},times:100000}}"; fi
[ -z "${NOWATCH:-}" ] && touch "$out/aborting"
(
    while [ -f "$out/aborting" ]; do
        curl -s --max-time 5 "$O/session" | jq -r '.[] | select(.title=="eidnara-memory-capture") | .id + " " + .directory' 2> /dev/null | while read -r id dir; do
            grep -q "$id" "$out/aborted.txt" 2> /dev/null && continue
            echo "$id" >> "$out/aborted.txt"
            sleep 1
            if [ -n "${WATCHDELETE:-}" ]; then
                note "DELETE /session/$id: $(curl -s --max-time 10 -w ' HTTP %{http_code}' -X DELETE "$O/session/$id?directory=$dir")"
                continue
            fi
            note "POST /session/$id/abort: $(curl -s --max-time 10 -w ' HTTP %{http_code}' -X POST "$O/session/$id/abort?directory=$dir")"
        done
        sleep 0.25
    done
) &
r=0
while [ $r -lt "$ROUNDS" ]; do
    r=$((r + 1))
    turn "Standing rule $r: Keep every file of kind zq$r out of the repository."
    note "turn $r answered: HTTP $(cat "$out/last-code.txt")"
    sleep "${ROUNDWAIT:-20}"
    note "${ROUNDWAIT:-20} s behind turn $r: extraction requests at the supplier: $(jq -c 'select(.purpose=="capture_extraction" and .outcome!="arrived") | .outcome' "$out/meter.jsonl" | sort | uniq -c | tr '\n' ' '); the daemon's capture status: $(capture_status "round$r")"
done
rm -f "$out/aborting"
ctl ".hold={} | .stallMidStream={}"
note "the watcher is off and the supplier answers at once"
for r in 4 5; do
    turn "Standing rule $r: Keep every file of kind zq$r out of the repository."
    note "turn $r answered: HTTP $(cat "$out/last-code.txt")"
    sleep 20
    note "20 s behind turn $r: extraction requests: $(jq -c 'select(.purpose=="capture_extraction" and .outcome!="arrived") | .outcome' "$out/meter.jsonl" | sort | uniq -c | tr '\n' ' '); the daemon's capture status: $(capture_status "round$r")"
done
# The store's own rows of the queue, read beside the running daemon (read-only): what it recorded for each message.
for db in $(find "$(jq -r .dataRoot "$out/where.json")" -name store.db); do sqlite3 -readonly "$db" "select rowid, role, attempts, failures, coalesce(last_error,'-'), paused_until_ms, (commit_seq is not null) as stored, coalesce(abandoned_at_ms,'-') from memory_capture_jobs order by rowid" >> "$out/store-jobs.txt" 2>> "$out/store-jobs.err"; done
note "the store's queue rows (rowid|role|attempts|failures|last_error|paused_until_ms|stored|abandoned), read at $(date -u +%s)000 ms: $(tr '\n' ' ' < "$out/store-jobs.txt")"
status later
meter > "$out/meter.tsv"
note "toasts on /global/event: $(grep -o '"type":"tui.toast.show".\{0,300\}' "$out/global-event.sse" | cut -c1-330 | tr '\n' ' ')"
note "the daemon's log on capture: $(stage /hostlog | grep -i 'capture' | cut -c1-200 | sort | uniq -c | tr '\n' ';' | cut -c1-1500)"
note "cell ends"
[ -n "${KEEP:-}" ] && exit 0 # left standing for a reading by hand; down.sh ends it
kill "$(cat "$out/harness-serve.pid")" 2> /dev/null
kill "$(cat "$out/harness-sse.pid")" 2> /dev/null
sleep 2
$here/down.sh "$C" >> "$out/timeline.txt" 2>&1
