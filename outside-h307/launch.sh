#!/bin/sh
# Seat h307: start one run in the background; its process id stands in <runs>/<name>.pid (after seat h297's launch.sh).
#   outside-h307/launch.sh <pi|opencode> <run-name> <base-port> [arguments of day.ts]
S=$(cat "$HOME/research/outside/scratch-path.txt")
RUNS=$S/runs
SCRATCH=$S
export RUNS SCRATCH
cd /data/tsw/checkout || exit 1
name=$2
rm -rf "$RUNS/$name"
mkdir -p "$RUNS/$name"
nohup outside-h307/run-one.sh "$@" > "$RUNS/$name/run.out" 2>&1 &
echo $! > "$RUNS/$name.pid"
