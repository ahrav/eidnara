#!/bin/sh
# Seat h403: one cell of Pi driven by a program over `pi --mode rpc`. A product's own model call is held at the
# supplier, the program does what a program does (reads the harness's account, sends the harness's cancel, closes
# the harness's input, ends the process), and the records say what the harness told it and what the supplier saw.
#   S=<scratch> RUNS=<dir> outside/h403-ergonomics/pi-cell.sh <X|A|F|S> <act> <base-port> [name-suffix]
# Moments: X capture's extraction stands at the supplier; A `/eidnara-aug`'s researcher stands there; F a fold's
# summary stands there. Acts: stats (nothing; read the accounts), abort (RPC `abort`), eof (close stdin), term
# (SIGTERM), newsession (RPC `new_session`).
# PH (ms the product's call is held), TH (ms the harness's turn is held) can be set from outside.
set -u
moment=$1
act=$2
port=$3
C=pi-$moment-$act${4:-}
export C
here=outside/h403-ergonomics
out=$RUNS/$C
$here/up.sh pi "$C" "$port" || exit 1
D=http://127.0.0.1:$((port + 10))
. $here/lib.sh
opendoor() { # opendoor <port> <name> <args...>: a harness process behind a door of its own
    p=$1
    n=$2
    shift 2
    ($CLEAN bun $here/rpc-door.ts --launch "$out/launch.sh" --out "$out" --port "$p" --name "$n" -- "$@" > "$out/door-$n.out" 2>&1 &
    echo $! > "$out/harness-door-$n.pid")
    k=0
    while [ $k -lt 80 ] && ! grep -q "DOOR READY" "$out/door-$n.out" 2>/dev/null; do sleep 0.25; k=$((k + 1)); done
    D=http://127.0.0.1:$p
    waitrec "type=extension_ui_request" 30000 > /dev/null
}
stats() { # stats <label>: the harness's own account, as its RPC gives it
    a=$(recs)
    send "{\"id\":\"stats-$1\",\"type\":\"get_session_stats\"}" > /dev/null
    waitrec "type=response&command=get_session_stats&after=$a" 15000 | jq -c '.rec.data | del(.sessionFile)' > "$out/stats-$1.json"
    note "get_session_stats ($1): $(cat "$out/stats-$1.json")"
}
state() {
    a=$(recs)
    send "{\"id\":\"state-$1\",\"type\":\"get_state\"}" > /dev/null
    waitrec "type=response&command=get_state&after=$a" 15000 | jq -c '.rec.data | {isStreaming, isCompacting, messageCount, pendingMessageCount, sessionId}' > "$out/state-$1.json"
    note "get_state ($1): $(cat "$out/state-$1.json")"
}
status() { # status <label>: the product's own account, as its command answers a program
    a=$(recs)
    send "{\"id\":\"status-$1\",\"type\":\"prompt\",\"message\":\"/eidnara-status\"}" > /dev/null
    waitrec "type=extension_ui_request&method=notify&has=Eidnara%20Status&after=$a" 20000 | jq -r '.rec.message' > "$out/status-$1.txt"
    note "/eidnara-status ($1), its lines on model calls: $(grep -A8 'Model calls' "$out/status-$1.txt" | tr '\n' '|')"
}
turn() { # turn <text> [seconds]: a prompt, waited to agent_settled
    a=$(recs)
    jq -cn --arg m "$1" '{type:"prompt",message:$m}' > "$out/cmd.json"
    send "$(cat "$out/cmd.json")" > /dev/null
    waitrec "type=agent_settled&after=$a" $((${2:-90} * 1000)) > /dev/null || note "NOT SETTLED: $1"
}
prompt() { # prompt <text>: a prompt, not waited for
    jq -cn --arg m "$1" '{type:"prompt",message:$m}' > "$out/cmd.json"
    send "$(cat "$out/cmd.json")" > /dev/null
}
BALLAST=$(printf 'ballast words %.0s' $(seq 1 400))
RULE="Standing rule 1: Keep every temporary file out of the repository."
PH=${PH:-60000}
TH=${TH:-20000}
opendoor $((port + 10)) rpc --mode rpc
note "cell $C up; data root $(jq -r .dataRoot "$out/where.json"); pi --mode rpc, pid $(jq -r 'select(.dir=="start") | .rec.pid' "$out/rpc.jsonl")"
product=capture_extraction
case "$moment" in
X)
    ctl ".hold={capture_extraction:{ms:$PH,times:1}}"
    turn "$RULE"
    note "agent_settled of the turn that states the rule"
    waitmeter capture_extraction arrived 1 60 >> "$out/timeline.txt"
    note "the extraction's request stands at the supplier"
    settle=$((PH / 1000 + 12))
    ;;
