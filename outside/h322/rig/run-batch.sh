#!/bin/sh
# run-batch.sh <harness: pi|oc> <arm> <listfile>: each line "<cell> <tag> <kills>"; runs the lines in parallel, at most $PAR at once.
# A cell's directory is removed behind its day; the last lines of each strace record are kept under kept-records/.
S=${H322_SCRATCH:?the scratch directory that holds the cells and out/}
H=$1; ARM=$2; LIST=$3; PAR=${PAR:-24}
cd "$(git rev-parse --show-toplevel)"
i=0
while read -r cell tag kills; do
    [ -z "$cell" ] && continue
    mkdir -p "$S/$cell/home"
    (env -i PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin:$HOME/.local/bin HOME="$S/$cell/home" RUSTUP_HOME=$HOME/.rustup CARGO_HOME=$HOME/.cargo TMPDIR="$S/$cell" H322_KEEP="${KEEP:-0}" H322_FULL="${FULL:-0}" H322_DUMP="${DUMP:-0}" H322_WINDOW="${WINDOW:-30000}" H322_PSIGNAL="${PSIGNAL:-SIGKILL}" H322_ACTS="${ACTS:-}" H322_AWAIT="${AWAIT:-240}" H322_REAL="${REAL:-0}" H322_STEPBACK="${STEPBACK:-0}" H322_GATEWAY="${GATEWAY:-}" H322_GATEWAY_TRACE="${GATEWAY_TRACE:-write}" H322_GATEWAY_RECORDS="${RECORDS:-0}" H322_PI_INSTALL="$S/pi-install" timeout 900 bun "outside/h322/rig/day-$H.ts" "$tag" "$S/out" "$ARM" "$kills" > "$S/$cell.log" 2>&1; echo "exit=$?" >> "$S/$cell.log"
     mkdir -p "$S/kept-records/$cell"; for r in "$S/$cell"/records/strace.*.txt; do [ -f "$r" ] && tail -n 40 "$r" > "$S/kept-records/$cell/$(basename "$r")"; done
     if [ "${KEEP:-0}" = "1" ]; then rm -rf "$S/$cell/home"; else rm -rf "$S/$cell"; fi) &
    i=$((i+1))
    if [ $((i % PAR)) -eq 0 ]; then wait; fi
done < "$LIST"
wait
echo "batch done: $i cells"
