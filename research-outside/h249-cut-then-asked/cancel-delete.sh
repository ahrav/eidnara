#!/bin/bash
# cancel-delete.sh ROOT WORKSPACE WORD DELAY SIGNAL: a person starts the delete of a large workspace and presses the
# cancel key (SIGNAL to the command) DELAY later; the count of that workspace's rows that still hold text is read
# every 50 ms from the kernel store, before, at and behind the cancel.
. "$HOME/research/outside/lib.sh"
R=$1; WS=$2; WORD=$3; D=$4; SIG=$5; T=$S/cancel-delete.$$
t0=$(date +%s%N); ms() { echo $(( ($(date +%s%N) - t0) / 1000000 )); }
echo "$(ms) ms: before: rows that hold the word (all|live) = $(rows_with "$R" "$WORD")"
# SIGINT is given its default action again: a background job of a shell without job control starts with it ignored.
( trap - INT; exec env -i PATH=/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$R" "$H" workspace delete-memory --workspace "$WS" --operator me ) > "$T.out" 2> "$T.err" &
pid=$!; t0=$(date +%s%N)
nap "$D"
if kill -"$SIG" "$pid" 2>/dev/null; then echo "$(ms) ms: SIG$SIG sent to the delete command"; else echo "$(ms) ms: the command had ended before the signal"; fi
wait "$pid"; st=$?; echo "$(ms) ms: the command ended with status $st; its standard output: [$(cat "$T.out")]; its standard error: [$(cat "$T.err")]"
for n in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 22 24 26 28 30 35 40 50 60; do
  echo "$(ms) ms: rows that hold the word (all|live) = $(rows_with "$R" "$WORD")"
  sleep 0.05
done
