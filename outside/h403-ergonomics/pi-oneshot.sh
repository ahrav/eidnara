#!/bin/sh
# Seat h403: the program that runs Pi once a prompt. N runs of `pi --mode rpc`, each a session of its own: one
# prompt, the wait for `agent_settled`, the last answer read, the input closed (the orderly end that Pi's RPC
# document names), the wait for the exit. The supplier answers a turn at once and an extraction after EXMS ms.
# Then one session is opened and left open for WAIT s, and the product's status is read.
#   S=<scratch> RUNS=<dir> [N=8] [EXMS=4000] [TURNMS=0] [WAIT=40] [WAITCLEAR=1] outside/h403-ergonomics/pi-oneshot.sh <base-port> [name-suffix]
set -u
port=$1
C=pi-oneshot${2:-}
export C
here=outside/h403-ergonomics
out=$RUNS/$C
N=${N:-8}
EXMS=${EXMS:-4000}
WAIT=${WAIT:-40}
$here/up.sh pi "$C" "$port" || exit 1
D=http://127.0.0.1:$((port + 10))
. $here/lib.sh
ctl ".hold={capture_extraction:{ms:$EXMS,times:100000}, harness_turn:{ms:${TURNMS:-0},times:100000}}"
note "cell $C up; $N runs; an extraction is answered after $EXMS ms"
i=0
while [ $i -lt "$N" ]; do
    i=$((i + 1))
    p=$((port + 10 + i))
    D=http://127.0.0.1:$p
    ($CLEAN bun $here/rpc-door.ts --launch "$out/launch.sh" --out "$out" --port "$p" --name "run$i" -- --mode rpc > "$out/door-run$i.out" 2>&1 &
    echo $! > "$out/harness-door-run$i.pid")
    k=0
    while [ $k -lt 80 ] && ! grep -q "DOOR READY" "$out/door-run$i.out" 2>/dev/null; do sleep 0.25; k=$((k + 1)); done
    waitrec "type=extension_ui_request" 30000 > /dev/null
    a=$(recs)
    send "{\"type\":\"prompt\",\"message\":\"Standing rule $i: Keep every file of kind zq$i out of the repository.\"}" > /dev/null
    waitrec "type=agent_settled&after=$a" 60000 > /dev/null
    send '{"type":"get_last_assistant_text"}' > /dev/null
    waitrec "type=response&command=get_last_assistant_text&after=$a" 10000 > /dev/null
    if [ -n "${WAITCLEAR:-}" ]; then
        # The client that waits (for the seat's prototype of a status): as long as the last status of the key
        # `eidnara-capture` says that a request is at the model, it does not close the input; at most 30 s.
        inflight() { jq -r 'select(.dir=="out" and .rec.method=="setStatus" and .rec.statusKey=="eidnara-capture") | (.rec.statusText // "")' "$out/run$i.jsonl" | tail -1 | grep -q reading; }
        sleep 0.3
        w=0
        while [ $w -lt 100 ]; do
            if inflight; then
                sleep 0.3
                w=$((w + 1))
            else
                sleep 0.5
                inflight || break
            fi
        done
    fi
    curl -s -X POST "$D/eof" > /dev/null
    waitrec "dir=exit" 60000 > "$out/exit-run$i.json"
    note "run $i: prompt to exit $(jq -r 'select(.dir=="in" and .rec.type=="prompt") | .at' "$out/run$i.jsonl" | cut -c12-23) to $(jq -r .at "$out/exit-run$i.json" | cut -c12-23), exit $(jq -c .rec "$out/exit-run$i.json"); what the run told the program beside its turn: $(jq -c 'select(.dir=="out" and .rec.type=="extension_ui_request" and .rec.method=="notify") | .rec.message' "$out/run$i.jsonl" | cut -c1-300 | tr '\n' ' '); stderr lines: $(jq -c 'select(.dir=="err")' "$out/run$i.jsonl" | wc -l); extraction requests at the supplier so far: $(jq -c 'select(.purpose=="capture_extraction" and .outcome!="arrived") | .outcome' "$out/meter.jsonl" | sort | uniq -c | tr '\n' ' ')"
    curl -s -X POST "$D/quit" > /dev/null
    sleep 0.5
done
stage /sessions > "$out/sessions-runs.json"
sids=$(jq -r 'map("sid=" + .) | join("&")' "$out/sessions-runs.json")
stage "/read?label=runs&$sids" > /dev/null
note "behind the $N runs: capture status of the last session: $(jq -c '[.sessions[] | .captureStatus] | last' "$out/ledger-runs.json" | cut -c1-600)"
# The session that stays open.
p=$((port + 10 + N + 1))
D=http://127.0.0.1:$p
($CLEAN bun $here/rpc-door.ts --launch "$out/launch.sh" --out "$out" --port "$p" --name stay -- --mode rpc > "$out/door-stay.out" 2>&1 &
echo $! > "$out/harness-door-stay.pid")
k=0
while [ $k -lt 80 ] && ! grep -q "DOOR READY" "$out/door-stay.out" 2>/dev/null; do sleep 0.25; k=$((k + 1)); done
waitrec "type=extension_ui_request" 30000 > /dev/null
note "a session opened and left open for $WAIT s"
sleep "$WAIT"
a=$(recs)
send '{"type":"prompt","message":"/eidnara-status"}' > /dev/null
waitrec "type=extension_ui_request&method=notify&has=Eidnara%20Status&after=$a" 20000 | jq -r '.rec.message' > "$out/status-stay.txt"
note "/eidnara-status in the open session: $(grep -E 'Memories:|Memory:\*\*|wait' "$out/status-stay.txt" | tr '\n' '|' | cut -c1-700) $(grep -A3 'Model calls' "$out/status-stay.txt" | tr '\n' '|' | cut -c1-500)"
stage /sessions > "$out/sessions-later.json"
sids2=$(jq -r 'map("sid=" + .) | join("&")' "$out/sessions-later.json")
stage "/read?label=later&$sids2" > /dev/null
meter > "$out/meter.tsv"
note "extraction requests at the supplier in all: $(jq -c 'select(.purpose=="capture_extraction" and .outcome!="arrived") | .outcome' "$out/meter.jsonl" | sort | uniq -c | tr '\n' ' '); distinct request bodies among them: $(jq -r 'select(.purpose=="capture_extraction" and .outcome!="arrived") | .bodySha' "$out/meter.jsonl" | sort -u | wc -l); stated input tokens of all: $(jq -s '[.[] | select(.purpose=="capture_extraction" and .outcome!="arrived") | .statedInput] | add' "$out/meter.jsonl")"
curl -s -X POST "$D/eof" > /dev/null
sleep 2
curl -s -X POST "$D/quit" > /dev/null
$here/down.sh "$C" >> "$out/timeline.txt" 2>&1
