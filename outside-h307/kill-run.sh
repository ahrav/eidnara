#!/bin/bash
# Seat h307: end one run of this seat's own and its children (the driver, the daemon, the harness, the meter).
# After seat h297's kill-run.sh.
S=$(cat "$HOME/research/outside/scratch-path.txt")
root=$(cat "$S/runs/$1.pid") || exit 1
desc() { echo "$1"; for c in $(pgrep -P "$1"); do desc "$c"; done; }
pids=$(desc "$root" | tr '\n' ' ')
kill $pids 2>/dev/null
sleep 2
kill -9 $pids 2>/dev/null
echo "ended $1: $pids"
