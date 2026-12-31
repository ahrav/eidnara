#!/bin/sh
# Seat h446: one cell of OpenCode (`opencode serve`) with a person's list of two models for Eidnara's own work, as
# the published documents let a person write it: `history_summarizer.model` with `fallback_models`, and the same
# pair under `context_researcher`. The supplier (meter.mjs) answers, refuses or holds every call of the product's
# own that names the list's first model, and the records say which model each request named, in what order and
# when, and what the harness and the product told the program. After seat h403's oc-cell.sh.
#   S=<scratch> RUNS=<dir> outside/h446-usability/oc-chain.sh <X|S|F|A> <state> <base-port> [name-suffix]
# Kinds and states as in pi-chain.sh.
set -u
kind=$1
state=$2
port=$3
C=oc-$kind-$state${4:-}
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
$here/up.sh opencode "$C" "$port" "$CONTROL" "$CONFIG" || exit 1
D=unused
. $here/lib.sh
# PROJECT_FILE, where set, is written as the project's own `.eidnara/eidnara.jsonc` before the harness starts.
if [ -n "${PROJECT_FILE:-}" ]; then
    pw=$(jq -r .workdir "$out/where.json")
    mkdir -p "$pw/.eidnara"
    printf '%s\n' "$PROJECT_FILE" > "$pw/.eidnara/eidnara.jsonc"
