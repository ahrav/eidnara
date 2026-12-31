#!/bin/sh
# Seat h446: one cell at a terminal. The harness runs in a tmux pane of its own (150 columns, 45 rows), a program
# types as a person types, and the pane's text is kept at each moment (`screen-<moment>.txt`). After seat h280's
# hand-driven cells. One typed rule, an idle wait, a second typed rule; the list and the supplier's rule as in
# pi-chain.sh.
#   S=<scratch> RUNS=<dir> outside/h446-usability/tui-chain.sh <pi|oc> <state> <base-port> [name-suffix]
# IDLE (seconds of the idle wait, 180) can be set from outside.
set -u
h=$1
state=$2
port=$3
C=$h-T-$state${4:-}
export C
here=outside/h446-usability
out=$RUNS/$C
export TMPDIR=$S/t
mkdir -p "$TMPDIR"
MA=us.anthropic.claude-haiku-4-5-20251001-v1:0
MB=${MB:-us.anthropic.claude-sonnet-4-6}
CONFIG=${CONFIG:-$(jq -cn --arg a "amazon-bedrock/$MA" --arg b "amazon-bedrock/$MB" '{history_summarizer:{model:$a,fallback_models:[$b]},context_researcher:{disable:false,model:$a,fallback_models:[$b]}}')}
case "$state" in
noaccess) R='{"fail":{"status":403,"type":"AccessDeniedException","message":"You don'"'"'t have access to the model with the specified model ID."}}' ;;
throttle) R='{"fail":{"status":429,"type":"ThrottlingException","message":"Too many requests, please wait before trying again."}}' ;;
*) R=null ;;
esac
CONTROL=${CONTROL:-$(jq -cn --arg m "$MA" --argjson r "$R" 'if $r == null then {} else {byModel:{($m):$r}} end')}
harness=pi
[ "$h" = oc ] && harness=opencode
[ "$h" = oc ] && export STAGE_FLAGS=--with-tui
$here/up.sh "$harness" "$C" "$port" "$CONTROL" "$CONFIG" || exit 1
D=unused
. $here/lib.sh
T="$CLEAN tmux -S $S/tmux-$C.sock"
own() {
    jq -r 'select(.purpose != null and .purpose != "harness_turn" and .purpose != "harness_title" and .outcome != "arrived") | [.seq, .purpose, (.model // "-" | if test("haiku") then "A" elif test("sonnet") then "B" else . end), .caller, .outcome, (.status // "-"), (.start|.[11:23]), (.ms // "-"), (.callerGoneMs // "-"), ("rules:" + ((.rulesRead // []) | map(tostring) | join(",")))] | @tsv' "$out/meter.jsonl"
}
screen() { $T capture-pane -p -t "$C" | grep -v '^[[:space:]]*$'; }
shot() { # shot <moment>: the pane's text, and its lines that speak of Eidnara or of memory
    screen > "$out/screen-$1.txt"
    note "screen ($1), lines of Eidnara or memory: $(grep -i -E 'eidnara|memory|capture' "$out/screen-$1.txt" | sed 's/  */ /g' | cut -c1-260 | tr '\n' '|')"
}
say() {
    $T send-keys -t "$C" -l "$1"
    sleep 0.4
    $T send-keys -t "$C" Enter
}
$T new-session -d -s "$C" -x 150 -y 45 "sh $out/launch.sh"
note "cell $C up at a terminal of 150 by 45; list of models: $CONFIG; supplier's rule: $CONTROL"
sleep "${DRAW:-10}"
shot start
say "Standing rule 1: Keep every temporary file out of the repository."
waitmeter harness_turn answered 1 60 >> "$out/timeline.txt"
sleep 4
shot after-rule-1
note "the product's requests behind rule 1: $(own | cut -f2,3,5,6,7,10 | tr '\t' ' ' | tr '\n' '|')"
if [ "${KIND:-wait}" = aug ]; then
    # The person's own stop key while `/eidnara-aug`'s researcher stands at the list's first model.
    say "/eidnara-aug Which prefix do temporary files take here?"
    waitmeter context_researcher arrived 1 30 >> "$out/timeline.txt"
    sleep 3
    shot aug-waiting
    note "the researcher's request to the list's first model stands at the supplier; Escape is pressed"
    $T send-keys -t "$C" Escape
    sleep 2
    shot aug-escape-2s
    sleep "${AFTER:-40}"
    shot aug-later
    note "behind Escape: $(own | cut -f2,3,5,6,7,8 | tr '\t' ' ' | tr '\n' '|')"
    note "harness turns at the supplier: $(jq -c 'select(.purpose=="harness_turn") | [.seq, (.start|.[11:23]), .lastUser0[0:50]]' "$out/meter.jsonl" | tr '\n' ' ')"
    own > "$out/own.tsv"
    meter > "$out/meter.tsv"
    note "cell ends"
    $T kill-session -t "$C" 2> /dev/null
    $T kill-server 2> /dev/null
    rm -f "$S/tmux-$C.sock"
    sleep 2
    $here/down.sh "$C" >> "$out/timeline.txt" 2>&1
    exit 0
fi
sleep "${IDLE:-180}"
shot idle
note "behind ${IDLE:-180} s with nothing typed: $(own | cut -f2,3,5,6,7,10 | tr '\t' ' ' | tr '\n' '|')"
say "Standing rule 2: Run the linter before every commit."
waitmeter harness_turn answered 2 60 >> "$out/timeline.txt"
sleep 6
shot after-rule-2
note "behind rule 2: $(own | cut -f2,3,5,6,7,10 | tr '\t' ' ' | tr '\n' '|')"
own > "$out/own.tsv"
meter > "$out/meter.tsv"
note "cell ends"
$T kill-session -t "$C" 2> /dev/null
$T kill-server 2> /dev/null
rm -f "$S/tmux-$C.sock"
sleep 2
$here/down.sh "$C" >> "$out/timeline.txt" 2>&1