A)
    product=context_researcher
    turn "$RULE"
    waitmeter capture_extraction answered 1 60 >> "$out/timeline.txt"
    stats before
    ctl ".hold={context_researcher:{ms:$PH,times:5}}"
    a0=$(recs)
    prompt "/eidnara-aug Which prefix do temporary files take here?"
    waitmeter context_researcher arrived 1 60 >> "$out/timeline.txt"
    note "the researcher's request stands at the supplier; records of the command so far: $(jq -c "select(.n>$a0 and .dir==\"out\") | [.rec.type, (.rec.command // .rec.method // \"\"), (.rec.data.disposition // .rec.message // \"\")]" "$out/rpc.jsonl" | tr '\n' ' ')"
    settle=$((PH / 1000 + 12))
    [ "$settle" -gt 50 ] && settle=50
    ;;
S)
    # The sorting, by seat h280's road: long typed rules until the daemon asks its own model to sort them.
    product=judging_run_sorting
    ctl ".hold={judging_run_sorting:{ms:$PH,times:1}}"
    i=0
    for what in "Keep every temporary file out of the repository" "Run the linter before every commit" "Keep every migration reversible" "Write one test for every bug that is fixed" "Keep module boundaries free of global state" "Log no customer text at any level" "Pin every dependency to an exact version" "Review every schema change with a second person" "Keep the changelog in the present tense" "Prefer plain functions to classes in new code" "Deploy from tagged commits alone" "Document every public function"; do
        i=$((i + 1))
        turn "Standing rule $i: $what, and name every file of that work with the prefix zq$i so that a later reader of the tree can tell at a glance which rule a file was written under."
        sleep 1
        [ "$(jq -c 'select(.purpose=="judging_run_sorting" and .outcome=="arrived")' "$out/meter.jsonl" | wc -l)" -ge 1 ] && break
    done
    waitmeter judging_run_sorting arrived 1 180 >> "$out/timeline.txt"
    note "the sorting's request stands at the supplier, behind $i typed rules"
    stats before
    settle=$((PH / 1000 + 12))
    ;;
F)
    product=history_summarizer_fold
    turn "$RULE"
    for n in 2 3 4 5 6 7; do turn "filler turn $n: $BALLAST"; done
    ctl ".harnessTurnInputTokens=27000"
    turn "the turn that fills the window: $BALLAST"
    stats before
    ctl ".harnessTurnInputTokens=500 | .hold={history_summarizer_fold:{ms:$PH,times:1}, harness_turn:{ms:$TH,times:1}}"
    a0=$(recs)
    prompt "behind the full window: go on."
    waitmeter history_summarizer_fold arrived 1 60 >> "$out/timeline.txt"
    note "the fold's request stands at the supplier; record types of the turn so far: $(jq -r "select(.n>$a0 and .dir==\"out\") | .rec.type" "$out/rpc.jsonl" | sort | uniq -c | tr '\n' ' ')"
    settle=$((PH / 1000 + 15))
    ;;
