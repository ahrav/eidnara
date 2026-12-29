#!/bin/sh
# Seat h280: one cell, an act at a moment, in front of the harness's own terminal interface.
#   S=<scratch> RUNS=<dir> outside-h280/cell.sh <pi|opencode> <F|X|A|R> <act> <base-port> [nap-seconds] [name-suffix]
# Moments: F a fold's summary stands at the supplier; X capture's extraction stands there; A `/eidnara-aug` stands
# there; R a session review stands there. Acts: esc, close, kill, new, model, sleep, net, none (set up and leave),
# and `late-<act>`: the same act in the second behind the answer of the product's call.
set -u
harness=$1
moment=$2
act=$3
port=$4
nap=${5:-600}
name=$harness-$moment-$act${6:-}
. outside-h280/h.sh
out=$RUNS/$name
C=$name
cfg='{}'
[ "$moment" = R ] && cfg='{"memory_reviewer":{"enabled":true}}'
outside-h280/cell-up.sh "$harness" "$name" "$port" '{}' "$cfg" || exit 1
note() { printf '%s %s\n' "$(date -u +%H:%M:%S.%3N)" "$*" >> "$out/timeline.txt"; }
shot() { screen "$C" > "$out/screen-$1.txt" 2>/dev/null; }
ocport=$(jq -r .ocPort "$out/where.json")
workdir=$(jq -r .workdir "$out/where.json")
home=$(dirname "$workdir")
MODEL=us.anthropic.claude-haiku-4-5-20251001-v1:0
hpids() { # the harness's own process: what the terminal's shell started
    pp=$($T display-message -p -t "$C" '#{pane_pid}' 2>/dev/null)
    [ -n "$pp" ] && pgrep -P "$pp"
}
tree() { # tree <pid>: a process and everything below it
    echo "$1"
    for child in $(pgrep -P "$1" 2>/dev/null); do tree "$child"; done
}
procs() { # what is left of the cell: the daemon and its children, and what the terminal ran before the act
    for p in $watch $(for q in $(pgrep -P "$(cat "$out/stage.pid")"); do tree "$q"; done); do echo "$p"; done | sort -u | tr "\n" "," | sed "s/,$//" | xargs -r ps -o pid=,ppid=,stat=,etime=,args= -p 2>/dev/null | cut -c1-170
}
api_turn() { # OpenCode alone: a turn of the lead-up through the interface's own server (a long paste stalls its input box)
    sid=$(curl -s --max-time 20 "http://127.0.0.1:$ocport/session?directory=$workdir" | jq -r '.[0].id')
    jq -n --arg t "$1" --arg m "$MODEL" '{model:{providerID:"amazon-bedrock",modelID:$m},parts:[{type:"text",text:$t}]}' |
        curl -s --max-time 120 -X POST -H 'content-type: application/json' -d @- "http://127.0.0.1:$ocport/session/$sid/message?directory=$workdir" > /dev/null
}
turns=0
typed() { # typed <text>: a typed turn, waited to its answer
    turns=$((turns + 1))
    say "$C" "$1"
    waitmeter "$C" harness_turn answered "$turns" 60 >> "$out/timeline.txt"
    sleep 1
}
filler() {
    turns=$((turns + 1))
    if [ "$harness" = pi ]; then say "$C" "$1"; else api_turn "$1"; fi
    waitmeter "$C" harness_turn answered "$turns" 90 >> "$out/timeline.txt"
    sleep 1
}
if [ "$harness" = pi ]; then waitscreen "$C" "eidnara:" 90; else waitscreen "$C" "Ask anything" 90; fi
sleep 2
shot start
note "cell $name up; data root $(jq -r .dataRoot "$out/where.json")"
RULE="Standing rule 1: Keep every temporary file out of the repository."
case "$act" in late-*) PH=20000 TH=40000 AH=10000 ;; *) PH=60000 TH=20000 AH=120000 ;; esac
AH=${AH_OVERRIDE:-$AH}
product=history_summarizer_fold
case "$moment" in
F)
    typed "$RULE"
    for n in 2 3 4 5 6 7; do filler "filler turn $n: $BALLAST"; done
    ctl "$C" ".harnessTurnInputTokens=${FILL_OVERRIDE:-27000}"
    filler "the turn that fills the window: $BALLAST"
    ctl "$C" ".harnessTurnInputTokens=500 | .hold={history_summarizer_fold:{ms:$PH,times:1}, harness_turn:{ms:$TH,times:1}}"
    say "$C" "behind the full window: go on."
    waitmeter "$C" history_summarizer_fold arrived 1 60 >> "$out/timeline.txt"
    note "the fold's request stands at the supplier"
    settle=75
    ;;
