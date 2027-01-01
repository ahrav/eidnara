#!/bin/sh
# Outside seat h568: one restart of a host of <size> records by each way, on the tip's build and on the prototype's.
# usage: restart-runs.sh <scratch> <size> <label>
S="${1:?}"; SIZE="${2:?}"; L="${3:?}"
TIP="$HOME/research/outside/tip-bin/eidnara-host-6925c2742b-debug-assertions"
PROTO="$HOME/research/outside/proto-bin/eidnara-host-proto2-debug-assertions"
T="$HOME/research/outside/h568-bin/portable_build-j"
LOG="$S/restart-$SIZE-$L.log"
: > "$LOG"
for arm in "tip journal" "tip again" "proto journal" "proto again" "proto pass"; do
  set -- $arm
  if [ "$1" = tip ]; then BIN="$TIP"; else BIN="$PROTO"; fi
  echo "ARM $1 $2" >> "$LOG"
  H568_BIN="$BIN" H568_SIZES="$SIZE" H568_WAY="$2" "$T" h568_restart --ignored --nocapture --test-threads=1 >> "$LOG" 2>&1
  echo "exit $?" >> "$LOG"
done
date -u +%H:%M:%S >> "$LOG"
