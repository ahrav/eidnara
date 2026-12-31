#!/bin/sh
# Seat h403: the person's own limit on a request, set in OpenCode's configuration
# (`provider.amazon-bedrock.options.timeout`, LIMIT ms), and what it bounds: the person's turn (the control), the
# extraction, `/eidnara-aug`'s researcher and a fold's summary, each held at the supplier for far longer.
#   S=<scratch> RUNS=<dir> [LIMIT=5000] outside/h403-ergonomics/oc-hostlimit.sh <base-port> [name-suffix]
set -u
port=$1
C=oc-hostlimit${2:-}
export C
here=outside/h403-ergonomics
out=$RUNS/$C
LIMIT=${LIMIT:-5000}
$here/up.sh opencode "$C" "$port" || exit 1
D=unused
. $here/lib.sh
W=$(jq -r .workdir "$out/where.json")
ocport=$(jq -r .ocPort "$out/where.json")
O=http://127.0.0.1:$ocport
MODEL=us.anthropic.claude-haiku-4-5-20251001-v1:0
confdir=$(sed -n "s/^export OPENCODE_CONFIG_DIR='\(.*\)'$/\1/p" "$out/launch.sh")
jq --argjson ms "$LIMIT" '.provider["amazon-bedrock"].options.timeout=$ms' "$confdir/opencode.json" > "$out/opencode.new" && cp "$out/opencode.new" "$confdir/opencode.json"
note "OpenCode's configuration, the provider's options: $(jq -c '.provider["amazon-bedrock"].options | del(.baseURL)' "$confdir/opencode.json")"
($CLEAN sh "$out/launch.sh" serve --port "$ocport" >> "$out/serve.out" 2>&1 &
echo $! > "$out/harness-serve.pid")
k=0
while [ $k -lt 120 ] && ! curl -s --max-time 2 "$O/session?directory=$W" > /dev/null 2>&1; do sleep 0.25; k=$((k + 1)); done
(curl -s -N --max-time 900 "$O/global/event" >> "$out/global-event.sse" 2>&1 &
echo $! > "$out/harness-sse.pid")
SID=$(curl -s --max-time 20 -X POST -H 'content-type: application/json' -d '{}' "$O/session?directory=$W" | jq -r .id)
turn() {
    jq -n --arg t "$1" --arg m "$MODEL" '{model:{providerID:"amazon-bedrock",modelID:$m},parts:[{type:"text",text:$t}]}' > "$out/msg.json"
    curl -s --max-time 240 -o "$out/last-answer.json" -w '%{http_code} %{time_total}s' -X POST -H 'content-type: application/json' -d @"$out/msg.json" "$O/session/$SID/message?directory=$W" > "$out/last-code.txt"
}
last() { # every word of the supplier on a purpose
    jq -c "select(.purpose==\"$1\" and .outcome!=\"arrived\") | [.seq, .door, .outcome, .ms, .callerGoneMs, .resendOfSeq]" "$out/meter.jsonl" | tr '\n' ' '
}
BALLAST=$(printf 'ballast words %.0s' $(seq 1 400))
note "cell $C up; the limit is $LIMIT ms; session $SID"
# 1. The control: the person's own turn, held 20 s every time it is sent.
ctl '.hold={harness_turn:{ms:20000,times:3}}'
turn "a turn that the supplier holds for 20 s."
note "control, the person's turn held 20 s: HTTP $(cat "$out/last-code.txt"); the supplier $(last harness_turn); the answer $(jq -c '.info | {finish, error}' "$out/last-answer.json" | cut -c1-400)"
# 2. The extraction, held 60 s every time it is sent.
ctl '.hold={capture_extraction:{ms:60000,times:3}}'
turn "Standing rule 1: Keep every temporary file out of the repository."
waitmeter capture_extraction arrived 1 60 >> "$out/timeline.txt"
sleep 66
note "the extraction held 60 s: the supplier $(last capture_extraction)"
# 3. The researcher, held 60 s (the product's own limit is 30 s).
ctl '.hold={context_researcher:{ms:60000,times:5}}'
curl -s --max-time 120 -o "$out/aug-answer.txt" -w '%{http_code} %{time_total}s' -X POST -H 'content-type: application/json' -d '{"command":"eidnara-aug","arguments":"Which prefix do temporary files take here?"}' "$O/session/$SID/command?directory=$W" > "$out/aug-code.txt" 2>&1
note "the researcher held 60 s: the supplier $(last context_researcher); the command answered HTTP $(cat "$out/aug-code.txt")"
# 4. A fold's summary, held 60 s, made by the daemon's own OpenCode.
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
note "toasts on /global/event: $(grep -o '"type":"tui.toast.show".\{0,300\}' "$out/global-event.sse" | cut -c1-330 | tr '\n' ' ')"
note "cell ends"
kill "$(cat "$out/harness-serve.pid")" 2> /dev/null
kill "$(cat "$out/harness-sse.pid")" 2> /dev/null
sleep 2
$here/down.sh "$C" >> "$out/timeline.txt" 2>&1
