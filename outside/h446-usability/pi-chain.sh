#!/bin/sh
# Seat h446: one cell of Pi (`pi --mode rpc`) with a person's list of two models for Eidnara's own work, as the
# published documents let a person write it: `history_summarizer.model` with `fallback_models`, and the same pair
# under `context_researcher`. The supplier (meter.mjs) answers, refuses or holds every call of the product's own
# that names the list's first model, and the records say which model each request named, in what order and when,
# and what the harness and the product told the program.
#   S=<scratch> RUNS=<dir> outside/h446-usability/pi-chain.sh <X|S|F|A> <state> <base-port> [name-suffix]
# Kinds: X the extraction (two typed rules, one after the other); S the sorting; F a fold; A `/eidnara-aug`.
# States of the list's first model: ok, noaccess (403 AccessDeniedException), throttle (429), fault (500), stall
# (no answer), unknown (a first model that the harness does not list).
# WAIT (seconds a kind waits for its last request) can be set from outside.
set -u
kind=$1
state=$2
port=$3
C=pi-$kind-$state${4:-}
export C
here=outside/h446-usability
out=$RUNS/$C
export TMPDIR=$S/t
mkdir -p "$TMPDIR"
MA=us.anthropic.claude-haiku-4-5-20251001-v1:0
MB=${MB:-us.anthropic.claude-sonnet-4-6}
MU=us.anthropic.claude-nonesuch-1-0-v1:0
first=$MA
[ "$state" = unknown ] && first=$MU
CONFIG=${CONFIG:-$(jq -cn --arg a "amazon-bedrock/$first" --arg b "amazon-bedrock/$MB" '{history_summarizer:{model:$a,fallback_models:[$b]},context_researcher:{disable:false,model:$a,fallback_models:[$b]}}')}
case "$state" in
noaccess) R='{"fail":{"status":403,"type":"AccessDeniedException","message":"You don'"'"'t have access to the model with the specified model ID."}}' ;;
throttle) R='{"fail":{"status":429,"type":"ThrottlingException","message":"Too many requests, please wait before trying again."}}' ;;
fault) R='{"fail":{"status":500,"type":"InternalServerException","message":"The system encountered an unexpected error during processing. Try your request again."}}' ;;
stall) R='{"holdMs":3600000}' ;;
garble) R='{"garble":true}' ;;
*) R=null ;;
esac
CONTROL=${CONTROL:-$(jq -cn --arg m "$MA" --argjson r "$R" 'if $r == null then {} else {byModel:{($m):$r}} end')}
$here/up.sh pi "$C" "$port" "$CONTROL" "$CONFIG" || exit 1
D=http://127.0.0.1:$((port + 10))
. $here/lib.sh
# PROJECT_FILE, where set, is written as the project's own `.eidnara/eidnara.jsonc` before the harness starts.
if [ -n "${PROJECT_FILE:-}" ]; then
    pw=$(jq -r .workdir "$out/where.json")
    mkdir -p "$pw/.eidnara"
    printf '%s\n' "$PROJECT_FILE" > "$pw/.eidnara/eidnara.jsonc"