X)
    product=capture_extraction
    ctl "$C" ".hold={capture_extraction:{ms:$PH,times:1}}"
    say "$C" "$RULE"
    waitmeter "$C" capture_extraction arrived 1 60 >> "$out/timeline.txt"
    note "the extraction's request stands at the supplier"
    ctl "$C" ".hold.harness_turn={ms:$TH,times:1}"
    say "$C" "second turn: go on."
    waitmeter "$C" harness_turn arrived 1 30 >> "$out/timeline.txt"
    settle=75
    ;;
A)
    product=context_researcher
    typed "$RULE"
    waitmeter "$C" capture_extraction answered 1 60 >> "$out/timeline.txt"
    ctl "$C" ".hold={context_researcher:{ms:$AH,times:5}}"
    case "$act" in late-*) ctl "$C" ".hold.harness_turn={ms:$TH,times:1}" ;; esac
    say "$C" "/eidnara-aug Which prefix do temporary files take here?"
    waitmeter "$C" context_researcher arrived 1 60 >> "$out/timeline.txt"
    note "the researcher's request stands at the supplier"
    settle=135
    ;;
W)
    # The one wait the README names for Escape: the supplier states a request's size as its usage (no figure from the
    # control file), a large pasted message brings the conversation to the window's end, the daemon starts a summary
    # (held 80 s), and the request waits for it.
    ctl "$C" 'del(.harnessTurnInputTokens) | .hold={history_summarizer_fold:{ms:80000,times:1}}'
    typed "$RULE"
    if [ "$harness" = pi ]; then big=5000; else big=2500; fi
    if [ "$harness" = pi ]; then
        # Pi's first request is small, so the pasted message goes out and the summary starts with the message behind it.
        typed "a long pasted message: $(printf 'ballast words %.0s' $(seq 1 $big))"
        say "$C" "behind the pasted message: go on."
    else
        say "$C" "a long pasted message: $(printf 'ballast words %.0s' $(seq 1 $big))"
    fi
    waitmeter "$C" history_summarizer_fold arrived 1 60 >> "$out/timeline.txt"
    note "the summary's request stands at the supplier; harness turns at the supplier so far: $(jq -c 'select(.purpose=="harness_turn" and .outcome=="arrived")' "$out/meter.jsonl" | wc -l)"
    settle=95
    ;;
S)
    product=judging_run_sorting
    ctl "$C" ".hold={judging_run_sorting:{ms:$PH,times:1}}"
    i=0
    for what in "Keep every temporary file out of the repository" "Run the linter before every commit" "Keep every migration reversible" "Write one test for every bug that is fixed" "Keep module boundaries free of global state" "Log no customer text at any level" "Pin every dependency to an exact version" "Review every schema change with a second person" "Keep the changelog in the present tense" "Prefer plain functions to classes in new code" "Deploy from tagged commits alone" "Document every public function"; do
        i=$((i + 1))
        typed "Standing rule $i: $what, and name every file of that work with the prefix zq$i so that a later reader of the tree can tell at a glance which rule a file was written under."
        [ "$(jq -c 'select(.purpose=="judging_run_sorting" and .outcome=="arrived")' "$out/meter.jsonl" | wc -l)" -ge 1 ] && break
    done
    waitmeter "$C" judging_run_sorting arrived 1 180 >> "$out/timeline.txt"
    note "the sorting's request stands at the supplier"
    ctl "$C" ".hold.harness_turn={ms:$TH,times:1}"
    say "$C" "while the sorting runs: go on."
    waitmeter "$C" harness_turn arrived 1 30 >> "$out/timeline.txt"
    settle=75
    ;;
R)
    product=session_review
    typed "$RULE"
    typed "second turn of the first session: go on."
    waitmeter "$C" capture_extraction answered 1 60 >> "$out/timeline.txt"
    ctl "$C" ".hold={session_review:{ms:$PH,times:1}}"
    say "$C" "/new"
    sleep 3
    typed "Standing rule 2: Run the linter before every commit."
    (door "$C" "/review?ms=200000" > "$out/review-drain.txt" 2>&1 &)
    waitmeter "$C" session_review arrived 1 120 >> "$out/timeline.txt"
    note "the review's request stands at the supplier"
    ctl "$C" ".hold.harness_turn={ms:$TH,times:1}"
    say "$C" "while the review judges: go on."
    waitmeter "$C" harness_turn arrived 1 30 >> "$out/timeline.txt"
    settle=75
    ;;
