#!/bin/sh
# Outside seat h568: reads copies that stage build left under a roots directory, one after the other, into one log.
# usage: measure-cells.sh <scratch> <log name> <roots name> <size> <histories> [<roots name> <size> <histories> ...]
# The copies stay (H568_KEEP) and no request writes (H568_NO_WRITES), so that a copy can be read again.
S="${1:?}"; LOG="$S/${2:?}"; shift 2
export H568_BIN="$HOME/research/outside/tip-bin/eidnara-host-6925c2742b-debug-assertions"
export H568_STAGE=measure H568_KEEP=1 H568_NO_WRITES=1
: > "$LOG"
while [ "$#" -ge 3 ]; do
  export H568_ROOTS="$S/$1" H568_SIZES="$2" H568_HISTORIES="$3"
  shift 3
  "$HOME/research/outside/h568-bin/portable_build-k" h568_copies --ignored --nocapture --test-threads=1 >> "$LOG" 2>&1
  echo "exit $?" >> "$LOG"
done
date -u +%H:%M:%S >> "$LOG"
