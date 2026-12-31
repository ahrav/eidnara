#!/bin/sh
# Seat h403: one cell of OpenCode driven by a program over `opencode serve`. A product's own model call is held at
# the supplier, the program reads the harness's own books (its sessions with their cost and tokens over HTTP,
# `opencode stats`, `opencode session list`), sends the harness's own cancel (`POST /session/<id>/abort`, to the
# person's session or to the session the product made for its call) or ends the server, and the records say what
# the harness told it and what the supplier saw.
#   S=<scratch> RUNS=<dir> outside/h403-ergonomics/oc-cell.sh <X|A|F|S> <act> <base-port> [name-suffix]
# Moments: X capture's extraction stands at the supplier; A `/eidnara-aug`'s researcher stands there; F a fold's
# summary stands there. Acts: stats (nothing), abort (the person's session), abortown (the product's own session
# for the call), term (SIGTERM to the server).
set -u
moment=$1
act=$2
port=$3
C=oc-$moment-$act${4:-}
export C
here=outside/h403-ergonomics
out=$RUNS/$C
$here/up.sh opencode "$C" "$port" || exit 1
D=unused
. $here/lib.sh
W=$(jq -r .workdir "$out/where.json")
ocport=$(jq -r .ocPort "$out/where.json")
O=http://127.0.0.1:$ocport
MODEL=us.anthropic.claude-haiku-4-5-20251001-v1:0
plain() { sed 's/\x1b\[[0-9;]*[A-Za-z]//g'; }
serve() { # the server, and a listener on its event stream of all directories
    ($CLEAN sh "$out/launch.sh" serve --port "$ocport" >> "$out/serve.out" 2>&1 &
    echo $! > "$out/harness-serve.pid")
    k=0
    while [ $k -lt 120 ] && ! curl -s --max-time 2 "$O/session?directory=$W" > /dev/null 2>&1; do sleep 0.25; k=$((k + 1)); done
    (curl -s -N --max-time 900 "$O/global/event" >> "$out/global-event.sse" 2>&1 &
    echo $! > "$out/harness-sse.pid")
}
servepid() { # the server's own process: what the launcher's shell became
    cat "$out/harness-serve.pid"
}
books() { # books <label>: the harness's own account, by each way a program has
    curl -s --max-time 20 "$O/session" | jq -c '[.[] | {id, title, directory, parentID, cost, tokens}]' > "$out/books-$1.sessions.json" 2>/dev/null
    curl -s --max-time 20 "$O/session/$SID?directory=$W" | jq -c '{id, title, cost, tokens}' > "$out/books-$1.own.json" 2>/dev/null
    curl -s --max-time 20 "$O/session/$SID/children?directory=$W" | jq -c '[.[] | {id, title, cost, tokens}]' > "$out/books-$1.children.json" 2>/dev/null
    $CLEAN sh "$out/launch.sh" stats --models 2> /dev/null | plain > "$out/books-$1.stats.txt"
    $CLEAN sh "$out/launch.sh" session list --format json 2> /dev/null | plain | jq -c '[.[] | {id, title, directory}]' > "$out/books-$1.list.json" 2>/dev/null
    note "books ($1): person's session $(cat "$out/books-$1.own.json"); all sessions of the server: $(jq -c '[.[] | [.title, .cost, .tokens.input, .tokens.output]]' "$out/books-$1.sessions.json"); children: $(cat "$out/books-$1.children.json"); opencode stats: $(grep -E 'Sessions|Messages|Input  |Output  |Total Cost' "$out/books-$1.stats.txt" | tr -s ' │' ' ' | tr '\n' ';'); opencode session list: $(jq -c '[.[] | .title]' "$out/books-$1.list.json")"
}
status() { # status <label>: the product's own account, as its command answers a program
    code=$(curl -s --max-time 60 -o "$out/status-$1.txt" -w '%{http_code}' -X POST -H 'content-type: application/json' -d '{"command":"eidnara-status","arguments":""}' "$O/session/$SID/command?directory=$W")
    note "/eidnara-status ($1) through POST /session/<id>/command: HTTP $code, $(wc -c < "$out/status-$1.txt") bytes; its lines on model calls: $(grep -A8 'Model calls' "$out/status-$1.txt" | tr '\n' '|')"
}
turn() { # turn <text>: a message, waited to its answer
    jq -n --arg t "$1" --arg m "$MODEL" '{model:{providerID:"amazon-bedrock",modelID:$m},parts:[{type:"text",text:$t}]}' > "$out/msg.json"
    curl -s --max-time 180 -o "$out/last-answer.json" -w '%{http_code}' -X POST -H 'content-type: application/json' -d @"$out/msg.json" "$O/session/$SID/message?directory=$W" > "$out/last-code.txt"
}
turn_bg() { # a message whose answer is not waited for; its outcome goes to bg-answer.json
    jq -n --arg t "$1" --arg m "$MODEL" '{model:{providerID:"amazon-bedrock",modelID:$m},parts:[{type:"text",text:$t}]}' > "$out/msg-bg.json"
    (curl -s --max-time 300 -o "$out/bg-answer.json" -w '%{http_code} %{time_total}s' -X POST -H 'content-type: application/json' -d @"$out/msg-bg.json" "$O/session/$SID/message?directory=$W" > "$out/bg-code.txt" 2>&1 &)
}
BALLAST=$(printf 'ballast words %.0s' $(seq 1 400))
RULE="Standing rule 1: Keep every temporary file out of the repository."
PH=${PH:-60000}
TH=${TH:-20000}
serve
SID=$(curl -s --max-time 20 -X POST -H 'content-type: application/json' -d '{}' "$O/session?directory=$W" | jq -r .id)
note "cell $C up; data root $(jq -r .dataRoot "$out/where.json"); opencode serve, pid $(servepid); session $SID"
product=capture_extraction
case "$moment" in
X)
    ctl ".hold={capture_extraction:{ms:$PH,times:1}}"
    turn "$RULE"
    note "the answer of the turn that states the rule: HTTP $(cat "$out/last-code.txt"), $(jq -c '.info | {cost, tokens, finish}' "$out/last-answer.json")"
    waitmeter capture_extraction arrived 1 60 >> "$out/timeline.txt"
    note "the extraction's request stands at the supplier"
    settle=$((PH / 1000 + 12))
    ;;
