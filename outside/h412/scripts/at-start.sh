#!/bin/bash
# Stops the tip's real daemon, starts it again in the background, and starts the task named by $1 again and again, with
# nothing between two starts, until one ends with 0. $2 is the state file, $3 the number of rounds.
S=/data/tsw/tmp/h412.3Lvk
T=$1; state=$2; rounds=${3:-3}
G=/data/tsw/checkout/target/debug/eidnara-host
cd "$S/t" || exit 9
for round in $(seq 1 "$rounds"); do
  ./host.sh stop > /dev/null
  t1=$(date +%s%N)
  (./host.sh start --payload-dir "$S/t/payload" < /dev/null > /dev/null 2>&1 &)
  for i in $(seq 1 400); do
    out=$(env -i PATH=/usr/bin:/bin HOME="$S/t/home" XDG_CONFIG_HOME="$S/t/config" XDG_DATA_HOME="$S/t/data" "$T" "$state" "$S/t/proj" "temporary files prefix" "$G" gateway < /dev/null 2>&1); st=$?
    echo "round $round start $i at $(( ($(date +%s%N)-t1)/1000000 )) ms status $st: $(echo "$out" | grep -o '"outcome":"[a-z_]*"\(,"cause":"[a-z_]*"\)\?' | tr '\n' ' ') $(echo "$out" | grep '^resumed_task' | tr '\n' ' ')"
    [ "$st" -eq 0 ] && break
  done
done
