#!/bin/sh
# seat h260: the cost of a check with the final program (56 rules): warm three times at 1,000 and 50,000, then cold twice at 50,000.
# "cold" = every file of the root advised out of the page cache (dd iflag=nocache count=0, read-only opens), checked with fincore.
S=/data/tsw/tmp/h260.FVfAD5
C=/home/tsw/research/outside/h260/rootcheck
PATH=/opt/node/line-24/bin:$PATH
export PATH
cd "$C" || exit 1
run() { # label root
    /usr/bin/time -f "$1 wall=%es maxrss=%MkB" env TMPDIR="$S" bun rootcheck.ts "$2" --json > "$S/cost-last.json" 2> "$S/cost-last.err"
    tail -1 "$S/cost-last.err"
    jq -c '{rules: (.results|length), broken: .summary.broken, ms: (.summary.ms // .summary.elapsed_ms // null)}' "$S/cost-last.json" 2>/dev/null | cut -c1-200
}
evict() { # root
    find "$1" -type f -print0 | xargs -0 -P 16 -n 400 sh -c 'for f; do dd if="$f" iflag=nocache count=0 status=none; done' sh
    fincore --bytes "$1/eidnara/context/kernel/kernel.sqlite" 2>/dev/null | tail -1
}
echo "== warm, 1,000"; for i in 1 2 3; do run "m1000 warm $i" "$S/r/out/m1000"; done
echo "== warm, 50,000"; for i in 1 2 3; do run "m50000 warm $i" "$S/r/out/m50000"; done
echo "== cold, 50,000"; for i in 1 2; do evict "$S/r/out/m50000"; run "m50000 cold $i" "$S/r/out/m50000"; done
echo "== cold, 1,000"; for i in 1 2; do evict "$S/r/out/m1000"; run "m1000 cold $i" "$S/r/out/m1000"; done
echo "== warm again, 50,000"; run "m50000 warm 4" "$S/r/out/m50000"
echo COST-DONE
