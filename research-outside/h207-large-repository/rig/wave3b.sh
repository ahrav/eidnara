#!/bin/bash
# Seat h207: the tip's install beside the prototype's last build, three runs on the two long histories, four cells at a time.
S=/data/tsw/tmp/h207.6BKA4e
cd /home/tsw/research/outside/rig
batch() {
  repo=$1; rep=$2
  pids=""
  for harness in pi oc; do
    for build in tip proto; do
      inst=$S/inst; [ $build = proto ] && inst=$S/inst-proto2
      taskset -c 0-71 ./run-cell.sh $S/c/w4-$harness-$repo-$build-$rep H207_REPO=$repo H207_HARNESS=$harness H207_SET=default H207_INST=$inst H207_NOTE=1 H207_IDLE_S=0 H207_TURNS=0 H207_CHURN=0 H207_CHURN_WAIT_S=0
      pids="$pids $(cat $S/c/w4-$harness-$repo-$build-$rep.pid)"
    done
  done
  for pid in $pids; do tail --pid=$pid -f /dev/null; done
}
for rep in 1 2 3; do batch h1m $rep; batch h3m $rep; done
batch r100 1
echo WAVE3B-DONE