esac
do=$act
case "$act" in
late-*)
    do=${act#late-}
    waitmeter "$C" "$product" answered 1 150 >> "$out/timeline.txt"
    sleep 0.2
    settle=30
    ;;
*)
    shot arrived
    sleep 2.5
    shot mid
    sleep 2.5
    ;;
esac
shot before
door "$C" /sessions > "$out/sessions-before.json"
sids=$(jq -r 'map("sid=" + .) | join("&")' "$out/sessions-before.json")
hp=$(hpids | tr '\n' ' ')
watch=$(for p in $hp; do tree "$p"; done | tr "\n" " ")
note "harness pids: $hp; sessions: $(jq -c . "$out/sessions-before.json")"
[ "$act" = none ] && { note "left standing for the hand"; exit 0; }
note "ACT $do"
date -u +%Y-%m-%dT%H:%M:%S.%3NZ > "$out/act-time.txt"
case "$do" in
esc)
    key "$C" Escape
    sleep 1
    shot esc1
    if grep -qi "again\|interrupt" "$out/screen-esc1.txt"; then
        key "$C" Escape
        note "Escape pressed a second time, as the screen asked"
    fi
    ;;
close) $T kill-session -t "$C" ;;
daemonstop) note "the daemon is asked to end (SIGTERM), as eidnara daemon stop asks it: $(door "$C" /terminate)" ;;
ctrlc)
    key "$C" C-c
    sleep 1
    shot ctrlc1
    ;;
kill) for p in $hp; do kill -TERM "$p"; done ;;
kill9) for p in $hp; do kill -KILL "$p"; done ;;
new) say "$C" "/new" ;;
model)
    if [ "$harness" = pi ]; then
        key "$C" C-p
    else
        say "$C" "/models"
        sleep 1.5
        shot models-dialog
        $T send-keys -t "$C" -l "Sonnet 5.6 (US)"
        sleep 1
        key "$C" Enter
        sleep 1.2
        shot variant-dialog
        key "$C" Enter
        note "the model chosen, then the variant Default in the dialog that follows"
    fi
    ;;
sleep)
    frozen="$(for p in $(pgrep -P "$(cat "$out/stage.pid")"); do tree "$p"; done) $(for p in $hp; do tree "$p"; done)"
    note "stopped (SIGSTOP): $(echo $frozen)"
    for p in $frozen; do kill -STOP "$p" 2>/dev/null; done
    sleep "$nap"
    for p in $frozen; do kill -CONT "$p" 2>/dev/null; done
    note "continued (SIGCONT) after $nap s"
    ;;
net)
    ctl "$C" '.netDown=true'
    sleep "$nap"
    shot net-down-end
    ctl "$C" '.netDown=false'
    note "the supplier is reachable again after $nap s"
    ;;
esac
sleep 3
shot after-3s
procs > "$out/processes-after-3s.txt"
door "$C" "/read?label=act&$sids" > /dev/null
if [ "$moment" = A ] && [ "$settle" -gt 40 ]; then
    sleep 20
    shot at-23s
    sleep 3
    shot at-26s
    sleep 3
    shot at-29s
    sleep $((settle - 26))
else
    sleep "$settle"
fi
shot settled
door "$C" "/read?label=settled&$sids" > /dev/null
procs > "$out/processes-settled.txt"
note "settled, $settle s behind the act"
# Later: what a person does next, and whether a stopped call comes again without a word.
ctl "$C" '.hold={} | .harnessTurnInputTokens=500'
case "$do" in
*)
    if ! $T has-session -t "$C" 2>/dev/null; then
        $T new-session -d -s "$C" -x 150 -y 45 "sh $out/launch.sh -c; echo EXITED \$? > $out/harness-exit2.txt"
        note "the harness opened again with -c (continue the last session)"
        sleep 15
        shot reopened
    fi
    ;;
esac
say "$C" "after that: go on."
sleep 30
shot later
door "$C" /sessions > "$out/sessions-later.json"
sids2=$(jq -r 'map("sid=" + .) | join("&")' "$out/sessions-later.json")
door "$C" "/read?label=later&$sids2" > /dev/null
[ "$moment" = F ] && { sleep 45; shot later2; door "$C" "/read?label=later2&$sids2" > /dev/null; }
if [ "$do" = daemonstop ]; then
    note "the daemon is started again: $(door "$C" /restart)"
    sleep 5
    say "$C" "after the restart: go on."
    sleep 40
    shot later3
    door "$C" "/read?label=later3&$sids2" > /dev/null
fi
note "later read; cell ends"
outside-h280/cell-down.sh "$name" >> "$out/timeline.txt" 2>&1