fi
opendoor() {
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
stats() {
    a=$(recs)
    send "{\"id\":\"stats-$1\",\"type\":\"get_session_stats\"}" > /dev/null
    waitrec "type=response&command=get_session_stats&after=$a" 15000 | jq -c '.rec.data | del(.sessionFile)' > "$out/stats-$1.json"
    note "get_session_stats ($1): $(cat "$out/stats-$1.json")"
}
status() {
    a=$(recs)
    send "{\"id\":\"status-$1\",\"type\":\"prompt\",\"message\":\"/eidnara-status\"}" > /dev/null
    waitrec "type=extension_ui_request&method=notify&has=Eidnara%20Status&after=$a" 20000 | jq -r '.rec.message' > "$out/status-$1.txt"
    note "/eidnara-status ($1): $(wc -c < "$out/status-$1.txt") bytes; lines that name a model, a call or a failure: $(grep -n -i -E 'model|call|fail|summar|captur|wait' "$out/status-$1.txt" | cut -c1-260 | tr '\n' '|')"
}
turn() {
    a=$(recs)
    jq -cn --arg m "$1" '{type:"prompt",message:$m}' > "$out/cmd.json"
    send "$(cat "$out/cmd.json")" > /dev/null
    waitrec "type=agent_settled&after=$a" $((${2:-90} * 1000)) > /dev/null || note "NOT SETTLED: $1"
}
prompt() {
    jq -cn --arg m "$1" '{type:"prompt",message:$m}' > "$out/cmd.json"
    send "$(cat "$out/cmd.json")" > /dev/null
}
own() { # the product's own requests so far: seq, purpose, model's family, caller, outcome, status, start, ms
    jq -r 'select(.purpose != null and .purpose != "harness_turn" and .purpose != "harness_title" and .outcome != "arrived") | [.seq, .purpose, (.model // "-" | if test("haiku") then "A" elif test("sonnet") then "B" elif test("opus-4-6") then "C" elif test("opus-4-7") then "D" elif test("nonesuch") then "U" else . end), .caller, .outcome, (.status // "-"), (.start|.[11:23]), (.ms // "-"), (.callerGoneMs // "-"), ("rules:" + ((.rulesRead // []) | map(tostring) | join(",")))] | @tsv' "$out/meter.jsonl"
}
waitown() { # waitown <purpose> <outcome> <count> <seconds>: as waitmeter, and says how long it took
    t0=$(date +%s.%N)
    if waitmeter "$1" "$2" "$3" "$4" >> "$out/timeline.txt"; then
        note "reached: $1 $2 x$3 after $(echo "$(date +%s.%N) - $t0" | bc | cut -c1-6) s of waiting"
        return 0
    fi
    return 1
}
notices() { # what the harness was asked to show the person since record <n>
    jq -c "select(.n>$1 and .dir==\"out\" and .rec.type==\"extension_ui_request\" and (.rec.method==\"notify\" or .rec.method==\"setStatus\")) | [(.at|.[11:23]), .rec.method, (.rec.notifyType // .rec.statusKey // \"\"), ((.rec.message // .rec.statusText // \"\") | tostring | .[0:${2:-300}])]" "$out/rpc.jsonl"
}
BALLAST=$(printf 'ballast words %.0s' $(seq 1 400))
WAIT=${WAIT:-150}
opendoor $((port + 10)) rpc --mode rpc
note "cell $C up; list of models: $CONFIG; supplier's rule: $CONTROL; pi --mode rpc, pid $(jq -r 'select(.dir=="start") | .rec.pid' "$out/rpc.jsonl")"
n0=$(recs)
case "$kind" in
X)
    turn "Standing rule 1: Keep every temporary file out of the repository."
    note "agent_settled of the turn that states rule 1"
    waitown capture_extraction answered 1 "$WAIT"
    note "the product's requests behind rule 1: $(own | tr '\t' ' ' | tr '\n' '|')"
    stats after-rule-1
    status after-rule-1
    turn "Standing rule 2: Run the linter before every commit."
    note "agent_settled of the turn that states rule 2"
    waitown capture_extraction answered 2 "$WAIT"
    sleep 5
    ;;
L)
    # Several typed rules with a pause behind each, so that each turn's end finds the earlier tries due again.
    i=0
    for what in "Keep every temporary file out of the repository" "Run the linter before every commit" "Keep every migration reversible" "Write one test for every bug that is fixed" "Keep module boundaries free of global state" "Log no customer text at any level" "Pin every dependency to an exact version" "Review every schema change with a second person" "Keep the changelog in the present tense" "Prefer plain functions to classes in new code"; do
        i=$((i + 1))
        [ "$i" -gt "${TURNS:-8}" ] && break
        turn "Standing rule $i: $what."
        sleep "${PAUSE:-6}"
        note "behind turn $i: $(own | tail -n +"$((${seen:-0} + 1))" | cut -f2,3,5,6,10 | tr '\t' ' ' | tr '\n' '|')"
        seen=$(own | wc -l)
    done
    ;;
N)
    # The last message of a sitting: one rule, the harness closed, and a second process opened with nothing typed.
    turn "Standing rule 1: Keep every temporary file out of the repository."
    sleep 5
    note "behind rule 1: $(own | cut -f2,3,5,6,7,10 | tr '\t' ' ' | tr '\n' '|')"
    curl -s -X POST "$D/eof" > /dev/null
    sleep 4
    note "the first process: $(curl -s "$D/alive")"
    t0=$(date +%s.%N)
    opendoor $((port + 11)) rpc2 --mode rpc
    note "a second pi --mode rpc opened (a new session), pid $(jq -r 'select(.dir=="start") | .rec.pid' "$out/rpc2.jsonl"); nothing is typed"
    if waitmeter capture_extraction answered 1 "${OPENWAIT:-60}" >> "$out/timeline.txt"; then
        note "the waiting rule was read $(echo "$(date +%s.%N) - $t0" | bc | cut -c1-6) s behind the second process's start"
    fi
    sleep 3
    ;;
S)
    i=0
    for what in "Keep every temporary file out of the repository" "Run the linter before every commit" "Keep every migration reversible" "Write one test for every bug that is fixed" "Keep module boundaries free of global state" "Log no customer text at any level" "Pin every dependency to an exact version" "Review every schema change with a second person" "Keep the changelog in the present tense" "Prefer plain functions to classes in new code" "Deploy from tagged commits alone" "Document every public function"; do
        i=$((i + 1))
        turn "Standing rule $i: $what, and name every file of that work with the prefix zq$i so that a later reader of the tree can tell at a glance which rule a file was written under."
        waitmeter capture_extraction answered "$i" 40 > /dev/null
        sleep 1
        [ "$(jq -c 'select(.purpose=="judging_run_sorting")' "$out/meter.jsonl" | wc -l)" -ge 1 ] && break
    done
    note "$i rules typed; sorting requests so far: $(jq -c 'select(.purpose=="judging_run_sorting")' "$out/meter.jsonl" | wc -l)"
    waitown judging_run_sorting answered 1 "$WAIT"
    sleep 20
    ;;