fi
W=$(jq -r .workdir "$out/where.json")
ocport=$(jq -r .ocPort "$out/where.json")
O=http://127.0.0.1:$ocport
plain() { sed 's/\x1b\[[0-9;]*[A-Za-z]//g'; }
serve() {
    ($CLEAN sh "$out/launch.sh" serve --port "$ocport" >> "$out/serve.out" 2>&1 &
    echo $! > "$out/harness-serve.pid")
    k=0
    while [ $k -lt 120 ] && ! curl -s --max-time 2 "$O/session?directory=$W" > /dev/null 2>&1; do sleep 0.25; k=$((k + 1)); done
    (curl -s -N --max-time 1800 "$O/global/event" >> "$out/global-event.sse" 2>&1 &
    echo $! > "$out/harness-sse.pid")
}
servepid() { cat "$out/harness-serve.pid"; }
books() { # books <label>: the harness's own account
    curl -s --max-time 20 "$O/session" | jq -c '[.[] | {id, title, directory, parentID, cost, tokens}]' > "$out/books-$1.sessions.json" 2>/dev/null
    curl -s --max-time 20 "$O/session/$SID?directory=$W" | jq -c '{id, title, cost, tokens}' > "$out/books-$1.own.json" 2>/dev/null
    $CLEAN sh "$out/launch.sh" stats --models 2> /dev/null | plain > "$out/books-$1.stats.txt"
    note "books ($1): person's session $(cat "$out/books-$1.own.json"); all sessions of the server: $(jq -c '[.[] | [.title, .cost, .tokens.input, .tokens.output]]' "$out/books-$1.sessions.json"); opencode stats --models: $(grep -E 'Sessions|Messages|Input  |Output  |Total Cost|claude' "$out/books-$1.stats.txt" | tr -s ' │' ' ' | tr '\n' ';' | cut -c1-500)"
}
status() {
    code=$(curl -s --max-time 60 -o "$out/status-$1.txt" -w '%{http_code}' -X POST -H 'content-type: application/json' -d '{"command":"eidnara-status","arguments":""}' "$O/session/$SID/command?directory=$W")
    note "/eidnara-status ($1) through POST /session/<id>/command: HTTP $code, $(wc -c < "$out/status-$1.txt") bytes; lines that name a model, a call or a failure: $(tr -d '\r' < "$out/status-$1.txt" | sed 's/\\n/\n/g' | grep -i -E 'model|call|fail|summar|captur|wait' | cut -c1-260 | tr '\n' '|' | cut -c1-1800)"
}
turn() {
    jq -n --arg t "$1" --arg m "$MA" '{model:{providerID:"amazon-bedrock",modelID:$m},parts:[{type:"text",text:$t}]}' > "$out/msg.json"
    curl -s --max-time "${2:-180}" -o "$out/last-answer.json" -w '%{http_code}' -X POST -H 'content-type: application/json' -d @"$out/msg.json" "$O/session/$SID/message?directory=$W" > "$out/last-code.txt"
}
own() {
    jq -r 'select(.purpose != null and .purpose != "harness_turn" and .purpose != "harness_title" and .outcome != "arrived") | [.seq, .purpose, (.model // "-" | if test("haiku") then "A" elif test("sonnet") then "B" elif test("opus-4-6") then "C" elif test("opus-4-7") then "D" elif test("nonesuch") then "U" else . end), .caller, .outcome, (.status // "-"), (.start|.[11:23]), (.ms // "-"), (.callerGoneMs // "-"), ("rules:" + ((.rulesRead // []) | map(tostring) | join(",")))] | @tsv' "$out/meter.jsonl"
}
waitown() {
    t0=$(date +%s.%N)
    if waitmeter "$1" "$2" "$3" "$4" >> "$out/timeline.txt"; then
        note "reached: $1 $2 x$3 after $(echo "$(date +%s.%N) - $t0" | bc | cut -c1-6) s of waiting"
        return 0
    fi
    return 1
}
toasts() {
    grep -o '"type":"tui.toast.show".\{0,700\}' "$out/global-event.sse" | cut -c1-720 > "$out/toasts.txt"
    grep -o '"type":"session.error".\{0,400\}' "$out/global-event.sse" | cut -c1-420 > "$out/session-errors.txt"
}
BALLAST=$(printf 'ballast words %.0s' $(seq 1 400))
WAIT=${WAIT:-150}
serve
SID=$(curl -s --max-time 20 -X POST -H 'content-type: application/json' -d '{}' "$O/session?directory=$W" | jq -r .id)
note "cell $C up; list of models: $CONFIG; supplier's rule: $CONTROL; opencode serve, pid $(servepid); session $SID"
case "$kind" in
X)
    turn "Standing rule 1: Keep every temporary file out of the repository."
    note "the answer of the turn that states rule 1: HTTP $(cat "$out/last-code.txt"), $(jq -c '.info | {cost, tokens, finish}' "$out/last-answer.json" | cut -c1-200)"
    waitown capture_extraction answered 1 "$WAIT"
    note "the product's requests behind rule 1: $(own | tr '\t' ' ' | tr '\n' '|')"
    books after-rule-1
    status after-rule-1
    turn "Standing rule 2: Run the linter before every commit."
    note "the answer of the turn that states rule 2: HTTP $(cat "$out/last-code.txt")"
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
    # The last message of a sitting: one rule, then a new session opened in the same server with nothing typed.
    turn "Standing rule 1: Keep every temporary file out of the repository."
    sleep 5
    note "behind rule 1: $(own | cut -f2,3,5,6,7,10 | tr '\t' ' ' | tr '\n' '|')"
    t0=$(date +%s.%N)
    SID2=$(curl -s --max-time 20 -X POST -H 'content-type: application/json' -d '{}' "$O/session?directory=$W" | jq -r .id)
    note "a new session $SID2 (POST /session); nothing is typed"
    if waitmeter capture_extraction answered 1 "${OPENWAIT:-60}" >> "$out/timeline.txt"; then
        note "the waiting rule was read $(echo "$(date +%s.%N) - $t0" | bc | cut -c1-6) s behind the new session"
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
FD)
    # The person deletes the session while its fold's request stands at the list's first model: is the next model asked?
    turn "Standing rule 1: Keep every temporary file out of the repository."
    for n in 2 3 4 5 6 7; do turn "filler turn $n: $BALLAST"; done
    ctl ".harnessTurnInputTokens=27000"
    turn "the turn that fills the window: $BALLAST"
    ctl ".harnessTurnInputTokens=500"
    jq -n --arg t "behind the full window: go on." --arg m "$MA" '{model:{providerID:"amazon-bedrock",modelID:$m},parts:[{type:"text",text:$t}]}' > "$out/msg-bg.json"
    (curl -s --max-time 300 -o "$out/bg-answer.json" -w '%{http_code} %{time_total}s' -X POST -H 'content-type: application/json' -d @"$out/msg-bg.json" "$O/session/$SID/message?directory=$W" > "$out/bg-code.txt" 2>&1 &)
    waitmeter history_summarizer_fold arrived 1 60 >> "$out/timeline.txt"
    note "the fold's request to the list's first model stands at the supplier"
    sleep "${BEFORE:-5}"
    note "DELETE /session/<the person's>: $(curl -s --max-time 30 -w ' HTTP %{http_code}' -X DELETE "$O/session/$SID?directory=$W")"
    sleep "${AFTER:-45}"
    note "the fold's requests: $(jq -r 'select(.purpose=="history_summarizer_fold") | [((.model // "-") | if test("haiku") then "A" elif test("sonnet") then "B" else . end), .outcome, (.start|.[11:23]), (.ms // "-"), (.callerGoneMs // "-")] | @tsv' "$out/meter.jsonl" | tr '\t' ' ' | tr '\n' '|')"
    ;;