esac
sleep 2
stage /sessions > "$out/sessions-before.json"
sids=$(jq -r 'map("sid=" + .) | join("&")' "$out/sessions-before.json")
note "ACT $act"
date -u +%Y-%m-%dT%H:%M:%S.%3NZ > "$out/act-time.txt"
a1=$(recs)
case "$act" in
stats) ;;
abort)
    send '{"id":"abort-1","type":"abort"}' > /dev/null
    note "abort's answer: $(waitrec "type=response&command=abort&after=$a1" 30000 | jq -c '[.at, .rec]')"
    state after-abort
    ;;
abortthenprompt)
    # The program cancels, reads the answer, and sends its next prompt at once.
    send '{"id":"abort-1","type":"abort"}' > /dev/null
    note "abort's answer: $(waitrec "type=response&command=abort&after=$a1" 30000 | jq -c '[.at, .rec]')"
    turn "A new question, sent behind the cancel: which linter runs here?"
    note "the new prompt's turn settled"
    ;;
newsession)
    send '{"id":"new-1","type":"new_session"}' > /dev/null
    note "new_session's answer: $(waitrec "type=response&command=new_session&after=$a1" 30000 | jq -c '[.at, .rec]')"
    state after-new
    ;;
eofhandled)
    # The program waits for the answer to its `prompt` command, reads `handled` and closes the input at once.
    note "the prompt command's answer: $(waitrec "type=response&command=prompt&after=$a0" 90000 | jq -c '[.at, .rec]')"
    curl -s -X POST "$D/eof" > /dev/null
    ;;
eof) curl -s -X POST "$D/eof" > /dev/null ;;
term) curl -s -X POST "$D/signal?sig=TERM" > /dev/null ;;
esac
sleep 3
note "3 s behind the act: process $(curl -s "$D/alive"); the product's call at the supplier: $(jq -c "select(.purpose==\"$product\") | [.seq, .outcome, .ms, .callerGoneMs]" "$out/meter.jsonl" | tr '\n' ' ')"
stage "/read?label=act&$sids" > /dev/null
sleep "$settle"
note "settled, $settle s later: process $(curl -s "$D/alive"); the product's call: $(jq -c "select(.purpose==\"$product\") | [.seq, .outcome, .ms, .callerGoneMs]" "$out/meter.jsonl" | tr '\n' ' ')"
note "the process's end, if it ended: $(jq -c 'select(.dir=="exit" or .dir=="in-eof" or .dir=="signal") | [.at, .dir, .rec]' "$out/rpc.jsonl" | tr '\n' ' ')"
stage "/read?label=settled&$sids" > /dev/null
# Later: what the program does next, and whether a call comes again without a word.
ctl '.hold={} | .harnessTurnInputTokens=500'
if [ "$(curl -s "$D/alive" | jq -r .alive)" != true ]; then
    opendoor $((port + 11)) rpc2 --mode rpc -c
    note "pi --mode rpc -c started (continue the last session), pid $(jq -r 'select(.dir=="start") | .rec.pid' "$out/rpc2.jsonl")"
    sleep 12
fi
stats settled
turn "after that: go on."
sleep 25
stats later
status later
a=$(recs)
send '{"id":"msgs","type":"get_messages"}' > /dev/null
waitrec "type=response&command=get_messages&after=$a" 15000 | jq -c '[.rec.data.messages[] | select(.role=="user") | (.content | if type=="string" then . else (map(.text // "") | join(" ")) end | .[0:60])]' > "$out/messages-later.json"
note "the session's user messages in order (get_messages): $(cat "$out/messages-later.json")"
stage /sessions > "$out/sessions-later.json"
sids2=$(jq -r 'map("sid=" + .) | join("&")' "$out/sessions-later.json")
stage "/read?label=later&$sids2" > /dev/null
meter > "$out/meter.tsv"
note "later read; cell ends"
curl -s -X POST "$D/eof" > /dev/null
sleep 3
for p in $((port + 10)) $((port + 11)); do curl -s -X POST "http://127.0.0.1:$p/quit" > /dev/null 2>&1; done
$here/down.sh "$C" >> "$out/timeline.txt" 2>&1