F)
    turn "Standing rule 1: Keep every temporary file out of the repository."
    for n in 2 3 4 5 6 7; do turn "filler turn $n: $BALLAST"; done
    ctl ".harnessTurnInputTokens=27000"
    turn "the turn that fills the window: $BALLAST"
    stats before
    ctl ".harnessTurnInputTokens=500"
    a0=$(recs)
    t0=$(date +%s.%N)
    prompt "behind the full window: go on."
    if waitrec "type=agent_settled&after=$a0" $((WAIT * 1000)) > /dev/null; then
        note "the turn behind the full window settled after $(echo "$(date +%s.%N) - $t0" | bc | cut -c1-6) s"
    else
        note "the turn behind the full window has not settled after $WAIT s"
    fi
    waitown history_summarizer_fold answered 1 "${FOLDWAIT:-30}"
    if [ "${FOLDS:-1}" -ge 2 ]; then
        # A second fold of the same session: which model is asked first once the list's first one has refused a fold?
        sleep 3
        for n in 8 9 10 11 12 13; do turn "second filler turn $n: $BALLAST"; done
        ctl ".harnessTurnInputTokens=27000"
        turn "the turn that fills the window a second time: $BALLAST"
        ctl ".harnessTurnInputTokens=500"
        prompt "behind the second full window: go on."
        waitown history_summarizer_fold answered 2 "${FOLDWAIT:-30}"
        note "the folds' requests: $(own | awk -F'\t' '$2 == "history_summarizer_fold"' | cut -f3,5,6,7 | tr '\t' ' ' | tr '\n' '|')"
    fi
    sleep 5
    ;;
AC)
    # The person's cancel while `/eidnara-aug`'s researcher stands at the list's first model: is the next model asked?
    turn "Standing rule 1: Keep every temporary file out of the repository."
    waitmeter capture_extraction answered 1 60 > /dev/null
    a0=$(recs)
    prompt "/eidnara-aug Which prefix do temporary files take here?"
    waitmeter context_researcher arrived 1 30 >> "$out/timeline.txt"
    note "the researcher's request to the list's first model stands at the supplier"
    sleep 3
    a1=$(recs)
    send '{"id":"abort-1","type":"abort"}' > /dev/null
    note "RPC abort sent; its answer: $(waitrec "type=response&command=abort&after=$a1" 30000 | jq -c '[.at, .rec]')"
    sleep "${AFTER:-45}"
    note "records of the command: $(jq -c "select(.n>$a0 and .dir==\"out\" and (.rec.type==\"response\" or .rec.type==\"extension_ui_request\" or .rec.type==\"agent_start\" or .rec.type==\"agent_settled\")) | [(.at|.[11:23]), .rec.type, (.rec.command // .rec.method // \"\"), ((.rec.message // .rec.statusText // .rec.error // \"\") | tostring | .[0:200])]" "$out/rpc.jsonl" | tr '\n' ' ')"
    ;;
A)
    turn "Standing rule 1: Keep every temporary file out of the repository."
    waitmeter capture_extraction answered 1 60 > /dev/null
    a0=$(recs)
    t0=$(date +%s.%N)
    prompt "/eidnara-aug Which prefix do temporary files take here?"
    if waitrec "type=agent_settled&after=$a0" $((WAIT * 1000)) > /dev/null; then
        note "the turn of /eidnara-aug settled after $(echo "$(date +%s.%N) - $t0" | bc | cut -c1-6) s"
    else
        note "the turn of /eidnara-aug has not settled after $WAIT s"
    fi
    note "records of the command: $(jq -c "select(.n>$a0 and .dir==\"out\" and (.rec.type==\"response\" or .rec.type==\"extension_ui_request\")) | [(.at|.[11:23]), .rec.type, (.rec.command // .rec.method // \"\"), ((.rec.message // .rec.statusText // .rec.error // \"\") | tostring | .[0:200])]" "$out/rpc.jsonl" | tr '\n' ' ')"
    ;;
esac
note "the product's requests at the supplier (seq purpose model caller outcome status start ms callerGoneMs): $(own | tr '\t' ' ' | tr '\n' '|')"
notices "$n0" > "$out/notices.txt"
note "what Pi was asked to show (notify and setStatus), $(wc -l < "$out/notices.txt") records: $(cut -c1-330 "$out/notices.txt" | tr '\n' ' ')"
stage /sessions > "$out/sessions.json"
sids=$(jq -r 'map("sid=" + .) | join("&")' "$out/sessions.json")
stats end
status end
stage "/read?label=end&$sids" > /dev/null
note "the daemon's own account (model_usage of the session): $(jq -c '[.sessions[] | .model_usage]' "$out/ledger-end.json" | cut -c1-600)"
note "the daemon's status lines: $(jq -c '[.sessions[] | .statusLines]' "$out/ledger-end.json" | cut -c1-900)"
own > "$out/own.tsv"
meter > "$out/meter.tsv"
note "cell ends"
curl -s -X POST "$D/eof" > /dev/null
sleep 3
curl -s -X POST "http://127.0.0.1:$((port + 10))/quit" > /dev/null 2>&1
$here/down.sh "$C" >> "$out/timeline.txt" 2>&1
