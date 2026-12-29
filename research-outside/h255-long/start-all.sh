#!/bin/bash
# start-all.sh NAME [NAME=VALUE ...]: the ten arms of one build, side by side, each on a root of its own.
R=/data/tsw/tmp/h255.7hgr0P/r; T=$1; shift
D=/home/tsw/research/outside/rig
COMMON="H255_TURNS=2000 H255_EVERY=100 H255_THINK_MS=1000 H255_DAEMON_RESTARTS=1000"
EACH=100,200,300,400,500,600,700,800,900,1000,1100,1200,1300,1400,1500,1600,1700,1800,1900
for h in pi oc; do
  $D/run.sh $R/$T-$h-on-a H255_HARNESS=$h H255_ARM=on $COMMON H255_HARNESS_RESTARTS=700,1400 "$@"
  $D/run.sh $R/$T-$h-on-b H255_HARNESS=$h H255_ARM=on $COMMON H255_HARNESS_RESTARTS=700,1400 "$@"
  $D/run.sh $R/$T-$h-off H255_HARNESS=$h H255_ARM=off $COMMON H255_HARNESS_RESTARTS=700,1400 "$@"
  $D/run.sh $R/$T-$h-on-r H255_HARNESS=$h H255_ARM=on $COMMON H255_HARNESS_RESTARTS=$EACH "$@"
  $D/run.sh $R/$T-$h-off-r H255_HARNESS=$h H255_ARM=off $COMMON H255_HARNESS_RESTARTS=$EACH "$@"
done
