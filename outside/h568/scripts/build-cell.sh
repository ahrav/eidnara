#!/bin/sh
# Outside seat h568: makes one copy (stage build) under a roots directory, with its log beside the others.
# usage: build-cell.sh <scratch> <roots name> <size> <history>
S="${1:?}"; ROOTS="${2:?}"; SIZE="${3:?}"; HISTORY="${4:?}"
LABEL=$(printf '%s' "$HISTORY" | tr ':' '-')
export H568_BIN="$HOME/research/outside/tip-bin/eidnara-host-6925c2742b-debug-assertions"
export H568_ROOTS="$S/$ROOTS" H568_STAGE=build H568_SIZES="$SIZE" H568_HISTORIES="$HISTORY"
mkdir -p "$S/$ROOTS" || exit 1
LOG="$S/build-$ROOTS-$SIZE-$LABEL.log"
"$HOME/research/outside/h568-bin/portable_build-b" h568_copies --ignored --nocapture --test-threads=1 > "$LOG" 2>&1
echo "exit $?" >> "$LOG"
date -u +%H:%M:%S >> "$LOG"