A)
    product=context_researcher
    turn "$RULE"
    waitmeter capture_extraction answered 1 60 >> "$out/timeline.txt"
    books before
    ctl ".hold={context_researcher:{ms:$PH,times:5}}"
    (curl -s --max-time 300 -o "$out/aug-answer.txt" -w '%{http_code} %{time_total}s' -X POST -H 'content-type: application/json' -d '{"command":"eidnara-aug","arguments":"Which prefix do temporary files take here?"}' "$O/session/$SID/command?directory=$W" > "$out/aug-code.txt" 2>&1 &)
    waitmeter context_researcher arrived 1 60 >> "$out/timeline.txt"
    note "the researcher's request stands at the supplier"
    settle=$((PH / 1000 + 12))
    [ "$settle" -gt 75 ] && settle=75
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
    books before
    settle=$((PH / 1000 + 12))
    ;;
F)
    product=history_summarizer_fold
    turn "$RULE"
    for n in 2 3 4 5 6 7; do turn "filler turn $n: $BALLAST"; done
    ctl ".harnessTurnInputTokens=27000"
    turn "the turn that fills the window: $BALLAST"
    books before
    ctl ".harnessTurnInputTokens=500 | .hold={history_summarizer_fold:{ms:$PH,times:1}, harness_turn:{ms:$TH,times:1}}"
    turn_bg "behind the full window: go on."
    waitmeter history_summarizer_fold arrived 1 60 >> "$out/timeline.txt"
    note "the fold's request stands at the supplier"
    settle=$((PH / 1000 + 15))
    ;;
esac
sleep 2
books during
CAP=$(jq -r '[.[] | select(.title=="eidnara-memory-capture")][0].id // empty' "$out/books-during.sessions.json")
CAPDIR=$(jq -r '[.[] | select(.title=="eidnara-memory-capture")][0].directory // empty' "$out/books-during.sessions.json")
if [ "$moment" = A ]; then # the researcher runs in a child session of the person's
    CAP=$(jq -r '.[0].id // empty' "$out/books-during.children.json")
    CAPDIR=$W
