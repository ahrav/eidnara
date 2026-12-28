#!/bin/bash
# Seat h207: OpenCode and Pi alone (no plugin), three runs at 100 files and at 100,000, two cells at a time: the control for the second session's first request.
S=/data/tsw/tmp/h207.6BKA4e
cd /home/tsw/research/outside/rig
for rep in 1 2 3; do
  pids=""
  for repo in r100 r100kd; do
    taskset -c 0-71 ./run-cell.sh $S/c/w5-oc-$repo-none-$rep H207_REPO=$repo H207_HARNESS=oc H207_SET=none H207_IDLE_S=0 H207_TURNS=0 H207_CHURN=0 H207_CHURN_WAIT_S=0
    pids="$pids $(cat $S/c/w5-oc-$repo-none-$rep.pid)"
  done
  for pid in $pids; do tail --pid=$pid -f /dev/null; done
done
echo WAVE5-DONE
