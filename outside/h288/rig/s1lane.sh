#!/bin/bash
# s1lane.sh <lane> <port> <count> <harness> <place> <build> ...: runs s1only.ts count times for each triple.
S=/data/tsw/tmp/h288.RugW
lane=$1; port=$2; count=$3; shift 3
cd $S/rig
while [ $# -ge 3 ]; do
  for n in $(seq 1 $count); do
    cell="s1-$1-$2-$3-$lane$n"; base=h; [ "$3" = tip ] && base=h-tip
    $S/rig/mkhome.sh "$cell" $base > /dev/null
    timeout 120 /usr/bin/bun s1only.ts $lane $port $1 $2 $3 $lane$n
  done
  shift 3
done
echo LANE-DONE