fi
note "session status of the server (GET /session/status): $(curl -s --max-time 10 "$O/session/status?directory=$W" | cut -c1-300); the product's session for the call: ${CAP:-none} in ${CAPDIR:-none}"
stage /sessions > "$out/sessions-before.json"
sids=$(jq -r 'map("sid=" + .) | join("&")' "$out/sessions-before.json")
note "ACT $act"
date -u +%Y-%m-%dT%H:%M:%S.%3NZ > "$out/act-time.txt"
case "$act" in
stats) ;;
abort)
    note "POST /session/<the person's>/abort: $(curl -s --max-time 30 -w ' HTTP %{http_code}' -X POST "$O/session/$SID/abort?directory=$W")"
    ;;
abortthenprompt)
    # The program cancels, reads the answer, and sends its next message at once.
    note "POST /session/<the person's>/abort: $(curl -s --max-time 30 -w ' HTTP %{http_code}' -X POST "$O/session/$SID/abort?directory=$W")"
    turn "A new question, sent behind the cancel: which linter runs here?"
    note "the new message's answer: HTTP $(cat "$out/last-code.txt"), $(jq -c '.info | {tokens, finish, error}' "$out/last-answer.json" | cut -c1-200)"
    ;;
abortown)
    note "POST /session/<the product's>/abort: $(curl -s --max-time 30 -w ' HTTP %{http_code}' -X POST "$O/session/$CAP/abort?directory=$CAPDIR")"
    ;;
deleteown)
    note "DELETE /session/<the product's>: $(curl -s --max-time 30 -w ' HTTP %{http_code}' -X DELETE "$O/session/$CAP?directory=$CAPDIR")"
    ;;
term)
    kill -TERM "$(servepid)"
    note "SIGTERM to the server"
    ;;
esac
sleep 3
note "3 s behind the act: server $(kill -0 "$(servepid)" 2> /dev/null && echo alive || echo gone); the product's call at the supplier: $(jq -c "select(.purpose==\"$product\") | [.seq, .outcome, .ms, .callerGoneMs]" "$out/meter.jsonl" | tr '\n' ' ')"
stage "/read?label=act&$sids" > /dev/null
sleep "$settle"
note "settled, $settle s later: server $(kill -0 "$(servepid)" 2> /dev/null && echo alive || echo gone); the product's call: $(jq -c "select(.purpose==\"$product\") | [.seq, .outcome, .ms, .callerGoneMs, .resendOfSeq]" "$out/meter.jsonl" | tr '\n' ' ')"
[ -f "$out/aug-code.txt" ] && note "the /eidnara-aug command's answer: HTTP $(cat "$out/aug-code.txt"); body: $(cut -c1-400 "$out/aug-answer.txt")"
[ -f "$out/bg-code.txt" ] && note "the held turn's answer: HTTP $(cat "$out/bg-code.txt"); $(jq -c '.info | {cost, tokens, finish, error}' "$out/bg-answer.json" 2> /dev/null | cut -c1-400)"
stage "/read?label=settled&$sids" > /dev/null
ctl '.hold={} | .harnessTurnInputTokens=500'
if ! kill -0 "$(servepid)" 2> /dev/null; then
    serve
    note "opencode serve started again, pid $(servepid)"
    sleep 5
fi
books settled
turn "after that: go on."
note "the later turn: HTTP $(cat "$out/last-code.txt"), $(jq -c '.info | {cost, tokens, finish, error}' "$out/last-answer.json" | cut -c1-300)"
sleep 25
books later
status later
curl -s --max-time 20 "$O/session/$SID/message?directory=$W" | jq -c '[.[] | select(.info.role=="user") | ([.parts[] | select(.type=="text" and (.synthetic != true)) | .text] | join(" ") | .[0:60])]' > "$out/messages-later.json" 2> /dev/null
note "the session's user messages in order (GET /session/<id>/message): $(cat "$out/messages-later.json")"
stage /sessions > "$out/sessions-later.json"
sids2=$(jq -r 'map("sid=" + .) | join("&")' "$out/sessions-later.json")
stage "/read?label=later&$sids2" > /dev/null
meter > "$out/meter.tsv"
grep -o '"type":"session\.[a-z]*"' "$out/global-event.sse" | sort | uniq -c | tr '\n' ' ' > "$out/global-session-events.txt"
note "session events on /global/event: $(cat "$out/global-session-events.txt")"
note "later read; cell ends"
kill -"${ENDSIG:-TERM}" "$(servepid)" 2> /dev/null # the server's end: SIGTERM, or the signal that ENDSIG names
kill "$(cat "$out/harness-sse.pid")" 2> /dev/null
sleep 2
$here/down.sh "$C" >> "$out/timeline.txt" 2>&1
