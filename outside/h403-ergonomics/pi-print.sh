#!/bin/sh
# Seat h403: Pi's print mode and its JSON mode, as a script runs them, for the README's sentences on them:
# `/eidnara-aug` and `/eidnara-status` typed as the prompt, and N runs of `pi -p "<text>"` with an extraction that the
# supplier answers after EXMS ms.
#   S=<scratch> RUNS=<dir> [N=4] [EXMS=4000] outside/h403-ergonomics/pi-print.sh <base-port> [name-suffix]
set -u
port=$1
C=pi-print${2:-}
export C
here=outside/h403-ergonomics
out=$RUNS/$C
N=${N:-4}
EXMS=${EXMS:-4000}
$here/up.sh pi "$C" "$port" || exit 1
D=unused
. $here/lib.sh
one() { # one <name> <args...>: a run of the harness to its end, with its output, its error stream and its status
    n=$1
    shift
    t0=$(date +%s%3N)
    $CLEAN sh "$out/launch.sh" "$@" > "$out/$n.out" 2> "$out/$n.err" < /dev/null
    code=$?
    t1=$(date +%s%3N)
    note "$n ($*): exit $code after $((t1 - t0)) ms; stdout $(wc -c < "$out/$n.out") bytes; stderr: $(head -c 600 "$out/$n.err" | tr '\n' '|'); requests at the supplier so far: $(jq -r 'select(.outcome!="arrived" and .outcome!="listening") | .purpose + ":" + .outcome' "$out/meter.jsonl" | sort | uniq -c | tr '\n' ' ')"
}
note "cell $C up"
one aug-print -p "/eidnara-aug Which prefix do temporary files take here?"
one aug-json --mode json "/eidnara-aug Which prefix do temporary files take here?"
one status-print -p "/eidnara-status"
note "the first lines of the status that print mode gave: $(head -c 400 "$out/status-print.out" | tr '\n' '|')"
ctl ".hold={capture_extraction:{ms:$EXMS,times:100000}}"
i=0
while [ $i -lt "$N" ]; do
    i=$((i + 1))
    one "print$i" -p "Standing rule $i: Keep every file of kind zq$i out of the repository."
done
meter > "$out/meter.tsv"
note "cell ends"
$here/down.sh "$C" >> "$out/timeline.txt" 2>&1
