#!/bin/sh
# Seat h403: the program that runs OpenCode once a prompt. N runs of `opencode run --format json "<text>"`, each a
# server and a session of its own. The supplier answers a turn after TURNMS ms and an extraction after EXMS ms. Then
# a server is started, one session is made in it and left for WAIT s, and the product's status is read.
#   S=<scratch> RUNS=<dir> [N=6] [EXMS=4000] [TURNMS=0] [WAIT=40] outside/h403-ergonomics/oc-oneshot.sh <base-port> [name-suffix]
set -u
port=$1
C=oc-oneshot${2:-}
export C
here=outside/h403-ergonomics
out=$RUNS/$C
N=${N:-6}
EXMS=${EXMS:-4000}
WAIT=${WAIT:-40}
$here/up.sh opencode "$C" "$port" || exit 1
D=unused
. $here/lib.sh
W=$(jq -r .workdir "$out/where.json")
ocport=$(jq -r .ocPort "$out/where.json")
O=http://127.0.0.1:$ocport
ctl ".hold={capture_extraction:{ms:$EXMS,times:100000}, harness_turn:{ms:${TURNMS:-0},times:100000}}"
note "cell $C up; $N runs of opencode run; a turn is answered after ${TURNMS:-0} ms, an extraction after $EXMS ms"
i=0
while [ $i -lt "$N" ]; do
    i=$((i + 1))
    t0=$(date +%s%3N)
    $CLEAN sh "$out/launch.sh" run --format json "Standing rule $i: Keep every file of kind zq$i out of the repository." > "$out/run$i.out" 2> "$out/run$i.err"
    code=$?
    t1=$(date +%s%3N)
    note "run $i: exit $code after $((t1 - t0)) ms; lines of its output by type: $(jq -r '.type' "$out/run$i.out" 2> /dev/null | sort | uniq -c | tr '\n' ' '); bytes on stderr: $(wc -c < "$out/run$i.err"); extraction requests at the supplier so far: $(jq -c 'select(.purpose=="capture_extraction" and .outcome!="arrived") | .outcome' "$out/meter.jsonl" | sort | uniq -c | tr '\n' ' ')"
    sleep 0.5
done
stage /sessions > "$out/sessions-runs.json"
sids=$(jq -r 'map("sid=" + .) | join("&")' "$out/sessions-runs.json")
stage "/read?label=runs&$sids" > /dev/null
note "behind the $N runs: the daemon's capture status: $(jq -c '[.sessions[] | .captureStatus] | last' "$out/ledger-runs.json" | cut -c1-300); OpenCode's books: $($CLEAN sh "$out/launch.sh" session list --format json 2> /dev/null | sed 's/\x1b\[[0-9;]*[A-Za-z]//g' | jq -c '[.[] | .title] | group_by(.) | map([.[0], length])' 2> /dev/null)"
($CLEAN sh "$out/launch.sh" serve --port "$ocport" >> "$out/serve.out" 2>&1 &
echo $! > "$out/harness-serve.pid")
k=0
while [ $k -lt 120 ] && ! curl -s --max-time 2 "$O/session?directory=$W" > /dev/null 2>&1; do sleep 0.25; k=$((k + 1)); done
SID=$(curl -s --max-time 20 -X POST -H 'content-type: application/json' -d '{}' "$O/session?directory=$W" | jq -r .id)
note "a server started and a session made in it ($SID), left for $WAIT s"
sleep "$WAIT"
code=$(curl -s --max-time 60 -o "$out/status-stay.txt" -w '%{http_code}' -X POST -H 'content-type: application/json' -d '{"command":"eidnara-status","arguments":""}' "$O/session/$SID/command?directory=$W")
note "/eidnara-status in that session: HTTP $code; $(grep -E 'Memories:|Memory:\*\*|wait' "$out/status-stay.txt" | tr '\n' '|' | cut -c1-700) $(grep -A3 'Model calls' "$out/status-stay.txt" | tr '\n' '|' | cut -c1-500)"
stage /sessions > "$out/sessions-later.json"
sids2=$(jq -r 'map("sid=" + .) | join("&")' "$out/sessions-later.json")
stage "/read?label=later&$sids2" > /dev/null
meter > "$out/meter.tsv"
note "extraction requests at the supplier in all: $(jq -c 'select(.purpose=="capture_extraction" and .outcome!="arrived") | .outcome' "$out/meter.jsonl" | sort | uniq -c | tr '\n' ' '); distinct request bodies among them: $(jq -r 'select(.purpose=="capture_extraction" and .outcome!="arrived") | .bodySha' "$out/meter.jsonl" | sort -u | wc -l); stated input tokens of all: $(jq -s '[.[] | select(.purpose=="capture_extraction" and .outcome!="arrived") | .statedInput] | add' "$out/meter.jsonl"); OpenCode's books at the end: $(curl -s --max-time 20 "$O/session" | jq -c '[.[] | .title] | group_by(.) | map([.[0], length])')"
kill "$(cat "$out/harness-serve.pid")" 2> /dev/null
sleep 2
$here/down.sh "$C" >> "$out/timeline.txt" 2>&1
