#!/bin/sh
# Seat h403: `/eidnara-aug` typed into a run that ends by itself: `opencode run --format json --command eidnara-aug
# -- <prompt>`, a server and a session of its own, with a researcher that the supplier answers after RMS ms. The
# README says of this command that it "sends your prompt, and the agent's turn follows"; the cell says whether the
# turn follows inside such a run, and what the run prints.
#   S=<scratch> RUNS=<dir> [RMS=3000] outside/h403-ergonomics/oc-run-aug.sh <base-port> [name-suffix]
set -u
port=$1
C=oc-run-aug${2:-}
export C
here=outside/h403-ergonomics
out=$RUNS/$C
RMS=${RMS:-3000}
$here/up.sh opencode "$C" "$port" || exit 1
D=unused
. $here/lib.sh
ctl ".hold={context_researcher:{ms:$RMS,times:100}}"
note "cell $C up; the researcher is answered after $RMS ms"
one() { # one <name> <args...>
    n=$1
    shift
    t0=$(date +%s%3N)
    $CLEAN sh "$out/launch.sh" "$@" > "$out/$n.out" 2> "$out/$n.err" < /dev/null
    code=$?
    t1=$(date +%s%3N)
    note "$n ($*): exit $code after $((t1 - t0)) ms; lines of its output by type: $(jq -r '.type' "$out/$n.out" 2> /dev/null | sort | uniq -c | tr '\n' ' '); its text: $(jq -r 'select(.type=="text") | .part.text // .text // empty' "$out/$n.out" 2> /dev/null | head -c 200 | tr '\n' '|'); its error: $(jq -r 'select(.type=="error") | .error' "$out/$n.out" 2> /dev/null | head -c 300 | tr '\n' '|'); stderr: $(head -c 300 "$out/$n.err" | tr '\n' '|'); requests at the supplier so far: $(jq -r 'select(.outcome!="arrived" and .outcome!="listening") | .purpose + ":" + .outcome' "$out/meter.jsonl" | sort | uniq -c | tr '\n' ' ')"
}
one plain run --format json "Standing rule 1: Keep every temporary file out of the repository."
one aug run --format json --command eidnara-aug -- "Which prefix do temporary files take here?"
one aug2 run --format json --command eidnara-aug -- "Which linter runs here?"
meter > "$out/meter.tsv"
note "OpenCode's sessions behind the runs: $($CLEAN sh "$out/launch.sh" session list --format json 2> /dev/null | sed 's/\x1b\[[0-9;]*[A-Za-z]//g' | jq -c '[.[] | .title]' 2> /dev/null)"
note "cell ends"
$here/down.sh "$C" >> "$out/timeline.txt" 2>&1
