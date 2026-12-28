#!/bin/bash
# Seat h207: the same cells again, three times each and four at a time, for the spread of one build against itself.
S=/data/tsw/tmp/h207.6BKA4e
cd /home/tsw/research/outside/rig
for rep in 1 2 3; do
  for repo in r100 r100kd; do
    for harness in pi oc; do
      ./run-cell.sh $S/c/w2-$harness-$repo-default-$rep H207_REPO=$repo H207_HARNESS=$harness H207_SET=default H207_IDLE_S=120 H207_CLEAN_IDLE=1
      echo $(cat $S/c/w2-$harness-$repo-default-$rep.pid) >> $S/wave2.pids
    done
  done
  for pid in $(tail -4 $S/wave2.pids); do tail --pid=$pid -f /dev/null; done
done
for rep in 1 2 3; do
  for harness in pi oc; do
    ./run-cell.sh $S/c/w2-$harness-h1m-default-$rep H207_REPO=h1m H207_HARNESS=$harness H207_SET=default H207_IDLE_S=0 H207_TURNS=0 H207_CHURN=0 H207_CHURN_WAIT_S=0
    echo $(cat $S/c/w2-$harness-h1m-default-$rep.pid) >> $S/wave2.pids
  done
  for pid in $(tail -2 $S/wave2.pids); do tail --pid=$pid -f /dev/null; done
done
echo WAVE2-DONE
