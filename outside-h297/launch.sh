#!/bin/sh
# Seat h297: start one run in the background; its process id stands in <runs>/<name>.pid.
#   outside-h297/launch.sh <pi|opencode> <run-name> <base-port> [arguments of day.ts]
S=/data/tsw/tmp/h297.dUkrDc
RUNS=$S/runs
SCRATCH=$S
export RUNS SCRATCH
cd /data/tsw/checkout || exit 1
name=$2
rm -rf "$RUNS/$name"
mkdir -p "$RUNS/$name"
nohup outside-h297/run-one.sh "$@" > "$RUNS/$name/run.out" 2>&1 &
echo $! > "$RUNS/$name.pid"
