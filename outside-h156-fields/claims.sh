#!/bin/bash
# The background claim slices behind a start and behind five stored statements, on a build that times each slice.
# Usage: claims.sh <data-root-name> <label>
root=$1; label=$2
. /home/tsw/research/outside/envx.sh "$root" install-instr2
cd "$S/proj" && eidnara daemon stop --json > /dev/null 2>&1
L=$XDG_DATA_HOME/.eidnara-coordination/eidnara.log
before=$(wc -l < "$L")
eidnara daemon start --json > /dev/null 2>&1
cd /data/tsw/checkout/packages/e2e-tests
bun /home/tsw/research/outside/h156/first.ts pi $(date +%s%3N) > /dev/null
sleep 5
start=$(wc -l < "$L")
bun /home/tsw/research/outside/h156/claims.ts > /dev/null 2>&1
sleep 8
summ() { awk '{split($3,a,"="); ms=a[2]; n++; s+=ms; if (ms>mx) mx=ms} END {printf "slices %d, sum %.1f ms, longest %.1f ms", n, s, mx}'; }
echo "$label behind the start: $(sed -n "$((before + 1)),${start}p" "$L" | grep 'h156-profile claim_slice' | summ)"
echo "$label behind five stored statements: $(sed -n "$((start + 1)),\$p" "$L" | grep 'h156-profile claim_slice' | summ); slices of 20 ms or more: $(sed -n "$((start + 1)),\$p" "$L" | grep 'h156-profile claim_slice' | awk '{split($3,a,"="); if (a[2] >= 20) printf "%s ", a[2]}')"
cd "$S/proj" && eidnara daemon stop --json > /dev/null 2>&1
