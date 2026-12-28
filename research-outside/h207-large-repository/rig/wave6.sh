#!/bin/bash
# Seat h207: OpenCode's start read every 25 ms: alone, with the tip's plugin and with the prototype's, three runs each
# at two commits and at a million, three cells at a time.
S=/data/tsw/tmp/h207.6BKA4e
cd /home/tsw/research/outside/rig
for rep in 1 2 3; do
  for repo in r100 h1m; do
    pids=""
    for build in none tip proto; do
      inst=$S/inst; [ $build = proto ] && inst=$S/inst-proto2
      set=default; [ $build = none ] && set=none
      taskset -c 0-71 ./run-cell.sh $S/c/w6-oc-$repo-$build-$rep H207_REPO=$repo H207_HARNESS=oc H207_SET=$set H207_INST=$inst H207_IDLE_S=0 H207_TURNS=0 H207_CHURN=0 H207_CHURN_WAIT_S=0
      pids="$pids $(cat $S/c/w6-oc-$repo-$build-$rep.pid)"
    done
    for pid in $pids; do tail --pid=$pid -f /dev/null; done
  done
done
echo WAVE6-DONE
