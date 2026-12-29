#!/bin/bash
# seed-big.sh ROOT WORKSPACE COUNT WORD: COUNT memories that hold WORD in one workspace, eight puts at a time.
. "$HOME/research/outside/lib.sh"
R=$1; WS=$2; N=$3; WORD=$4
[ -f "$R.pid" ] && kill -0 "$(cat "$R.pid")" 2>/dev/null || start_daemon "$R" > /dev/null; wait_store "$R"
export -f envrun host put_stmt; export S H R WS WORD
seq 1 "$N" | xargs -P 8 -I{} bash -c 'host "$R" gateway --seed "$(put_stmt "$WS" "big{}" "the $WORD rule number {} of the large workspace")" > /dev/null 2>&1 || echo "failed {}"'
rows_with "$R" "$WORD"