F)
    turn "Standing rule 1: Keep every temporary file out of the repository."
    for n in 2 3 4 5 6 7; do turn "filler turn $n: $BALLAST"; done
    ctl ".harnessTurnInputTokens=27000"
    turn "the turn that fills the window: $BALLAST"
    books before
    ctl ".harnessTurnInputTokens=500"
    t0=$(date +%s.%N)
    turn "behind the full window: go on." "$WAIT"
    note "the turn behind the full window: HTTP $(cat "$out/last-code.txt") after $(echo "$(date +%s.%N) - $t0" | bc | cut -c1-6) s; $(jq -c '.info | {tokens, finish, error}' "$out/last-answer.json" 2> /dev/null | cut -c1-300)"
    waitown history_summarizer_fold answered 1 "${FOLDWAIT:-30}"
    if [ "${FOLDS:-1}" -ge 2 ]; then
        # A second fold of the same session: which model is asked first once the list's first one has refused a fold?
        sleep 3
        for n in 8 9 10 11 12 13; do turn "second filler turn $n: $BALLAST"; done
        ctl ".harnessTurnInputTokens=27000"
        turn "the turn that fills the window a second time: $BALLAST"
        ctl ".harnessTurnInputTokens=500"
        turn "behind the second full window: go on." "$WAIT"
        waitown history_summarizer_fold answered 2 "${FOLDWAIT:-30}"
        note "the folds' requests: $(own | awk -F'\t' '$2 == "history_summarizer_fold"' | cut -f3,5,6,7 | tr '\t' ' ' | tr '\n' '|')"
    fi
    sleep 5
    ;;
AC)
    # The harness's cancel while `/eidnara-aug`'s researcher stands at the list's first model: is the next model asked?
    # ABORT=person sends it to the person's session, ABORT=own to the researcher's own (a child of the person's).
    turn "Standing rule 1: Keep every temporary file out of the repository."
    waitmeter capture_extraction answered 1 60 > /dev/null
    (curl -s --max-time 200 -o "$out/aug-answer.txt" -w '%{http_code} %{time_total}s' -X POST -H 'content-type: application/json' -d '{"command":"eidnara-aug","arguments":"Which prefix do temporary files take here?"}' "$O/session/$SID/command?directory=$W" > "$out/aug-code.txt" 2>&1 &)
    waitmeter context_researcher arrived 1 30 >> "$out/timeline.txt"
    note "the researcher's request to the list's first model stands at the supplier"
    sleep 3
    CAP=$(curl -s --max-time 10 "$O/session/$SID/children?directory=$W" | jq -r '.[0].id // empty')
    case "${ABORT:-person}" in
    person) note "POST /session/<the person's>/abort: $(curl -s --max-time 30 -w ' HTTP %{http_code}' -X POST "$O/session/$SID/abort?directory=$W")" ;;
    own) note "POST /session/<the researcher's, $CAP>/abort: $(curl -s --max-time 30 -w ' HTTP %{http_code}' -X POST "$O/session/$CAP/abort?directory=$W")" ;;
    esac
    sleep "${AFTER:-45}"
    note "the /eidnara-aug command's answer: HTTP $(cat "$out/aug-code.txt" 2> /dev/null); body: $(cut -c1-400 "$out/aug-answer.txt" 2> /dev/null)"
    curl -s --max-time 20 "$O/session/$SID/message?directory=$W" | jq -c '[.[] | select(.info.role=="user") | ([.parts[] | select(.type=="text" and (.synthetic != true)) | .text] | join(" ") | .[0:70])]' > "$out/messages-later.json" 2> /dev/null
    note "the session's user messages in order: $(cat "$out/messages-later.json")"
    ;;
A)
    turn "Standing rule 1: Keep every temporary file out of the repository."
    waitmeter capture_extraction answered 1 60 > /dev/null
    t0=$(date +%s.%N)
    code=$(curl -s --max-time "$WAIT" -o "$out/aug-answer.txt" -w '%{http_code} %{time_total}s' -X POST -H 'content-type: application/json' -d '{"command":"eidnara-aug","arguments":"Which prefix do temporary files take here?"}' "$O/session/$SID/command?directory=$W")
    note "the /eidnara-aug command's answer: HTTP $code after $(echo "$(date +%s.%N) - $t0" | bc | cut -c1-6) s; body: $(cut -c1-500 "$out/aug-answer.txt")"
    sleep 3
    ;;
esac
note "the product's requests at the supplier (seq purpose model caller outcome status start ms callerGoneMs): $(own | tr '\t' ' ' | tr '\n' '|')"
toasts
note "toasts on /global/event, $(wc -l < "$out/toasts.txt") records: $(sed 's/"type":"tui.toast.show",//' "$out/toasts.txt" | cut -c1-420 | tr '\n' ' ')"
note "session errors on /global/event, $(wc -l < "$out/session-errors.txt") records: $(cut -c1-300 "$out/session-errors.txt" | tr '\n' ' ')"
stage /sessions > "$out/sessions.json"
sids=$(jq -r 'map("sid=" + .) | join("&")' "$out/sessions.json")
books end
status end
stage "/read?label=end&$sids" > /dev/null
note "the daemon's own account (model_usage of each session): $(jq -c '[.sessions[] | .model_usage]' "$out/ledger-end.json" | cut -c1-700)"
note "the daemon's status lines: $(jq -c '[.sessions[] | .statusLines] | unique' "$out/ledger-end.json" | cut -c1-900)"
own > "$out/own.tsv"
meter > "$out/meter.tsv"
note "cell ends"
kill -TERM "$(servepid)" 2> /dev/null
kill "$(cat "$out/harness-sse.pid")" 2> /dev/null
sleep 2
$here/down.sh "$C" >> "$out/timeline.txt" 2>&1
