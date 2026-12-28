#!/bin/bash
# chain.sh LAB STEP...: runs the named steps of the lab LAB one behind the other and writes each result's head to <lab>/chain.log
S=$(cat /home/tsw/h184-scratch-path)
lab=$1; shift
for step in "$@"; do
  echo "== $step $(date -u +%H:%M:%S)" >> "$S/lab-$lab/chain.log"
  /home/tsw/research/outside/lab/run-step.sh "$lab" "${step%.ts}" "$step" 1500 1500 >> "$S/lab-$lab/chain.log" 2>&1
done
echo "== chain done $(date -u +%H:%M:%S)" >> "$S/lab-$lab/chain.log"
