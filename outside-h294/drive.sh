#!/bin/bash
# One case of the outside seat h294's harness: the run role under the cutter, then the check role over what it left.
#   drive.sh <name> <operations> <grant: 0|1> [cutter's arguments: --cut N | --cut-match S --nth K | --hold N | --hold-match S --nth K] [--resume]
# Keeps trace.log, run.txt, check.json and the two roles' output under c/<name>, and removes the data root.
S=${H294_HOME:?the directory that holds cutter, the test binary (wl2) and the cases}
BIN=${H294_BIN:-$S/wl2}
C=${H294_CASES:-$S/c}
name=$1; ops=$2; grant=$3; shift 3
case=$C/$name
rm -rf "$case"; mkdir -p "$case"
echo "$grant" > "$case/seed"
export H294_CASE=$case H294_OPS=$ops H294_WAIT_MS=1500
[ "$grant" = 1 ] && export H294_GRANT=1
extra=("$@")
case " $* " in *" --hold"*) extra+=(--held "$case/held" --release "$case/release" --hold-ms 9000);; esac
timeout 180 "${H294_CUTTER:-$S/cutter}" --root "$case/d" --arm "$case/arm" --log "$case/trace.log" "${extra[@]}" -- "$BIN" --ignored --exact outside_h294_cuts::h294_run --nocapture > "$case/run.out" 2>&1
echo $? > "$case/run.exit"
if [ -n "$H294_KEEP" ]; then cp -a "$case/d" "$case/d.killed"; fi
timeout 400 "$BIN" --ignored --exact outside_h294_cuts::h294_check --nocapture > "$case/check.out" 2>&1
echo $? > "$case/check.exit"
[ -n "$H294_KEEP" ] || rm -rf "$case/d" "$case/w2" "$case/d.aside"
