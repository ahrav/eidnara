#!/bin/bash
# The run role under the cutter, then the probe role over what it left: probe.sh <name> <operations> <grant> <cutter's arguments>
S=${H294_HOME:?the directory that holds cutter, the test binary (wl2) and the cases}
BIN=${H294_BIN:-$S/wl5}
name=$1; ops=$2; grant=$3; shift 3
case=$S/cq/$name
rm -rf "$case"; mkdir -p "$case"
export H294_CASE=$case H294_OPS=$ops
[ "$grant" = 1 ] && export H294_GRANT=1
extra=("$@"); case " $* " in *" --hold"*) extra+=(--held "$case/held" --release "$case/release" --hold-ms 9000);; esac
timeout 180 "$S/cutter" --root "$case/d" --arm "$case/arm" --log "$case/trace.log" "${extra[@]}" -- "$BIN" --ignored --exact outside_h294_cuts::h294_run --nocapture > "$case/run.out" 2>&1
echo $? > "$case/run.exit"
timeout 400 "$BIN" --ignored --exact outside_h294_cuts::h294_probe --nocapture > "$case/probe.out" 2>&1
echo $? > "$case/probe.exit"
