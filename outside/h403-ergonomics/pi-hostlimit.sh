#!/bin/sh
# Seat h403: the person's own limit on a request, set in Pi's settings (`retry.provider.timeoutMs` and
# `httpIdleTimeoutMs`, both LIMIT ms, with Pi's own retry off), and what it bounds: the person's turn (the control),
# the extraction, `/eidnara-aug`'s researcher and a fold's summary, each held at the supplier for far longer.
#   S=<scratch> RUNS=<dir> [LIMIT=5000] outside/h403-ergonomics/pi-hostlimit.sh <base-port> [name-suffix]
set -u
port=$1
C=pi-hostlimit${2:-}
export C
here=outside/h403-ergonomics
out=$RUNS/$C
LIMIT=${LIMIT:-5000}
$here/up.sh pi "$C" "$port" || exit 1
D=http://127.0.0.1:$((port + 10))
. $here/lib.sh
agentdir=$(sed -n "s/^export PI_CODING_AGENT_DIR='\(.*\)'$/\1/p" "$out/launch.sh")
jq --argjson ms "$LIMIT" '.httpIdleTimeoutMs=$ms | .retry={enabled:false, provider:{timeoutMs:$ms, maxRetries:0}}' "$agentdir/settings.json" > "$out/settings.new" && cp "$out/settings.new" "$agentdir/settings.json"
note "Pi's settings, the lines of the limit: $(jq -c '{httpIdleTimeoutMs, retry}' "$agentdir/settings.json")"
($CLEAN bun $here/rpc-door.ts --launch "$out/launch.sh" --out "$out" --port $((port + 10)) --name rpc -- --mode rpc > "$out/door-rpc.out" 2>&1 &
echo $! > "$out/harness-door-rpc.pid")
k=0
while [ $k -lt 80 ] && ! grep -q "DOOR READY" "$out/door-rpc.out" 2>/dev/null; do sleep 0.25; k=$((k + 1)); done
waitrec "type=extension_ui_request" 30000 > /dev/null
turn() { # turn <text> [seconds]
    a=$(recs)
    jq -cn --arg m "$1" '{type:"prompt",message:$m}' > "$out/cmd.json"
    send "$(cat "$out/cmd.json")" > /dev/null
    waitrec "type=agent_settled&after=$a" $((${2:-90} * 1000)) > /dev/null || note "NOT SETTLED: $1"
}
last() { # the supplier's last word on a purpose
    jq -c "select(.purpose==\"$1\" and .outcome!=\"arrived\") | [.seq, .door, .outcome, .ms, .callerGoneMs]" "$out/meter.jsonl" | tail -1
}
BALLAST=$(printf 'ballast words %.0s' $(seq 1 400))
note "cell $C up; the limit is $LIMIT ms"
# 1. The control: the person's own turn, held 20 s.
ctl '.hold={harness_turn:{ms:20000,times:1}}'
a=$(recs)
turn "a turn that the supplier holds for 20 s." 60
note "control, the person's turn held 20 s: the supplier $(last harness_turn); the stream said $(jq -c "select(.n>$a and .dir==\"out\" and .rec.type==\"message_end\" and .rec.message.role==\"assistant\") | [.rec.message.stopReason, .rec.message.errorMessage]" "$out/rpc.jsonl" | tr '\n' ' ' | cut -c1-400)"
# 2. The extraction, held 60 s.
ctl '.hold={capture_extraction:{ms:60000,times:1}}'
turn "Standing rule 1: Keep every temporary file out of the repository."
waitmeter capture_extraction arrived 1 60 >> "$out/timeline.txt"
sleep 66
note "the extraction held 60 s: the supplier $(last capture_extraction)"
# 3. The researcher, held 60 s (the product's own limit is 30 s).
ctl '.hold={context_researcher:{ms:60000,times:5}}'
a=$(recs)
jq -cn '{type:"prompt",message:"/eidnara-aug Which prefix do temporary files take here?"}' > "$out/cmd.json"
send "$(cat "$out/cmd.json")" > /dev/null
waitmeter context_researcher arrived 1 60 >> "$out/timeline.txt"
waitrec "type=agent_settled&after=$a" 70000 > /dev/null
note "the researcher held 60 s: the supplier $(last context_researcher); the stream said $(jq -c "select(.n>$a and .dir==\"out\" and .rec.method==\"notify\") | .rec.message" "$out/rpc.jsonl" | tr '\n' ' ' | cut -c1-300)"
# 4. A fold's summary, held 60 s, made by the daemon's own Pi.
ctl '.hold={}'
for n in 2 3 4 5 6 7; do turn "filler turn $n: $BALLAST"; done
ctl ".harnessTurnInputTokens=27000"
turn "the turn that fills the window: $BALLAST"
ctl ".harnessTurnInputTokens=500 | .hold={history_summarizer_fold:{ms:60000,times:1}}"
turn "behind the full window: go on."
waitmeter history_summarizer_fold arrived 1 60 >> "$out/timeline.txt"
sleep 66
note "the summary held 60 s: the supplier $(last history_summarizer_fold)"
meter > "$out/meter.tsv"
note "cell ends"
curl -s -X POST "$D/eof" > /dev/null
sleep 3
curl -s -X POST "$D/quit" > /dev/null 2>&1
$here/down.sh "$C" >> "$out/timeline.txt" 2>&1
