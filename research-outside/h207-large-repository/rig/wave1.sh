#!/bin/bash
# Seat h207: the cells of the table, started 12 seconds apart. Every cell has a root, a data root and a daemon of its own.
S=/data/tsw/tmp/h207.6BKA4e
cd /home/tsw/research/outside/rig
for repo in r100kd r100k r10k r100; do
  for harness in pi oc; do
    for set in default all; do
      ./run-cell.sh $S/c/$harness-$repo-$set H207_REPO=$repo H207_HARNESS=$harness H207_SET=$set H207_IDLE_S=600
      sleep 12
    done
  done
done
for repo in r100kd r100; do
  for harness in pi oc; do
    ./run-cell.sh $S/c/$harness-$repo-none H207_REPO=$repo H207_HARNESS=$harness H207_SET=none H207_IDLE_S=600
    sleep 12
  done
done
echo WAVE1-LAUNCHED
